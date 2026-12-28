//! All that there is to know about a thing on a trader's list, beside what the player has in its
//! place. It takes up the whole glass, and one can go along the list and deal there too.

mod compared;
mod page;

use super::known::Known;
use super::layout::{self, Area};
use super::pen::Pen;
use super::pictures;
use crate::logging::events;
use crate::menus::input::Input;
use crate::menus::pages::Pages;
use crate::menus::screens::Screen;
use crate::menus::shop::{Counter, Offer};
use crate::menus::stash::Shown;
use crate::storage::stash::Locker;
use compared::{Beside, Compared};

#[derive(Default)]
pub struct Closely {
    /// Until something is pressed.
    is_open: bool,
    screen: Option<Screen>,
    /// About what is chosen, whether it is open or not.
    known: Option<Known>,
    /// Only looked up while it is open.
    compared: Option<Compared>,
}

impl Closely {
    /// Call every frame, before moving along the rows. Returns what is left to do for those.
    pub fn update(&mut self, pages: &mut Pages, offers: &[Offer], input: &Input) -> Input {
        let screen = pages.screen();
        if !matches!(screen, Screen::Buy(_) | Screen::Sell(_)) {
            *self = Self::default();
            return *input;
        }
        if self.screen.replace(screen) != Some(screen) {
            self.is_open = false;
        }
        if self.is_open {
            let ends = input.click || input.back || input.context || input.details;
            let turns = input.left || input.right || input.tab_left || input.tab_right;
            self.is_open = !(ends || turns);
            // Nothing else comes of what closes it.
            return only(pages, input, self.is_open);
        }
        let asked = if input.context {
            pages.offer_at(input.pointer)
        } else {
            let row = pages.selected();
            (input.details && row < offers.len()).then_some(row)
        };
        let Some(row) = asked else {
            return *input;
        };
        pages.select(row);
        self.is_open = true;
        only(pages, input, false)
    }

    /// Look up what is chosen now.
    pub fn look(&mut self, pages: &Pages, counter: &Counter, locker: &Locker) {
        let Some(offer) = pictures::chosen(pages, counter) else {
            (self.is_open, self.known, self.compared) = (false, None, None);
            return;
        };
        let is_known = |known: &Known| known.is_of(offer, counter);
        if !self.known.as_ref().is_some_and(is_known) {
            self.known = Some(Known::new(offer, counter, locker));
            self.compared = None;
        }
        let Some(known) = self.known.as_ref().filter(|_| self.is_open) else {
            return;
        };
        if let (Some(details), None) = (&known.details, &self.compared) {
            match Compared::new(offer, details, known.gun, locker) {
                Ok(compared) => self.compared = Some(compared),
                Err(error) => {
                    let error = format!("{error:#}");
                    tracing::warn!(event = events::DETAILS_MISSING, error);
                    self.is_open = false;
                }
            }
        }
    }

    pub fn known(&self) -> Option<&Known> {
        self.known.as_ref()
    }

    pub fn is_open(&self) -> bool {
        self.is_open
    }

    /// Where the picture of the thing goes while the details are open, and that of the other one, if
    /// it has any. A diagram takes the place of the second picture.
    pub fn pictures(&self) -> Option<(Area, Option<&Shown>)> {
        let known = self.known.as_ref().filter(|_| self.is_open)?;
        let has_diagram = known.details.as_ref().is_some_and(|it| it.shape.is_some());
        Some(match self.compared.as_ref().map(|it| &it.beside) {
            _ if has_diagram => (layout::SECOND, None),
            Some(Beside::Rival(rival)) => (layout::FIRST, rival.picture.as_ref()),
            _ => (layout::FIRST, None),
        })
    }

    pub fn show(&self, pen: &mut Pen, pages: &Pages, counter: &Counter) {
        page::header(pen, pages, counter);
        if let Some(known) = &self.known {
            page::show(pen, known, self.compared.as_ref());
        }
    }
}

/// The pointer chooses no row that it comes to lie on behind the details, and only the keys that go
/// along the rows or deal may still count.
fn only(pages: &mut Pages, input: &Input, walks: bool) -> Input {
    pages.point(input.pointer);
    Input {
        up: input.up && walks,
        down: input.down && walks,
        page_up: input.page_up && walks,
        page_down: input.page_down && walks,
        home: input.home && walks,
        end: input.end && walks,
        choose: input.choose && walks,
        quick: input.quick && walks,
        pointer: input.pointer,
        width: input.width,
        ..Input::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::traders;

    const WIDTH: f32 = 320.0;

    struct Shop {
        pages: Pages,
        counter: Counter,
        locker: Locker,
        closely: Closely,
        input: Input,
    }

    impl Shop {
        fn open(screen: Screen) -> Self {
            let mut shop = Self {
                pages: Pages::new(&[screen]),
                counter: Counter::default(),
                locker: Locker::unsaved().unwrap(),
                closely: Closely::default(),
                input: Input::default(),
            };
            shop.pages.fit(WIDTH);
            shop
        }

        /// A frame as in the menu. Returns whether something was bought.
        fn step(&mut self, change: impl Fn(&mut Input)) -> bool {
            let mut input = self.input;
            change(&mut input);
            self.input.pointer = input.pointer;
            self.counter.look(self.pages.screen(), &self.locker);
            self.pages.list(self.counter.offers().len());
            let offers = self.counter.offers();
            let input = self.closely.update(&mut self.pages, offers, &input);
            let outcome = self.pages.update(&input);
            self.closely.look(&self.pages, &self.counter, &self.locker);
            matches!(outcome, Some(crate::menus::pages::Outcome::Deal(..)))
        }

        fn point_at(&mut self, row: usize) {
            let at = (120.0, self.pages.row_top(row) + 4.0);
            let at = |input: &mut Input| (input.pointer, input.click) = (at, true);
            assert!(!self.step(at), "it only chooses");
        }

        fn name(&self) -> Option<&str> {
            let details = self.closely.known()?.details.as_ref()?;
            self.closely.is_open().then_some(details.name.as_str())
        }
    }

    fn foreman() -> usize {
        let mut all = traders::all().iter();
        all.position(|trader| trader.id == "foreman").unwrap()
    }

    #[test]
    fn it_opens_only_when_asked_for_and_a_click_only_closes_it() {
        let mut shop = Shop::open(Screen::Buy(foreman()));
        shop.point_at(1);
        for _ in 0..100 {
            shop.step(|_| {});
        }
        assert_eq!(shop.name(), None, "wherever the pointer lies");
        shop.step(|input| input.context = true);
        assert_eq!(shop.name(), Some("SMG9"));
        assert!(!shop.step(|input| input.click = true), "nothing is bought");
        assert_eq!(shop.name(), None);
        assert!(shop.step(|input| input.click = true));
        assert_eq!(shop.name(), None);
    }

    #[test]
    fn one_can_buy_there_and_see_what_the_player_has_in_its_place() {
        let mut shop = Shop::open(Screen::Buy(foreman()));
        shop.step(|input| input.details = true);
        shop.step(|input| input.down = true);
        assert_eq!(shop.name(), Some("SMG9"));
        let rival = |shop: &Shop| match &shop.closely.compared.as_ref()?.beside {
            Beside::Rival(rival) => Some(rival.name.clone()),
            _ => None,
        };
        assert_eq!(rival(&shop).as_deref(), Some("G9"));
        assert!(shop.step(|input| input.choose = true), "it is bought");
        assert_eq!(shop.name(), Some("SMG9"), "and still open");
        assert!(!shop.step(|input| input.back = true));
        assert_eq!(shop.name(), None);
        assert!(shop.closely.pictures().is_none());
    }

    #[test]
    fn who_asks_can_go_along_the_list_with_the_keys() {
        let mut shop = Shop::open(Screen::Buy(foreman()));
        shop.step(|_| {});
        shop.point_at(1);
        shop.step(|input| input.context = true);
        assert_eq!(shop.name(), Some("SMG9"));
        shop.step(|input| input.pointer = (100.0, 150.0));
        assert_eq!(shop.name(), Some("SMG9"), "it stays");
        shop.step(|input| input.up = true);
        assert_eq!(shop.name(), Some("G9"));
        shop.step(|input| input.back = true);
        assert_eq!(shop.name(), None);
        assert_eq!(shop.pages.screen(), Screen::Buy(foreman()), "still there");
        shop.step(|input| input.details = true);
        assert!(shop.name().is_some());
        // To the last one, and no further.
        for _ in 0..shop.counter.offers().len() {
            shop.step(|input| input.down = true);
            assert!(shop.name().is_some());
        }
    }

    #[test]
    fn a_pointer_behind_the_details_chooses_nothing() {
        let mut shop = Shop::open(Screen::Buy(foreman()));
        shop.step(|_| {});
        shop.step(|input| input.details = true);
        shop.step(|input| input.end = true);
        let last = shop.counter.offers().len() - 1;
        let at = (120.0, shop.pages.row_top(last - 2) + 4.0);
        shop.step(|input| input.pointer = at);
        shop.step(|input| input.click = true);
        shop.step(|_| {});
        assert_eq!((shop.name(), shop.pages.selected()), (None, last));
    }
}
