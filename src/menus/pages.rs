//! Moving between screens and along their rows. It only says what should happen, so all
//! of it is tested without a window.

use backup_sim::character::Stat;

use super::input::Input;
use super::screens::{Act, Mode, Page, Row, Screen, Setting, Tab};
use super::terminal::layout;

/// Where things are, in pixels of the small picture.
pub const LEFT: f32 = 24.0;
pub const LINE: f32 = 14.0;
/// Where the values of settings start.
pub const VALUES: f32 = LEFT + 100.0;
/// How long a slider is, from there.
pub const SLIDER: f32 = 100.0;

/// What the scene has to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Opened(Screen),
    Adjust(Setting, bool),
    /// A slider was dragged to this many percent.
    Slide(Setting, u8),
    Start(Mode),
    /// Put a point into this.
    Spend(Stat),
    Resume,
    Abandon,
    Exit,
}

/// The screens that are open, each on top of the one it was opened from.
#[derive(Debug)]
pub struct Pages {
    /// Never empty. With each goes the row that was chosen on it.
    open: Vec<(Screen, usize)>,
    page: Page,
    pointer: Option<(f32, f32)>,
    /// The slider that is being dragged, however far the pointer strays from it.
    dragged: Option<Setting>,
    /// How wide the small picture is.
    width: f32,
}

impl Pages {
    /// With `path` open, the last of them on top.
    ///
    /// # Panics
    /// If `path` is empty.
    pub fn new(path: &[Screen]) -> Self {
        let top = path.last().expect("a menu needs a screen");
        Self {
            open: path.iter().map(|&screen| (screen, 0)).collect(),
            page: top.page(),
            pointer: None,
            dragged: None,
            width: layout::NARROWEST,
        }
    }

    /// Tell it how wide the small picture is, which depends on the window.
    pub fn fit(&mut self, width: f32) {
        self.width = width;
    }

    pub fn screen(&self) -> Screen {
        self.open[self.open.len() - 1].0
    }

    pub fn selected(&self) -> usize {
        self.open[self.open.len() - 1].1
    }

    pub fn page(&self) -> &Page {
        &self.page
    }

    /// Replace the lines above the rows.
    pub fn say(&mut self, lines: Vec<String>) {
        self.page.lines = lines;
    }

    /// Where lines and rows start.
    pub fn left(&self) -> f32 {
        let shift = match self.screen().in_terminal() {
            // The computer stays in the middle.
            true => layout::shift(self.width),
            false => 0.0,
        };
        self.page.body.0 + shift
    }

    /// The top of a line of the page.
    pub fn line_top(&self, line: usize) -> f32 {
        self.page.body.1 + line as f32 * LINE
    }

    /// The top of a row, which come below the lines.
    pub fn row_top(&self, row: usize) -> f32 {
        let gap = if self.page.lines.is_empty() { 0.0 } else { 8.0 };
        self.line_top(self.page.lines.len() + row) + gap
    }

    fn row_at(&self, (x, y): (f32, f32)) -> Option<usize> {
        let inside = |&row: &usize| (0.0..LINE).contains(&(y - self.row_top(row)));
        let across = (self.left() - 12.0..self.left() + self.page.reach).contains(&x);
        (0..self.page.rows.len()).find(inside).filter(|_| across)
    }

    fn select(&mut self, row: usize) {
        let top = self.open.len() - 1;
        self.open[top].1 = row;
    }

    pub fn update(&mut self, input: &Input) -> Option<Outcome> {
        if self.screen() == Screen::Title {
            return input.any.then(|| self.open(Screen::Main));
        }
        if let Some(tab) = self.tab_wanted(input) {
            return self.turn_to(tab);
        }
        let count = self.page.rows.len();
        // Only a pointer that moves selects, or one lying still would fight the keys.
        let moved = self.pointer.replace(input.pointer) != Some(input.pointer);
        if let Some(setting) = self.dragged.filter(|_| input.holding && !input.back) {
            return moved.then(|| Outcome::Slide(setting, percent(input.pointer)));
        }
        self.dragged = None;
        let under = self.row_at(input.pointer);
        if let Some(row) = under.filter(|_| moved || input.click) {
            self.select(row);
        }
        if input.up {
            self.select((self.selected() + count - 1) % count);
        }
        if input.down {
            self.select((self.selected() + 1) % count);
        }
        if input.back || (input.inventory && self.screen() == Screen::Stash) {
            return self.back();
        }
        if input.inventory && matches!(self.screen(), Screen::Lounge(_) | Screen::Workshop) {
            return Some(self.open(Screen::Stash));
        }
        let clicked = input.click && under.is_some();
        match self.page.rows[self.selected()] {
            Row::Choice(_, act) if input.choose || clicked => self.act(act),
            Row::Choice(..) => None,
            Row::Slide(setting) => {
                if clicked && input.pointer.0 >= VALUES - 6.0 {
                    self.dragged = Some(setting);
                    return Some(Outcome::Slide(setting, percent(input.pointer)));
                }
                let turned = input.left || input.right;
                turned.then_some(Outcome::Adjust(setting, input.right))
            }
            Row::Adjust(setting) => {
                // Clicking left of the middle of the value turns it down.
                let up = clicked && input.pointer.0 >= VALUES + 20.0;
                if input.right || input.choose || up {
                    Some(Outcome::Adjust(setting, true))
                } else if input.left || (clicked && input.pointer.0 >= VALUES - 12.0) {
                    Some(Outcome::Adjust(setting, false))
                } else {
                    None
                }
            }
        }
    }

    /// The tab that a key or a click asks for, on the booth's computer.
    fn tab_wanted(&self, input: &Input) -> Option<Tab> {
        let now = self.screen().tab()?;
        let (x, y) = input.pointer;
        let at = (x - layout::shift(self.width), y);
        let under = |tab: &Tab| input.click && layout::tab(*tab).holds(at);
        if input.tab_left || input.left {
            now.beside(false)
        } else if input.tab_right || input.right {
            now.beside(true)
        } else {
            Tab::ALL.into_iter().find(under)
        }
    }

    /// Tabs take each other's place, so that going back leaves the computer.
    fn turn_to(&mut self, tab: Tab) -> Option<Outcome> {
        let screen = Screen::Terminal(tab);
        if self.screen() == screen {
            return None;
        }
        self.open.retain(|(open, _)| !open.in_terminal());
        Some(self.open(screen))
    }

    fn act(&mut self, act: Act) -> Option<Outcome> {
        Some(match act {
            Act::Open(screen) => self.open(screen),
            Act::Back => return self.back(),
            Act::Start(mode) => Outcome::Start(mode),
            Act::Spend(stat) => Outcome::Spend(stat),
            Act::Resume => Outcome::Resume,
            Act::Abandon => Outcome::Abandon,
            Act::Exit => Outcome::Exit,
        })
    }

    fn open(&mut self, screen: Screen) -> Outcome {
        self.open.push((screen, 0));
        self.page = screen.page();
        Outcome::Opened(screen)
    }

    fn back(&mut self) -> Option<Outcome> {
        if self.screen() == Screen::Paused {
            return Some(Outcome::Resume);
        }
        if self.open.len() == 1 {
            return None;
        }
        self.open.pop();
        self.page = self.screen().page();
        Some(Outcome::Opened(self.screen()))
    }
}

/// How far along a slider the pointer is.
fn percent((x, _): (f32, f32)) -> u8 {
    ((x - VALUES) / SLIDER * 100.0).round().clamp(0.0, 100.0) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Choose the row of this name with the keys.
    fn choose(pages: &mut Pages, label: &str) -> Option<Outcome> {
        let is = |row: &Row| row.label() == label;
        let wanted = pages.page().rows.iter().position(is);
        let wanted = wanted.unwrap_or_else(|| panic!("no {label} on {:?}", pages.screen()));
        while pages.selected() != wanted {
            let down = true;
            assert_eq!(
                pages.update(&Input {
                    down,
                    ..Default::default()
                }),
                None
            );
        }
        let choose = true;
        pages.update(&Input {
            choose,
            ..Default::default()
        })
    }

    fn labels(screen: Screen) -> Vec<&'static str> {
        screen.page().rows.iter().map(|row| row.label()).collect()
    }

    #[test]
    fn the_decided_menus() {
        assert_eq!(
            labels(Screen::Main),
            ["Play", "Workshop", "Terminal", "Settings", "Exit"]
        );
        assert_eq!(labels(Screen::Workshop), ["Stash", "Workbench", "Back"]);
        assert_eq!(labels(Screen::Play), ["The Tunnels", "The Arena", "Back"]);
        let wip = Screen::Wip("Workbench").page();
        assert_eq!((wip.title, wip.lines[0].as_str()), ("Workbench", "WIP"));
        assert_eq!(labels(Screen::Wip("Workbench")), ["Back"]);
    }

    /// Opens everything there is, and comes back from it both ways.
    #[test]
    fn every_screen_can_be_reached_and_left() {
        fn visit(pages: &mut Pages, seen: &mut Vec<Screen>) {
            let screen = pages.screen();
            seen.push(screen);
            for row in screen.page().rows {
                let Row::Choice(label, Act::Open(next)) = row else {
                    continue;
                };
                for by_key in [true, false] {
                    assert_eq!(choose(pages, label), Some(Outcome::Opened(next)));
                    if by_key {
                        visit(pages, seen);
                    }
                    let left = if by_key {
                        let back = true;
                        pages.update(&Input {
                            back,
                            ..Default::default()
                        })
                    } else {
                        choose(pages, "Back")
                    };
                    assert_eq!(left, Some(Outcome::Opened(screen)), "from {next:?}");
                    assert_eq!(pages.page().rows[pages.selected()].label(), label);
                }
            }
        }
        let mut pages = Pages::new(&[Screen::Title]);
        assert_eq!(pages.update(&Input::default()), None);
        let any = true;
        pages.update(&Input {
            any,
            ..Default::default()
        });
        let mut seen = Vec::new();
        visit(&mut pages, &mut seen);
        for screen in [
            Screen::Lounge(Mode::Tunnels),
            Screen::Wip("The Arena"),
            Screen::Settings,
            Screen::Sound,
            Screen::Stash,
            Screen::Terminal(Tab::Traders),
            Screen::Trader(3),
            Screen::Order(1, 4),
        ] {
            assert!(seen.contains(&screen), "{screen:?} in {seen:?}");
        }
        assert_eq!(choose(&mut pages, "Exit"), Some(Outcome::Exit));
    }

    #[test]
    fn raids_start_resume_and_end() {
        let mut lounge = Pages::new(&[Screen::Lounge(Mode::Tunnels)]);
        let start = Some(Outcome::Start(Mode::Tunnels));
        assert_eq!(choose(&mut lounge, "Ready"), start);
        let mut paused = Pages::new(&[Screen::Paused]);
        assert_eq!(choose(&mut paused, "Abandon"), Some(Outcome::Abandon));
        let back = true;
        let back = Input {
            back,
            ..Default::default()
        };
        assert_eq!(paused.update(&back), Some(Outcome::Resume));
    }

    #[test]
    fn the_mouse_selects_and_clicks() {
        let mut pages = Pages::new(&[Screen::Title, Screen::Main]);
        let pointer = (LEFT + 5.0, pages.row_top(3) + 3.0);
        let mut input = Input {
            pointer,
            ..Default::default()
        };
        assert_eq!(pages.update(&input), None);
        assert_eq!(pages.selected(), 3);
        // Lying still, it leaves the keys alone.
        input.up = true;
        pages.update(&input);
        assert_eq!(pages.selected(), 2);
        input.up = false;
        input.click = true;
        assert_eq!(
            pages.update(&input),
            Some(Outcome::Opened(Screen::Settings))
        );

        let row = pages.row_top(1) + 3.0;
        let mut at = |x| {
            input.pointer = (x, row);
            pages.update(&input)
        };
        let adjust = |up| Some(Outcome::Adjust(Setting::FieldOfView, up));
        assert_eq!(at(VALUES), adjust(false));
        assert_eq!(at(VALUES + 40.0), adjust(true));
        assert_eq!(at(LEFT), None);
        assert_eq!(at(400.0), None);
    }

    #[test]
    fn sliders_follow_the_mouse_until_it_is_let_go() {
        let mut pages = Pages::new(&[Screen::Settings, Screen::Sound]);
        let music = pages.row_top(1) + 3.0;
        let mut at = |x, y, click, holding| {
            pages.update(&Input {
                pointer: (VALUES + x, y),
                click,
                holding,
                ..Default::default()
            })
        };
        let slide = |percent| Some(Outcome::Slide(Setting::Music, percent));
        assert_eq!(at(30.0, music, false, false), None, "only over it");
        assert_eq!(at(30.0, music, true, true), slide(30));
        assert_eq!(at(30.0, music, false, true), None, "it lies still");
        // Also on another row, and beyond both ends.
        assert_eq!(at(75.0, music + 40.0, false, true), slide(75));
        assert_eq!(at(300.0, music, false, true), slide(100));
        assert_eq!(at(-90.0, music, false, true), slide(0));
        assert_eq!(at(50.0, music, false, false), None, "let go");
        assert_eq!(at(60.0, music, false, true), None);
        assert_eq!(at(-60.0, music, true, true), None, "on its name");
        let right = Input {
            right: true,
            pointer: (VALUES - 60.0, music),
            ..Default::default()
        };
        let turned = Some(Outcome::Adjust(Setting::Music, true));
        assert_eq!(pages.update(&right), turned);
    }

    #[test]
    fn every_tab_with_keys_and_mouse() {
        let traders = Screen::Terminal(Tab::Traders);
        let market = Screen::Terminal(Tab::Market);
        let character = Screen::Terminal(Tab::Character);
        let nothing = Input::default();
        let key = |left| Input {
            tab_left: left,
            tab_right: !left,
            ..nothing
        };
        let back = Input {
            back: true,
            ..nothing
        };
        // Also in a wide picture, where the computer is further to the right.
        for width in [320.0, 427.0] {
            let mut pages = Pages::new(&[Screen::Main, traders]);
            pages.fit(width);
            let click = |tab| {
                let area = layout::tab(tab);
                let pointer = (area.x + layout::shift(width) + 5.0, area.y + 5.0);
                Input {
                    pointer,
                    click: true,
                    ..nothing
                }
            };
            for (to_market, to_traders) in [
                (key(false), key(true)),
                (click(Tab::Market), click(Tab::Traders)),
            ] {
                assert_eq!(pages.update(&to_market), Some(Outcome::Opened(market)));
                assert_eq!(pages.update(&to_traders), Some(Outcome::Opened(traders)));
                assert_eq!(pages.update(&to_traders), None, "already there");
                // From a trader, too.
                choose(&mut pages, "MAGPIE");
                assert_eq!(pages.update(&to_market), Some(Outcome::Opened(market)));
                assert_eq!(pages.update(&to_traders), Some(Outcome::Opened(traders)));
            }
            pages.update(&key(false));
            pages.update(&click(Tab::Character));
            assert_eq!(pages.screen(), character);
            assert_eq!(pages.update(&key(false)), None, "the last one");
            assert_eq!(pages.update(&key(true)), Some(Outcome::Opened(market)));
            pages.update(&key(false));
            let spend = Some(Outcome::Spend(Stat::Agility));
            assert_eq!(choose(&mut pages, "AGILITY"), spend);
            let records = Some(Outcome::Opened(Screen::Records));
            assert_eq!(choose(&mut pages, "RECORDS"), records);
            assert_eq!(pages.update(&back), Some(Outcome::Opened(character)));
            let main = Some(Outcome::Opened(Screen::Main));
            assert_eq!(pages.update(&back), main, "in one step");
        }
    }

    #[test]
    fn the_stash_goes_back_to_where_it_was_opened() {
        for from in [Screen::Workshop, Screen::Lounge(Mode::Tunnels)] {
            let mut pages = Pages::new(&[Screen::Main, from]);
            assert_eq!(
                choose(&mut pages, "Stash"),
                Some(Outcome::Opened(Screen::Stash))
            );
            assert_eq!(choose(&mut pages, "Back"), Some(Outcome::Opened(from)));
        }
    }

    #[test]
    fn everything_fits_in_the_picture() {
        let screens = [
            Screen::Main,
            Screen::Settings,
            Screen::Sound,
            Screen::Lounge(Mode::Tunnels),
        ];
        for screen in screens {
            let pages = Pages::new(&[screen]);
            let end = pages.row_top(pages.page().rows.len());
            assert!(end <= 240.0 - LINE, "{screen:?} ends at {end}");
        }
    }
}
