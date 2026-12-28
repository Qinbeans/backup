//! All that there is to know about what a trader offers, before any money is gone. It takes up
//! the whole glass, and what is done there only closes it: nothing is bought by mistake.

use beam::Color;

use super::layout::{HEADER, LEFT, PROMPT};
use super::pictures;
use super::view::{AMBER, FAINT, GREEN, SHADE};
use crate::content::traders::MONEY;
use crate::logging::events;
use crate::menus::boxes::Boxes;
use crate::menus::input::Input;
use crate::menus::pages::Pages;
use crate::menus::radar::{Colors, Radar};
use crate::menus::screens::Screen;
use crate::menus::shop::{Counter, Offer};
use crate::menus::stash::{Details, Other, RESTS, Tone, lines};
use crate::menus::writing::Writing;
use crate::storage::stash::Locker;

/// The numbers, one below the other.
const NUMBERS: f32 = 66.0;
const NUMBER: f32 = 8.0;
const LINE: f32 = 9.0;
/// Where their values start.
const VALUES: f32 = LEFT + 66.0;
const RADAR: Radar = Radar {
    middle: (216.0, 101.0),
    radius: 26.0,
};
/// What is worn, below the diagram.
const OTHER: (f32, f32) = (170.0, 146.0);
/// The description ends here.
const FOOT: f32 = 187.0;
const WIDE: f32 = 212.0;
const RED: Color = Color::rgb(255, 112, 80);

/// What is known about an offer.
struct Seen {
    offer: Offer,
    /// Nothing if it could not be read.
    known: Option<(Details, Option<Other>)>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Open {
    #[default]
    Not,
    /// For as long as the pointer rests on this row.
    Rests(usize),
    /// Until something is pressed.
    Asked,
}

#[derive(Default)]
pub struct Closely {
    open: Open,
    screen: Option<Screen>,
    pointer: (f32, f32),
    /// Whether a key went along the rows since the pointer moved. It means nothing then where
    /// that lies.
    by_keys: bool,
    /// The row that the pointer rests on, and for how many seconds. Without those it has to
    /// go elsewhere first.
    rests: Option<(usize, Option<f32>)>,
    seen: Option<Seen>,
}

impl Closely {
    /// Call every frame, before moving along the rows. Returns what is left to do for those.
    pub fn update(
        &mut self,
        pages: &mut Pages,
        offers: &[Offer],
        input: &Input,
        delta: f32,
    ) -> Input {
        let screen = pages.screen();
        if !matches!(screen, Screen::Buy(_) | Screen::Sell(_)) {
            *self = Self::default();
            return *input;
        }
        let under = pages.offer_at(input.pointer);
        let moved = std::mem::replace(&mut self.pointer, input.pointer) != input.pointer;
        self.by_keys = input.walks() || (self.by_keys && !moved && input.wheel == 0.0);
        if self.screen.replace(screen) != Some(screen) {
            // It is there by chance, from what was clicked last.
            self.open = Open::Not;
            self.rests = under.map(|row| (row, None));
        }
        if self.open != Open::Asked {
            self.rests = match (under, self.rests) {
                (Some(row), Some((same, time))) if row == same => {
                    let since = |time| if self.by_keys { 0.0 } else { time + delta };
                    Some((row, time.map(since)))
                }
                (under, _) => under.map(|row| (row, Some(0.0))),
            };
        }

        let ends = input.click || input.choose || input.back || input.context || input.details;
        let turns = input.left || input.right || input.tab_left || input.tab_right;
        match self.open {
            Open::Asked | Open::Rests(_) if ends || turns => {
                self.open = Open::Not;
                self.rests = under.map(|row| (row, None));
                // Nothing else comes of it.
                return only(pages, input, false);
            }
            Open::Asked => return only(pages, input, true),
            Open::Rests(row) if under != Some(row) || input.walks() => {
                self.open = Open::Not;
                self.rests = under.map(|row| (row, None));
            }
            Open::Rests(_) => {}
            Open::Not => {
                let asked = if input.context {
                    under
                } else {
                    let row = pages.selected();
                    (input.details && row < offers.len()).then_some(row)
                };
                if let Some(row) = asked {
                    pages.select(row);
                    self.open = Open::Asked;
                    return only(pages, input, false);
                }
                if input.click || input.choose {
                    // Who buys several does not want this in between.
                    self.rests = under.map(|row| (row, None));
                }
                if let Some((row, Some(time))) = self.rests
                    && time >= RESTS
                {
                    pages.select(row);
                    self.open = Open::Rests(row);
                }
            }
        }
        *input
    }

    /// Look up what is chosen now, if it is to be shown.
    pub fn look(&mut self, pages: &Pages, counter: &Counter, locker: &Locker) {
        if self.open == Open::Not {
            return;
        }
        let Some(offer) = pictures::chosen(pages, counter) else {
            // The way back is not for sale.
            self.open = Open::Not;
            return;
        };
        if self.seen.as_ref().is_some_and(|seen| seen.offer == *offer) {
            return;
        }
        let known = offer.details(locker).unwrap_or_else(|error| {
            let error = format!("{error:#}");
            tracing::warn!(event = events::DETAILS_MISSING, error);
            None
        });
        self.seen = Some(Seen {
            offer: offer.clone(),
            known,
        });
    }

    pub fn is_open(&self) -> bool {
        self.open != Open::Not
    }

    /// Everything moves to the right by `shift`.
    pub fn show(&self, boxes: &mut Boxes, writing: &mut Writing, shift: f32) {
        let Some(Seen { offer, known }) = &self.seen else {
            return;
        };
        let left = LEFT + shift;
        let price = format!("{} {MONEY}", offer.price);
        writing.plain(&price, left + 60.0, PROMPT, AMBER);
        // As in the list, since whole names can be too long.
        writing.plain(&offer.label, left, HEADER, GREEN);
        let Some((details, other)) = known else {
            writing.plain("NOTHING IS KNOWN ABOUT IT", left, NUMBERS, AMBER);
            return;
        };
        for (i, number) in details.numbers.iter().enumerate() {
            let y = NUMBERS + i as f32 * NUMBER;
            let color = match number.tone {
                Tone::Plain | Tone::Better => GREEN,
                Tone::Worse => RED,
            };
            writing.plain(number.what, left, y, FAINT);
            writing.plain(&number.value, VALUES + shift, y, color);
        }
        let about = below(details);
        let first = FOOT - about.len() as f32 * LINE;
        for (i, (line, color)) in about.iter().enumerate() {
            writing.plain(line, left, first + i as f32 * LINE, *color);
        }
        let Some(shape) = &details.shape else { return };
        let (x, y) = RADAR.middle;
        let radar = Radar {
            middle: (x + shift, y),
            ..RADAR
        };
        let colors = Colors {
            grid: FAINT,
            fill: SHADE,
            edge: GREEN,
        };
        radar.draw(boxes, &shape.shares, colors);
        if let Some((name, shares)) = other {
            radar.outline(boxes, shares, AMBER);
            let (x, y) = OTHER;
            writing.plain(&format!("- {name}, worn"), x + shift, y, AMBER);
        }
        let of = shape.axes.len();
        for (name, (at, middle)) in shape.axes.iter().zip(radar.names(of, 9.0)) {
            let wide = name.len() as f32 * LETTER;
            let x = match at - radar.middle.0 {
                ..-5.0 => at + 6.0 - wide,
                5.0.. => at - 6.0,
                _ => at - wide / 2.0,
            };
            writing.plain(name, x.round(), middle - 5.0, FAINT);
        }
    }
}

/// The pointer chooses no row that it comes to lie on behind the details, and only the keys that go
/// along the rows may still count.
fn only(pages: &mut Pages, input: &Input, walks: bool) -> Input {
    pages.point(input.pointer);
    Input {
        up: input.up && walks,
        down: input.down && walks,
        page_up: input.page_up && walks,
        page_down: input.page_down && walks,
        home: input.home && walks,
        end: input.end && walks,
        pointer: input.pointer,
        width: input.width,
        ..Input::default()
    }
}

/// What stands under the numbers: what it fits, and its description.
fn below(details: &Details) -> Vec<(String, Color)> {
    // There is no room for lines of their own.
    let words: Vec<_> = details
        .fits
        .iter()
        .map(|(words, _)| words.as_str())
        .collect();
    let is_worse = details.fits.iter().any(|(_, tone)| *tone == Tone::Worse);
    let fits = (words.join(". "), if is_worse { AMBER } else { GREEN });
    let all = [fits, (details.about.clone(), FAINT)].into_iter();
    let broken = all.flat_map(|(words, color)| {
        let lines = lines(&words, WIDE).into_iter();
        lines.map(move |line| (line, color))
    });
    broken.collect()
}

/// How wide one is, at most.
const LETTER: f32 = 6.5;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::{placeholders, traders};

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
        fn step(&mut self, change: impl Fn(&mut Input), delta: f32) -> bool {
            let mut input = self.input;
            change(&mut input);
            self.input.pointer = input.pointer;
            self.counter.look(self.pages.screen(), &self.locker);
            self.pages.list(self.counter.offers().len());
            let offers = self.counter.offers();
            let input = self.closely.update(&mut self.pages, offers, &input, delta);
            let outcome = self.pages.update(&input);
            self.closely.look(&self.pages, &self.counter, &self.locker);
            matches!(outcome, Some(crate::menus::pages::Outcome::Deal(_)))
        }

        fn point_at(&mut self, row: usize) {
            let at = (100.0, self.pages.row_top(row) + 4.0);
            assert!(!self.step(|input| input.pointer = at, 0.1));
        }

        fn name(&self) -> Option<&str> {
            let seen = self.closely.seen.as_ref()?;
            let (details, _) = seen.known.as_ref()?;
            self.closely.is_open().then_some(details.name.as_str())
        }
    }

    fn foreman() -> usize {
        let mut all = traders::all().iter();
        all.position(|trader| trader.id == "foreman").unwrap()
    }

    #[test]
    fn it_opens_when_the_pointer_rests_and_a_click_only_closes_it() {
        let mut shop = Shop::open(Screen::Buy(foreman()));
        shop.step(|_| {}, 0.1);
        shop.point_at(1);
        assert_eq!(shop.name(), None);
        shop.step(|_| {}, 0.8);
        assert_eq!(shop.name(), None);
        shop.step(|_| {}, 0.3);
        assert_eq!(shop.name(), Some("SMG9"));
        assert!(
            !shop.step(|input| input.click = true, 0.1),
            "nothing is bought"
        );
        assert_eq!(shop.name(), None);
        // It does not come back by itself, and the next click buys.
        shop.step(|_| {}, 5.0);
        assert_eq!(shop.name(), None);
        assert!(shop.step(|input| input.click = true, 0.1));
        shop.step(|_| {}, 5.0);
        assert_eq!(shop.name(), None);
        // Elsewhere it does, and it goes with the pointer.
        shop.point_at(0);
        shop.step(|_| {}, 1.1);
        assert_eq!(shop.name(), Some("G9"));
        shop.point_at(2);
        assert_eq!(shop.name(), None);
    }

    #[test]
    fn who_asks_can_go_along_the_list_with_the_keys() {
        let mut shop = Shop::open(Screen::Buy(foreman()));
        shop.step(|_| {}, 0.1);
        shop.point_at(1);
        shop.step(|input| input.context = true, 0.1);
        assert_eq!(shop.name(), Some("SMG9"));
        shop.step(|input| input.pointer = (100.0, 150.0), 3.0);
        assert_eq!(shop.name(), Some("SMG9"), "it stays");
        shop.step(|input| input.up = true, 0.1);
        assert_eq!(shop.name(), Some("G9"));
        shop.step(|input| input.back = true, 0.1);
        assert_eq!(shop.name(), None);
        assert_eq!(shop.pages.screen(), Screen::Buy(foreman()), "still there");
        shop.step(|input| input.details = true, 0.1);
        assert!(shop.name().is_some());
        // Below the last row is the way back, about which there is nothing to say.
        let back = shop.pages.page().rows.len() - 1;
        while shop.pages.selected() < back {
            assert!(shop.name().is_some());
            shop.step(|input| input.down = true, 0.1);
        }
        assert_eq!(shop.name(), None);
    }

    #[test]
    fn a_pointer_that_lies_still_leaves_the_keys_alone() {
        let mut shop = Shop::open(Screen::Buy(foreman()));
        shop.step(|_| {}, 0.1);
        shop.point_at(0);
        for row in 1..=3 {
            shop.step(|input| input.down = true, 0.1);
            assert_eq!(shop.pages.selected(), row);
        }
        shop.step(|_| {}, 5.0);
        assert_eq!((shop.name(), shop.pages.selected()), (None, 3));
        // Once it moves, it chooses, and may rest there.
        shop.step(|input| input.pointer.0 += 1.0, 0.1);
        assert_eq!(shop.pages.selected(), 0);
        shop.step(|_| {}, 1.1);
        assert_eq!(shop.name(), Some("G9"));

        // Behind the details it chooses nothing.
        shop.step(|input| input.back = true, 0.1);
        shop.step(|input| input.details = true, 0.1);
        shop.step(|input| input.end = true, 0.1);
        let last = shop.counter.offers().len() - 1;
        let at = (100.0, shop.pages.row_top(last - 2) + 4.0);
        shop.step(|input| input.pointer = at, 0.1);
        shop.step(|input| input.click = true, 0.1);
        shop.step(|_| {}, 0.1);
        assert_eq!((shop.name(), shop.pages.selected()), (None, last));
    }

    /// Whatever is for sale: known, and with room for its numbers, description and diagram.
    #[test]
    fn everything_for_sale_fits_on_the_glass() {
        let locker = Locker::unsaved().unwrap();
        for (kind, _) in placeholders::tagged().unwrap() {
            let (details, other) = Details::of_new(&locker, kind).unwrap().unwrap();
            let about = below(&details).len() as f32;
            let numbers = NUMBERS + details.numbers.len() as f32 * NUMBER;
            let first = FOOT - about * LINE;
            assert!(numbers <= first, "{kind}: {numbers} {first}");
            if details.shape.is_some() {
                // What is worn stands under the diagram, if there is anything like it.
                let end = match &other {
                    Some(_) => OTHER.1 + LINE,
                    None => RADAR.middle.1 + RADAR.radius + 14.0,
                };
                assert!(end <= first, "{kind}: {end} {first}");
                for number in &details.numbers {
                    let end = VALUES + number.value.len() as f32 * 5.0;
                    assert!(end < RADAR.middle.0 - RADAR.radius, "{number:?}");
                }
            }
            if placeholders::weapons().any(|gun| gun == kind) {
                assert_eq!(other.unwrap().0, "G9", "which is worn");
            }
        }
    }

    #[test]
    fn labels_end_before_the_diagram() {
        for trader in 0..traders::all().len() {
            let mut shop = Shop::open(Screen::Buy(trader));
            shop.step(|_| {}, 0.1);
            for Offer { label, .. } in shop.counter.offers() {
                let end = LEFT + label.len() as f32 * LETTER;
                assert!(end < RADAR.middle.0 - 10.0, "{label}: {end}");
            }
        }
    }
}
