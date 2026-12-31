//! Moving between screens and along their rows. It only says what should happen, so all
//! of it is tested without a window.

use backup_sim::character::Stat;

use super::boxes::Area;
use super::input::Input;
use super::letters;
use super::region;
use super::screens::{self, Act, Mode, Page, Row, Screen, Section, Setting, Tab};
use super::terminal::layout;
use crate::config::bindings::{Action, Bind, Bindings, Button};
use crate::content::looks::Kind;

/// Where things are, in pixels of the small picture.
pub const LEFT: f32 = 24.0;
pub const LINE: f32 = 14.0;
/// Between the lines and the rows.
const GAP: f32 = 8.0;
/// Where the values of settings start.
pub const VALUES: f32 = LEFT + 100.0;
/// How long a slider is, from there.
pub const SLIDER: f32 = 100.0;

/// A page, the action that waits for a key on it, and whether a row has to be chosen once more.
pub type Asks = (Screen, Option<Action>, bool);

/// What the scene has to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Opened(Screen),
    Adjust(Setting, bool),
    /// A slider was dragged to this many percent.
    Slide(Setting, u8),
    /// Put something on this key.
    Bind(Action, Bind),
    /// Put everything back on its usual one.
    UsualKeys,
    Start(Mode, usize),
    /// Put a point into this.
    Spend(Stat),
    /// Make something at the workbench, by its number.
    Make(usize),
    /// Buy or sell what is on this row, and all of the same if that is set.
    Deal(usize, bool),
    /// Look like this one of a kind from now on, by its number.
    Wear(Kind, usize),
    /// Go to the range, have its targets stand again, and fire this kind of round there.
    Range,
    SetUp,
    Round(usize),
    /// A row was chosen that is closed.
    Refused,
    Resume,
    Abandon,
    Exit,
}

/// The screens that are open, each on top of the one it was opened from.
#[derive(Debug)]
pub struct Pages {
    /// Never empty. With each goes the row that was chosen on it.
    open: Vec<(Screen, usize)>,
    /// The first row that is seen of a list that is too long for the glass.
    scroll: usize,
    /// The row that was chosen with a click, where only another one there is meant.
    clicked: Option<usize>,
    /// Where each of those lists was left: the chosen row, and the first that was seen.
    left: Vec<(Screen, usize, usize)>,
    page: Page,
    pointer: Option<(f32, f32)>,
    /// The slider that is being dragged, however far the pointer strays from it.
    dragged: Option<Setting>,
    /// Whether the bar beside a long list is held.
    pulls_bar: bool,
    /// What the next key is for, and Control if that is held for one to follow.
    waiting: Option<(Action, Option<Button>)>,
    /// What had to change places because of the last key.
    moved: Option<Action>,
    /// The row that has to be chosen once more, and what it said before.
    again: Option<(usize, Row)>,
    /// What cannot be chosen yet, and why.
    shut: Vec<(Act, &'static str)>,
    /// What the wheel was turned that is not a whole row yet.
    turned: f32,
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
            scroll: 0,
            clicked: None,
            left: Vec::new(),
            pointer: None,
            dragged: None,
            pulls_bar: false,
            waiting: None,
            moved: None,
            again: None,
            shut: Vec::new(),
            turned: 0.0,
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

    /// What is waiting for its new key.
    pub fn waiting(&self) -> Option<Action> {
        self.waiting.map(|(action, _)| action)
    }

    /// What is there to be chosen: another page, or the same one while it asks for something.
    pub fn asks(&self) -> Asks {
        (self.screen(), self.waiting(), self.again.is_some())
    }

    /// Say what has another key now because of the last change.
    pub fn tell(&mut self, moved: Option<Action>) {
        self.moved = moved;
    }

    /// The line above a page of keys.
    pub fn about_keys(&self, keys: &Bindings) -> Option<String> {
        screens::keys::line(self.screen(), self.waiting(), self.moved, keys)
    }

    /// The next key or button is for `action`. Control only counts once it is let go of, as
    /// another key may follow.
    fn wait(&mut self, action: Action, control: Option<Button>, input: &Input) -> Option<Outcome> {
        let bind = match (input.pressed, control) {
            _ if input.back => {
                self.waiting = None;
                return None;
            }
            (Some(button), _) if button.is_control() && !action.is_held() => {
                self.waiting = Some((action, Some(button)));
                return None;
            }
            (Some(button), _) => Bind {
                button,
                with_control: input.control && !action.is_held(),
            },
            (None, Some(button)) if !input.control => Bind::of(button),
            (None, _) => return None,
        };
        self.waiting = None;
        Some(Outcome::Bind(action, bind))
    }

    /// Replace the lines above the rows.
    pub fn say(&mut self, lines: Vec<String>) {
        self.page.lines = lines;
    }

    /// Those from this one on are warnings.
    pub fn warn_from(&mut self, line: usize) {
        self.page.warns_from = line;
    }

    /// Rows that do this are closed for this reason, or none are.
    pub fn shut(&mut self, shut: Vec<(Act, &'static str)>) {
        self.shut = shut;
    }

    /// Why a row is closed, if it is.
    pub fn why_shut(&self, row: usize) -> Option<&'static str> {
        let row = self.page.rows.get(row)?;
        let mut shut = self.shut.iter();
        let is_it = |shut: Act| matches!(row, Row::Choice(_, act) if *act == shut);
        let (_, why) = shut.find(|(shut, _)| is_it(*shut))?;
        Some(*why)
    }

    /// Offer these instead of the rows that it came with. The chosen one stays, or else the last.
    pub fn offer(&mut self, rows: Vec<Row>) {
        self.select(self.selected().min(rows.len().saturating_sub(1)));
        self.page.rows = rows;
    }

    /// Call its first row something else.
    pub fn call(&mut self, name: &'static str) {
        if let Some(Row::Choice(called, _)) = self.page.rows.first_mut() {
            *called = name;
        }
    }

    /// Have another screen in the place of the one on top, with the same row chosen.
    pub fn become_another(&mut self, screen: Screen) {
        let top = self.open.len() - 1;
        self.open[top].0 = screen;
        self.page = screen.page();
    }

    /// Give a trader's list so many rows. The same one stays chosen, or else the last there is.
    pub fn list(&mut self, count: usize) {
        if self.page.rows.len() != count {
            self.page.rows = (0..count).map(Row::Deal).collect();
        }
        let row = self.selected().min(count.saturating_sub(1));
        // It is the same place for whoever goes on clicking there.
        let top = self.open.len() - 1;
        self.open[top].1 = row;
        self.scroll = self.scroll.min(count.saturating_sub(self.page.window));
    }

    /// Whether there may be more rows than are seen at once.
    pub fn is_long(&self) -> bool {
        self.page.window > 0
    }

    /// Go to a row of a list that is another now.
    pub fn restart(&mut self, row: usize) {
        self.scroll = 0;
        self.clicked = None;
        self.select(row);
        self.follow();
    }

    /// The first row of a long list that is seen.
    pub fn scroll(&self) -> usize {
        self.scroll
    }

    /// Whether a row is on the glass.
    pub fn shows(&self, row: usize) -> bool {
        let window = self.page.window;
        window == 0 || (self.scroll..self.scroll + window).contains(&row)
    }

    /// How many more rows there are above those that are seen, and below them.
    pub fn more(&self) -> [usize; 2] {
        let count = self.page.rows.len();
        match self.page.window {
            0 => [0, 0],
            window => [self.scroll, count.saturating_sub(self.scroll + window)],
        }
    }

    /// The bar beside a long list, and the part of it that tells which rows are seen.
    pub fn bar(&self) -> Option<[Area; 2]> {
        if !self.screen().is_list() {
            return None;
        }
        let (count, window) = (self.page.rows.len(), self.page.window);
        let bar = layout::bar(count, window, self.scroll)?;
        let shift = layout::shift(self.width);
        Some(bar.map(|area| Area {
            x: area.x + shift,
            ..area
        }))
    }

    /// Show the rows from this one on, or as far down as there are any. What is chosen stays
    /// among those that are seen.
    fn scroll_to(&mut self, first: usize) {
        let (window, count) = (self.page.window, self.page.rows.len());
        self.scroll = first.min(count.saturating_sub(window));
        let last = (self.scroll + window).min(count).saturating_sub(1);
        self.select(self.selected().clamp(self.scroll, last));
    }

    /// Follow the bar while it is held, wherever the pointer strays.
    ///
    /// Returns whether it is.
    fn pull_bar(&mut self, input: &Input) -> bool {
        self.pulls_bar &= input.holding;
        let Some([groove, knob]) = self.bar() else {
            self.pulls_bar = false;
            return false;
        };
        let wide = Area {
            x: groove.x - 2.0,
            wide: groove.wide + 5.0,
            ..groove
        };
        self.pulls_bar |= input.click && wide.holds(input.pointer);
        if self.pulls_bar {
            let [above, below] = self.more();
            let along = (input.pointer.1 - groove.y - knob.high / 2.0) / (groove.high - knob.high);
            self.scroll_to((along.clamp(0.0, 1.0) * (above + below) as f32).round() as usize);
        }
        self.pulls_bar
    }

    /// A long list goes up and down with the wheel. On other pages of the computer, the next
    /// row is chosen.
    fn wheel(&mut self, input: &Input) {
        if input.wheel == 0.0 || !self.screen().in_terminal() {
            return;
        }
        if self.turned * input.wheel < 0.0 {
            self.turned = 0.0;
        }
        self.turned += input.wheel;
        let rows = self.turned.trunc();
        self.turned -= rows;
        let moved = |from: usize| from.saturating_add_signed(-(rows as isize));
        if self.more() == [0, 0] {
            self.select(moved(self.selected()).min(self.page.rows.len().saturating_sub(1)));
            return;
        }
        self.scroll_to(moved(self.scroll));
    }

    /// Where the dot of a row is that is a place in the region.
    pub fn dot(&self, row: usize) -> Option<(f32, f32)> {
        let place = self.page.places.get(row)?;
        Some(region::at(*place, self.width))
    }

    /// Where the words of a row start.
    pub fn row_left(&self, row: usize) -> f32 {
        if let Some((x, _)) = self.dot(row) {
            return x + region::BESIDE;
        }
        self.left()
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
        let above = match self.page.lines_below {
            true => self.page.rows.len() as f32 * self.page.pitch + GAP,
            false => 0.0,
        };
        self.page.body.1 + above + line as f32 * LINE
    }

    /// The top of a row, which come below the lines.
    pub fn row_top(&self, row: usize) -> f32 {
        if let Some((_, y)) = self.dot(row) {
            return y - LINE / 2.0;
        }
        if !self.page.places.is_empty() {
            return region::FOOT + (row - self.page.places.len()) as f32 * LINE;
        }
        if self.page.window > 0 {
            return self.page.body.1 + (row as f32 - self.scroll as f32) * self.page.pitch;
        }
        let above = match self.page.lines.len() {
            0 => 0.0,
            _ if self.page.lines_below => 0.0,
            lines => lines as f32 * LINE + GAP,
        };
        self.page.body.1 + above + row as f32 * self.page.pitch
    }

    fn row_at(&self, (x, y): (f32, f32)) -> Option<usize> {
        let inside = |&row: &usize| {
            let across = match self.page.rows[row] {
                // With its picture.
                Row::Deal(_) => layout::PICTURE + layout::shift(self.width),
                // Close to the names of the pages.
                Row::Look(_) | Row::Choice(_, Act::Spend(_)) => self.row_left(row) - 2.0,
                _ => self.row_left(row) - 12.0,
            };
            let reach = match self.page.rows[row] {
                Row::Choice(label, _) if !self.page.places.is_empty() => region::wide(label),
                // Nobody leaves by a click beside the word.
                Row::Choice(label, Act::Back | Act::Exit) => letters::width(label) + 12.0,
                _ => self.page.reach,
            };
            (0.0..self.page.pitch).contains(&(y - self.row_top(row)))
                && (across..self.row_left(row) + reach).contains(&x)
        };
        (0..self.page.rows.len()).find(|row| self.shows(*row) && inside(row))
    }

    /// Scroll as far as the chosen row needs.
    fn follow(&mut self) {
        let (row, window) = (self.selected(), self.page.window);
        if window == 0 {
            return;
        }
        self.scroll = self.scroll.min(row);
        self.scroll = self.scroll.max((row + 1).saturating_sub(window));
    }

    /// Show the next rows on that side.
    fn turn_the_page(&mut self, below: bool) {
        let (window, count) = (self.page.window, self.page.rows.len());
        self.scroll = match below {
            true => (self.scroll + window).min(count.saturating_sub(window)),
            false => self.scroll.saturating_sub(window),
        };
        self.select(self.scroll);
    }

    /// Choose the first or the last row of a long list.
    fn go_to_end(&mut self, last: bool) {
        let end = self.page.rows.len().saturating_sub(1);
        if self.is_long() {
            self.select(if last { end } else { 0 });
        }
    }

    /// The row of a list at a point that offers something.
    pub fn offer_at(&self, point: (f32, f32)) -> Option<usize> {
        let row = self.row_at(point)?;
        matches!(self.page.rows[row], Row::Deal(_)).then_some(row)
    }

    pub fn select(&mut self, row: usize) {
        let top = self.open.len() - 1;
        self.open[top].1 = row;
        self.clicked = self.clicked.filter(|clicked| *clicked == row);
        // Whoever goes elsewhere did not mean it.
        if let Some((again, was)) = self.again.take_if(|(again, _)| *again != row) {
            self.page.rows[again] = was;
        }
    }

    /// Choose a row with a click. Returns whether that is meant: where money or a point goes, only if
    /// it was chosen with a click before.
    fn click(&mut self, row: usize) -> bool {
        let is_first = self.page.rows.get(row).is_some_and(Row::is_chosen_first);
        let again = self.clicked == Some(row);
        self.select(row);
        self.clicked = Some(row);
        !is_first || again
    }

    /// The pointer is there now, and chooses nothing until it moves on.
    pub fn point(&mut self, at: (f32, f32)) {
        self.pointer = Some(at);
    }

    /// Remember where the trader's list is left, if one is open.
    fn leave(&mut self) {
        let last = self.open.last().copied();
        let Some((list, row)) = last.filter(|(screen, _)| screen.is_list()) else {
            return;
        };
        self.left.retain(|(left, ..)| *left != list);
        self.left.push((list, row, self.scroll));
    }

    pub fn update(&mut self, input: &Input) -> Option<Outcome> {
        if self.screen() == Screen::Title {
            return input.any.then(|| self.open(Screen::Main));
        }
        if let Some((action, control)) = self.waiting {
            return self.wait(action, control, input);
        }
        if let Some(tab) = self.tab_wanted(input) {
            return self.turn_to(Screen::Terminal(tab));
        }
        if let Some(section) = self.section_wanted(input) {
            return self.turn_to(section.screen());
        }
        let next = self.screen().across().filter(|_| input.across);
        let before = || self.screen().before().filter(|_| input.before);
        if let Some(list) = next.or_else(before) {
            // Each takes the place of the other, so that going back leaves both.
            self.leave();
            self.open.pop();
            return Some(self.open(list));
        }
        let count = self.page.rows.len();
        // Only a pointer that moves selects, or one lying still would fight the keys. Where it is
        // at first is not a move.
        let before = self.pointer.replace(input.pointer);
        let moved = before.is_some_and(|before| before != input.pointer);
        if let Some(setting) = self.dragged.filter(|_| input.holding && !input.back) {
            return moved.then(|| Outcome::Slide(setting, percent(input.pointer)));
        }
        self.dragged = None;
        if !input.back && self.pull_bar(input) {
            return None;
        }
        let under = self.row_at(input.pointer);
        let mut clicked = false;
        if let Some(row) = under {
            if input.click {
                clicked = self.click(row);
            } else if moved && !self.page.rows[row].is_chosen_first() {
                self.select(row);
            }
        }
        self.wheel(input);
        let is_long = self.page.window > 0;
        let (first, last) = (self.selected() == 0, self.selected() + 1 >= count);
        // A long list ends there: one would not notice being back at its start.
        if input.up && !(is_long && first) && count > 0 {
            self.select((self.selected() + count - 1) % count);
        }
        if input.down && !(is_long && last) && count > 0 {
            self.select((self.selected() + 1) % count);
        }
        if input.page_up || input.page_down {
            let [above, below] = self.more();
            let on = if input.page_down { below } else { above };
            if on > 0 {
                self.turn_the_page(input.page_down);
            } else {
                // Nothing further on is unseen.
                self.go_to_end(input.page_down);
            }
        }
        if input.home || input.end {
            self.go_to_end(input.end);
        }
        if let Some(row) = self.beside(input) {
            self.select(row);
        }
        self.follow();
        if input.back || (input.inventory && self.screen() == Screen::Stash) {
            return self.back();
        }
        let near = matches!(
            self.screen(),
            Screen::Lounge(..) | Screen::Workshop | Screen::Workbench
        );
        if input.inventory && near {
            return Some(self.open(Screen::Stash));
        }
        match *self.page.rows.get(self.selected())? {
            Row::Choice(..)
                if (input.choose || clicked) && self.why_shut(self.selected()).is_some() =>
            {
                Some(Outcome::Refused)
            }
            Row::Choice(_, act) if input.choose || clicked => self.act(act),
            Row::Deal(row) if input.choose || clicked => Some(Outcome::Deal(row, input.quick)),
            Row::Bind(action) if input.choose || clicked => {
                (self.waiting, self.moved) = (Some((action, None)), None);
                None
            }
            Row::Bind(action) if input.usual => Some(Outcome::Bind(action, action.usual())),
            Row::Look(number) if input.choose || clicked => match self.screen() {
                Screen::Looks(kind) => Some(Outcome::Wear(kind, number)),
                _ => None,
            },
            Row::Choice(..) | Row::Deal(_) | Row::Look(_) | Row::Bind(_) => None,
            Row::Slide(setting) => {
                if clicked && input.pointer.0 >= VALUES - 6.0 {
                    self.dragged = Some(setting);
                    return Some(Outcome::Slide(setting, percent(input.pointer)));
                }
                let turned = input.left || input.right;
                turned.then_some(Outcome::Adjust(setting, input.right))
            }
            Row::Adjust(setting) => {
                // Clicking left of the middle of the value turns it down, and its name is as good as the key that chooses.
                let (x, down) = (input.pointer.0, VALUES - 12.0..VALUES + 20.0);
                let up = clicked && !down.contains(&x);
                if input.right || input.choose || up {
                    Some(Outcome::Adjust(setting, true))
                } else if input.left || clicked {
                    Some(Outcome::Adjust(setting, false))
                } else {
                    None
                }
            }
        }
    }

    /// The nearest place in the region on the side that a key asks for.
    fn beside(&self, input: &Input) -> Option<usize> {
        if input.left == input.right {
            return None;
        }
        let (x, y) = self.dot(self.selected())?;
        let places = (0..self.page.places.len()).filter_map(|row| Some((row, self.dot(row)?)));
        let away = |&(_, (to, down)): &(usize, (f32, f32))| (to - x).hypot(down - y);
        let on_it = places.filter(|(_, (to, _))| if input.right { *to > x } else { *to < x });
        let nearest = on_it.min_by(|a, b| away(a).total_cmp(&away(b)));
        nearest.map(|(row, _)| row)
    }

    /// The tab that a key or a click asks for, on the booth's computer.
    fn tab_wanted(&self, input: &Input) -> Option<Tab> {
        let now = self.screen().tab()?;
        let (x, y) = input.pointer;
        let at = (x - layout::shift(self.width), y);
        let under = |tab: &Tab| input.click && layout::tab(*tab).holds(at);
        // On a list the arrows go along the types of things, and about the player along the pages.
        let has_rail = self.screen().is_list();
        let arrows = !has_rail && self.screen().section().is_none();
        if input.tab_left || (arrows && input.left) {
            now.beside(false)
        } else if input.tab_right || (arrows && input.right) {
            now.beside(true)
        } else {
            Tab::ALL.into_iter().find(under)
        }
    }

    /// The page about the player that a key or a click asks for, while one of them is open.
    fn section_wanted(&self, input: &Input) -> Option<Section> {
        let now = self.screen().section()?;
        if input.left != input.right {
            return now.beside(input.right);
        }
        let (x, y) = input.pointer;
        let at = (x - layout::shift(self.width), y);
        let mut all = Section::ALL.into_iter().enumerate();
        let under = all.find(|(i, section)| {
            layout::section(*i, matches!(section, Section::Looks(_))).holds(at)
        });
        under.filter(|_| input.click).map(|(_, section)| section)
    }

    /// Pages of the computer take each other's place, so that going back leaves it.
    fn turn_to(&mut self, screen: Screen) -> Option<Outcome> {
        if self.screen() == screen {
            return None;
        }
        self.leave();
        self.open.retain(|(open, _)| !open.in_terminal());
        Some(self.open(screen))
    }

    fn act(&mut self, act: Act) -> Option<Outcome> {
        if let Some(words) = act.asks_again().filter(|_| self.again.is_none()) {
            let row = self.selected();
            let was = std::mem::replace(&mut self.page.rows[row], Row::Choice(words, act));
            self.again = Some((row, was));
            return None;
        }
        Some(match act {
            Act::Open(screen) => self.open(screen),
            Act::Back => return self.back(),
            Act::Start(mode, map) => Outcome::Start(mode, map),
            Act::Spend(stat) => Outcome::Spend(stat),
            Act::Make(recipe) => Outcome::Make(recipe),
            Act::UsualKeys => {
                self.settle();
                Outcome::UsualKeys
            }
            Act::Range => Outcome::Range,
            Act::SetUp => Outcome::SetUp,
            Act::Round(round) => Outcome::Round(round),
            Act::Resume => Outcome::Resume,
            Act::Abandon => Outcome::Abandon,
            Act::Exit => Outcome::Exit,
        })
    }

    /// Every row says what it said at first.
    fn settle(&mut self) {
        if let Some((row, was)) = self.again.take() {
            self.page.rows[row] = was;
        }
    }

    pub fn open(&mut self, screen: Screen) -> Outcome {
        self.again = None;
        self.leave();
        let left = self.left.iter().find(|(list, ..)| *list == screen);
        // Its rows are given to it later, and there may be fewer by now.
        let (row, scroll) = left.map_or((0, 0), |&(_, row, scroll)| (row, scroll));
        self.open.push((screen, row));
        self.page = screen.page();
        (self.clicked, self.scroll) = (None, scroll);
        self.turned = 0.0;
        self.moved = None;
        Outcome::Opened(screen)
    }

    pub fn back(&mut self) -> Option<Outcome> {
        if matches!(self.screen(), Screen::Paused | Screen::RangePaused) {
            return Some(Outcome::Resume);
        }
        if self.open.len() == 1 {
            return None;
        }
        self.again = None;
        self.leave();
        self.open.pop();
        self.page = self.screen().page();
        (self.clicked, self.scroll) = (None, 0);
        self.follow();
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
    use crate::content::maps;
    use crate::menus::screens::{Group, Trade};

    const FACTORY: maps::Id = maps::Id::FIRST;

    /// Choose the row of this name with the keys.
    #[test]
    fn a_pointer_that_lies_on_a_row_does_not_choose_it_for_the_keys() {
        for screens in [&[Screen::Title][..], &[Screen::Paused]] {
            let mut pages = Pages::new(screens);
            if pages.screen() == Screen::Title {
                let any = true;
                pages.update(&Input {
                    any,
                    ..Default::default()
                });
            }
            let last = pages.page().rows.len() - 1;
            let points = (0..240).flat_map(|y| (0..426).map(move |x| (x as f32, y as f32)));
            let on_last = |at: &(f32, f32)| pages.row_at(*at) == Some(last);
            let pointer = points.into_iter().find(on_last).expect("it is somewhere");
            let lies = Input {
                pointer,
                ..Default::default()
            };
            pages.update(&lies);
            pages.update(&lies);
            assert_eq!(pages.selected(), 0);
            let (x, y) = pointer;
            pages.update(&Input {
                pointer: (x + 1.0, y),
                ..Default::default()
            });
            assert_eq!(pages.selected(), last, "it was moved");
        }
    }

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
        assert_eq!(
            labels(Screen::Workshop),
            ["Stash", "Workbench", "Gunbench", "Range", "Back"]
        );
        assert_eq!(labels(Screen::Play), ["The Tunnels", "The Arena", "Back"]);
        let wip = Screen::Wip("Insurance").page();
        assert_eq!((wip.title, wip.lines[0].as_str()), ("Insurance", "WIP"));
        assert_eq!(labels(Screen::Wip("Insurance")), ["Back"]);
        let recipes = labels(Screen::Workbench);
        assert_eq!((recipes[0], recipes[4]), ("Extra shelf", "Range"));
        assert_eq!(recipes[5..], ["Gunbench", "Radio", "Back"]);
    }

    #[test]
    fn a_shut_row_says_why_and_opens_nothing() {
        let mut pages = Pages::new(&[Screen::Main, Screen::Workshop]);
        pages.shut(vec![(Act::Range, "Build it")]);
        let row = labels(Screen::Workshop)
            .iter()
            .position(|row| *row == "Range");
        assert_eq!(pages.why_shut(row.unwrap()), Some("Build it"));
        assert_eq!(pages.why_shut(0), None);
        assert_eq!(choose(&mut pages, "Range"), Some(Outcome::Refused));
        assert_eq!(pages.screen(), Screen::Workshop);
        pages.shut(Vec::new());
        assert_eq!(choose(&mut pages, "Range"), Some(Outcome::Range));
    }

    #[test]
    fn the_menu_of_the_range_goes_back_to_the_lane() {
        let mut pages = Pages::new(&[Screen::RangePaused]);
        let back = Input {
            back: true,
            ..Default::default()
        };
        assert_eq!(pages.update(&back), Some(Outcome::Resume));
        assert_eq!(
            choose(&mut pages, "Set up the targets"),
            Some(Outcome::SetUp)
        );
        assert_eq!(choose(&mut pages, "Leave"), Some(Outcome::Abandon));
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
                    // The computer has its way back at the foot, which is no row.
                    let has_row = pages.page().rows.iter().any(|row| row.label() == "Back");
                    let left = if by_key || !has_row {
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
            Screen::Maps(Mode::Arena),
            Screen::Lounge(Mode::Tunnels, FACTORY.number()),
            Screen::Wip("The Arena"),
            Screen::Settings,
            Screen::Interface,
            Screen::Sound,
            Screen::Keys,
            Screen::Binds(Group::Guns),
            Screen::Workbench,
            Screen::Stash,
            Screen::Terminal(Tab::Traders),
            Screen::Buy(1),
        ] {
            assert!(seen.contains(&screen), "{screen:?} in {seen:?}");
        }
        // It asks first, and forgets that when one goes elsewhere.
        assert_eq!(choose(&mut pages, "Exit"), None);
        assert_eq!(
            choose(&mut pages, "Settings"),
            Some(Outcome::Opened(Screen::Settings))
        );
        assert_eq!(
            choose(&mut pages, "Back"),
            Some(Outcome::Opened(Screen::Main))
        );
        assert_eq!(choose(&mut pages, "Exit"), None);
        let sure = "Exit? Again to leave";
        assert_eq!(choose(&mut pages, sure), Some(Outcome::Exit));
    }

    #[test]
    fn a_new_key_is_waited_for() {
        let mut pages = Pages::new(&[Screen::Keys, Screen::Binds(Group::Guns)]);
        let (r, control) = (Button::Key(82), Button::Key(341));
        let press = |button, control| Input {
            pressed: Some(button),
            control,
            // Whatever it does otherwise.
            down: true,
            choose: true,
            ..Input::default()
        };
        assert_eq!(choose(&mut pages, "Reload"), None);
        assert_eq!(pages.waiting(), Some(Action::Reload));
        assert_eq!(pages.update(&Input::default()), None);
        let bound = |bind| Some(Outcome::Bind(Action::Reload, bind));
        assert_eq!(pages.update(&press(r, false)), bound(Bind::of(r)));
        assert_eq!(pages.waiting(), None);
        assert_eq!(
            pages.page().rows[pages.selected()],
            Row::Bind(Action::Reload)
        );

        // Control with a key, and Control alone.
        let held = Input {
            control: true,
            ..Input::default()
        };
        for follows in [true, false] {
            choose(&mut pages, "Reload");
            assert_eq!(pages.update(&press(control, true)), None);
            assert_eq!(pages.update(&held), None);
            let (outcome, with_control) = match follows {
                true => (pages.update(&press(r, true)), true),
                false => (pages.update(&Input::default()), false),
            };
            let button = if follows { r } else { control };
            assert_eq!(
                outcome,
                bound(Bind {
                    button,
                    with_control
                })
            );
        }
        // Aiming lasts as long as its key, so Control is one like any other.
        choose(&mut pages, "Aim");
        let aims = Some(Outcome::Bind(Action::Aim, Bind::of(control)));
        assert_eq!(pages.update(&press(control, true)), aims);

        choose(&mut pages, "Aim");
        let back = Input {
            back: true,
            ..Input::default()
        };
        assert_eq!(pages.update(&back), None);
        assert_eq!(pages.waiting(), None);
        let usual = Input {
            usual: true,
            ..Input::default()
        };
        let usually = Outcome::Bind(Action::Aim, Action::Aim.usual());
        assert_eq!(pages.update(&usual), Some(usually));
        assert_eq!(pages.update(&back), Some(Outcome::Opened(Screen::Keys)));
        assert_eq!(choose(&mut pages, "Usual keys"), None, "it asks first");
        let sure = "All keys? Again to reset";
        assert_eq!(choose(&mut pages, sure), Some(Outcome::UsualKeys));
    }

    #[test]
    fn raids_start_resume_and_end() {
        let mut lounge = Pages::new(&[Screen::Lounge(Mode::Tunnels, 1)]);
        let start = Some(Outcome::Start(Mode::Tunnels, 1));
        assert_eq!(choose(&mut lounge, "Ready"), start);
        let mut paused = Pages::new(&[Screen::Paused]);
        let asks = Some(Outcome::Opened(Screen::GiveUp));
        assert_eq!(choose(&mut paused, "Give up"), asks);
        assert_eq!(
            choose(&mut paused, "No"),
            Some(Outcome::Opened(Screen::Paused))
        );
        assert_eq!(choose(&mut paused, "Give up"), asks);
        assert_eq!(choose(&mut paused, "Give up"), Some(Outcome::Abandon));
        let mut paused = Pages::new(&[Screen::Paused]);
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
        // It comes from somewhere else.
        assert_eq!(pages.update(&Input::default()), None);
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
        let adjust = |up| Some(Outcome::Adjust(Setting::Sensitivity, up));
        assert_eq!(at(VALUES), adjust(false));
        assert_eq!(at(VALUES + 40.0), adjust(true));
        assert_eq!(at(LEFT), adjust(true), "its name");
        assert_eq!(at(400.0), None);
    }

    #[test]
    fn maps_are_chosen_with_keys_and_mouse() {
        let row = |id| maps::number(id).unwrap();
        let mut pages = Pages::new(&[Screen::Play, Screen::Maps(Mode::Tunnels)]);
        pages.select(row("factory"));
        let key = |left| Input {
            left,
            right: !left,
            ..Input::default()
        };
        assert_eq!(pages.update(&key(true)), None);
        assert_eq!(pages.selected(), row("carpathia"));
        for id in ["forest", "moor"] {
            pages.update(&key(true));
            assert_eq!(pages.selected(), row(id));
        }
        pages.update(&key(true));
        assert_eq!(pages.selected(), row("moor"), "nothing is further west");
        for id in ["forest", "carpathia", "dam"] {
            pages.update(&key(false));
            assert_eq!(pages.selected(), row(id));
        }
        // In a picture of any shape, all of them can be clicked, and Back below them.
        for width in [320.0, 427.0, 560.0] {
            for number in 0..pages.page().rows.len() {
                let mut pages = Pages::new(&[Screen::Play, Screen::Maps(Mode::Tunnels)]);
                pages.fit(width);
                let pointer = (pages.row_left(number) + 4.0, pages.row_top(number) + 5.0);
                assert!((0.0..width).contains(&pointer.0) && pointer.1 < 240.0);
                let click = Input {
                    pointer,
                    click: true,
                    ..Input::default()
                };
                let to = match maps::all().get(number) {
                    Some(map) if map.is_open() => Screen::Lounge(Mode::Tunnels, number),
                    Some(map) => Screen::Wip(map.name),
                    None => Screen::Play,
                };
                assert_eq!(pages.update(&click), Some(Outcome::Opened(to)));
            }
        }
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
                // From a list, where the arrows are for something else.
                let mut list = Pages::new(&[Screen::Main, traders, Screen::Buy(1)]);
                let right = Input {
                    right: true,
                    ..nothing
                };
                assert_eq!(list.update(&right), None);
                assert_eq!(list.update(&key(false)), Some(Outcome::Opened(market)));
                // Also out of a list that was opened there.
                assert_eq!(
                    choose(&mut pages, "MAGPIE"),
                    Some(Outcome::Opened(Screen::Buy(3)))
                );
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
            let main = Some(Outcome::Opened(Screen::Main));
            assert_eq!(pages.update(&back), main, "in one step");
        }
    }

    /// The button that spends a point is below all of them.
    #[test]
    fn a_pointer_on_its_way_chooses_no_stat() {
        let mut pages = Pages::new(&[Screen::Main, Screen::Terminal(Tab::Character)]);
        let at = |pages: &Pages, row: usize| (pages.left() + 20.0, pages.row_top(row) + 6.0);
        let there = at(&pages, 3);
        assert_eq!(pages.update(&press(|input| input.pointer = there)), None);
        assert_eq!(pages.selected(), 0);
        let click = press(|input| (input.pointer, input.click) = (there, true));
        assert_eq!(pages.update(&click), None, "it only chooses");
        assert_eq!(pages.selected(), 3);
        let below = at(&pages, 4);
        assert_eq!(pages.update(&press(|input| input.pointer = below)), None);
        assert_eq!(pages.selected(), 3);
        assert_eq!(pages.update(&click), Some(Outcome::Spend(Stat::Stamina)));
    }

    /// The list of what one trader sells, this long.
    fn deals(count: usize) -> Pages {
        let traders = Screen::Terminal(Tab::Traders);
        let mut pages = Pages::new(&[Screen::Main, traders, Screen::Buy(1)]);
        pages.list(count);
        pages
    }

    fn press(change: impl Fn(&mut Input)) -> Input {
        let mut input = Input::default();
        change(&mut input);
        input
    }

    #[test]
    fn a_long_list_goes_up_and_down_with_wheel_bar_and_pages() {
        for width in [320.0, 427.0] {
            let mut pages = deals(40);
            pages.fit(width);
            let away = Input::default();
            let wheel = |wheel| Input { wheel, ..away };
            pages.update(&wheel(-1.0));
            assert_eq!((pages.scroll(), pages.selected()), (1, 1));
            // Touchpads turn it bit by bit.
            for _ in 0..4 {
                pages.update(&wheel(-0.25));
            }
            assert_eq!((pages.scroll(), pages.selected()), (2, 2));
            // What is under the pointer is not chosen by that.
            let pointer = (pages.left() + 20.0, pages.row_top(4) + 3.0);
            pages.update(&Input { pointer, ..away });
            pages.update(&Input {
                pointer,
                ..wheel(-3.0)
            });
            assert_eq!((pages.scroll(), pages.selected()), (5, 5));
            pages.update(&wheel(-90.0));
            assert_eq!((pages.scroll(), pages.more()), (28, [28, 0]));
            pages.update(&wheel(90.0));
            assert_eq!((pages.scroll(), pages.selected()), (0, 11));

            // The bar, however far the pointer strays from it, until it is let go.
            let [groove, knob] = pages.bar().unwrap();
            assert!(knob.high < groove.high);
            let x = groove.x;
            let hold = |x, y, click| Input {
                pointer: (x, y),
                click,
                holding: true,
                ..away
            };
            let foot = groove.y + groove.high;
            assert_eq!(pages.update(&hold(x, foot - 1.0, true)), None);
            assert_eq!(pages.scroll(), 28);
            assert_eq!(pages.update(&hold(3.0, groove.y - 40.0, false)), None);
            assert_eq!((pages.scroll(), pages.selected()), (0, 11));
            pages.update(&away);
            pages.update(&hold(x, foot, false));
            assert_eq!(pages.scroll(), 0);
        }
        // All of a short one is seen, and the wheel goes from row to row.
        let mut pages = deals(3);
        assert!(pages.bar().is_none());
        for (wheel, row) in [(-1.0, 1), (-9.0, 2), (1.0, 1), (9.0, 0)] {
            pages.update(&press(|input| input.wheel = wheel));
            assert_eq!(pages.selected(), row);
        }
    }

    #[test]
    fn pages_and_keys_reach_both_ends() {
        let [down, up] = [press(|i| i.page_down = true), press(|i| i.page_up = true)];
        let [home, end] = [press(|i| i.home = true), press(|i| i.end = true)];
        let mut pages = deals(30);
        for (scroll, row) in [(12, 12), (18, 18), (18, 29), (18, 29)] {
            assert_eq!(pages.update(&down), None);
            assert_eq!((pages.scroll(), pages.selected()), (scroll, row));
        }
        for (scroll, row) in [(6, 6), (0, 0), (0, 0)] {
            pages.update(&up);
            assert_eq!((pages.scroll(), pages.selected()), (scroll, row));
        }
        pages.update(&press(|input| input.down = true));
        pages.update(&up);
        assert_eq!(pages.selected(), 0, "it was the second");
        pages.update(&end);
        assert_eq!((pages.scroll(), pages.selected()), (18, 29));
        pages.update(&home);
        assert_eq!((pages.scroll(), pages.selected()), (0, 0));
        // One that is all seen.
        pages.list(3);
        for (key, row) in [(&down, 2), (&up, 0), (&end, 2), (&home, 0)] {
            pages.update(key);
            assert_eq!(pages.selected(), row);
        }
        // Everywhere else they do what they did: nothing.
        let mut pages = Pages::new(&[Screen::Main]);
        for key in [&down, &up, &end, &home] {
            assert_eq!(pages.update(key), None);
            assert_eq!(pages.selected(), 0);
        }
    }

    #[test]
    fn a_page_with_nothing_to_choose_minds_no_key() {
        let market = Pages::new(&[Screen::Main, Screen::Market(Trade::Buy)]);
        for mut pages in [deals(0), market] {
            for key in [
                press(|i| i.up = true),
                press(|i| i.down = true),
                press(|i| i.page_up = true),
                press(|i| i.page_down = true),
                press(|i| i.home = true),
                press(|i| i.end = true),
                press(|i| i.wheel = -1.0),
                press(|i| i.choose = true),
                press(|i| (i.click, i.pointer) = (true, (150.0, 55.0))),
            ] {
                assert_eq!(pages.update(&key), None);
                assert_eq!((pages.selected(), pages.scroll()), (0, 0));
            }
            let back = pages.update(&press(|input| input.back = true));
            assert!(matches!(back, Some(Outcome::Opened(_))));
        }
    }

    #[test]
    fn a_list_is_found_again_as_it_was_left() {
        let (buy, sell) = (Screen::Buy(1), Screen::Sell(1));
        let back = press(|input| input.back = true);
        let across = press(|input| input.across = true);
        let tab = press(|input| input.tab_right = true);
        let at = |pages: &Pages| (pages.scroll(), pages.selected());
        let mut pages = deals(40);
        pages.scroll_to(20);
        pages.select(23);

        // From one list to the other and back.
        assert_eq!(pages.update(&across), Some(Outcome::Opened(sell)));
        pages.list(19);
        assert_eq!(at(&pages), (0, 0), "that is another one");
        pages.scroll_to(3);
        assert_eq!(pages.update(&across), Some(Outcome::Opened(buy)));
        pages.list(40);
        assert_eq!(at(&pages), (20, 23));
        // Escape leaves both, and the trader is still chosen.
        let traders = Screen::Terminal(Tab::Traders);
        assert_eq!(pages.update(&back), Some(Outcome::Opened(traders)));
        assert_eq!(choose(&mut pages, "FOREMAN"), Some(Outcome::Opened(buy)));
        pages.list(40);
        assert_eq!(at(&pages), (20, 23));
        // Another tab, and out of the computer.
        pages.update(&tab);
        pages.update(&back);
        assert_eq!(pages.screen(), Screen::Main);
        pages.open(sell);
        pages.list(19);
        assert_eq!(at(&pages), (3, 3));

        // There may be fewer by now, or none.
        for (count, now) in [(14, (2, 13)), (8, (0, 7)), (0, (0, 0))] {
            pages.open(buy);
            pages.list(40);
            pages.scroll_to(20);
            pages.select(23);
            pages.update(&back);
            pages.open(buy);
            pages.list(count);
            pages.update(&Input::default());
            assert_eq!(at(&pages), now);
        }
        // Another trader's begins at its first row.
        pages.open(Screen::Buy(2));
        assert_eq!(at(&pages), (0, 0));
    }

    #[test]
    fn a_list_longer_than_the_glass_can_be_walked_to_its_end() {
        let mut pages = deals(20);
        let key = |down: bool| Input {
            up: !down,
            down,
            ..Input::default()
        };
        for row in 1..20 {
            assert_eq!(pages.update(&key(true)), None);
            assert_eq!(pages.selected(), row);
            assert!(pages.shows(row), "{row}");
        }
        assert_eq!((pages.scroll(), pages.more()), (8, [8, 0]));
        assert!(!pages.shows(7));
        let choose = press(|input| input.choose = true);
        assert_eq!(pages.update(&choose), Some(Outcome::Deal(19, false)));
        let all = press(|input| (input.choose, input.quick) = (true, true));
        assert_eq!(pages.update(&all), Some(Outcome::Deal(19, true)));
        // There it ends, and the same way back up to the first.
        pages.update(&key(true));
        assert_eq!((pages.selected(), pages.scroll()), (19, 8));
        for row in (0..19).rev() {
            pages.update(&key(false));
            assert_eq!(pages.selected(), row);
        }
        pages.update(&key(false));
        assert_eq!((pages.selected(), pages.more()), (0, [0, 8]));
        for _ in 0..19 {
            pages.update(&key(true));
        }
        // Selling the last one leaves the new last one chosen.
        pages.list(19);
        assert_eq!((pages.selected(), pages.scroll()), (18, 7));
    }

    #[test]
    fn a_click_chooses_and_a_second_one_there_is_meant() {
        for width in [320.0, 427.0] {
            let mut pages = deals(20);
            pages.fit(width);
            let click = |pages: &Pages, row| Input {
                pointer: (pages.left() + 20.0, pages.row_top(row) + 3.0),
                click: true,
                ..Input::default()
            };
            let deal = |row| Some(Outcome::Deal(row, false));
            // To point at one does nothing.
            let points = Input {
                click: false,
                ..click(&pages, 3)
            };
            assert_eq!(pages.update(&points), None);
            assert_eq!(pages.selected(), 0);
            // Not even the one that is chosen already is meant at once.
            for row in [0, 3] {
                assert_eq!(pages.update(&click(&pages, row)), None);
                assert_eq!(pages.selected(), row);
            }
            // And as often as one likes.
            for _ in 0..2 {
                assert_eq!(pages.update(&click(&pages, 3)), deal(3));
            }
            // It takes two anew after the keys, and after another one.
            pages.update(&press(|input| input.down = true));
            pages.update(&press(|input| input.up = true));
            for row in [3, 4, 3] {
                assert_eq!(pages.update(&click(&pages, row)), None);
            }
            assert_eq!(pages.update(&click(&pages, 3)), deal(3));
            // On the picture, too, but not beside the row.
            let mut input = click(&pages, 3);
            input.pointer.0 = layout::PICTURE + layout::shift(width) + 1.0;
            assert_eq!(pages.update(&input), deal(3));
            input.pointer.0 = layout::ABOUT.0 + layout::shift(width);
            assert_eq!(pages.update(&input), None);
            // Another list, where the same row is something else.
            pages.restart(3);
            assert_eq!(pages.update(&click(&pages, 3)), None);
        }
        // Traders are opened at once, as every other row is.
        let mut pages = Pages::new(&[Screen::Terminal(Tab::Traders)]);
        let pointer = (pages.left() + 20.0, pages.row_top(1) + 3.0);
        let click = Input {
            pointer,
            click: true,
            ..Input::default()
        };
        let foreman = Some(Outcome::Opened(Screen::Buy(1)));
        assert_eq!(pages.update(&click), foreman);
        assert_eq!(pages.update(&click), None, "it only chooses there");
    }

    #[test]
    fn only_a_trader_who_does_both_has_another_list() {
        for (at, trader) in crate::content::traders::all().iter().enumerate() {
            let has_both = !trader.sells.is_empty() && !trader.takes.is_empty();
            assert_eq!(Screen::Buy(at).across().is_some(), has_both);
        }
        assert_eq!(Screen::Buy(1).across(), Some(Screen::Sell(1)));
        assert_eq!(Screen::Sell(1).across(), Some(Screen::Buy(1)));
        assert_eq!(Screen::Main.across(), None);
    }

    #[test]
    fn the_stash_goes_back_to_where_it_was_opened() {
        for from in [
            Screen::Workbench,
            Screen::Workshop,
            Screen::Lounge(Mode::Tunnels, 1),
        ] {
            let tab = Input {
                inventory: true,
                ..Input::default()
            };
            let mut pages = Pages::new(&[Screen::Main, from]);
            let stash = Some(Outcome::Opened(Screen::Stash));
            assert_eq!(pages.update(&tab), stash);
            assert_eq!(pages.update(&tab), Some(Outcome::Opened(from)));
            if from == Screen::Workbench {
                continue;
            }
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
            Screen::Interface,
            Screen::Sound,
            Screen::Keys,
            Screen::Binds(Group::Guns),
            Screen::Workbench,
            Screen::Lounge(Mode::Tunnels, 1),
        ];
        for screen in screens {
            let pages = Pages::new(&[screen]);
            let end = pages.row_top(pages.page().rows.len());
            assert!(end <= 240.0 - LINE, "{screen:?} ends at {end}");
        }
    }
}
