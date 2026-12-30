//! The window on which a gun is looked at and its parts are changed. The gun is turned with the
//! mouse and its places are marked on it. Parts are dragged there and away, or chosen from what
//! goes to a place. It lies beside the tiles and is moved by its title.

mod compare;
mod draw;
mod list;

use std::cell::Cell;
use std::collections::BTreeSet;

use backup_sim::stash::{Id, Stash};

pub use draw::Drawn;
use list::{From, Row};

use super::drag::Subject;
use super::inspect::voxel;
use super::layout::Area;
use crate::content::models::{self, Whose};
use crate::logging::events;
use crate::loot::Deed;
use crate::menus::input::Input;
use crate::menus::places;
use crate::menus::turning::Turning;
use crate::storage::stash::Locker;

/// From the right, straight, so that the places are where one looks for them.
const FIRST: (f32, f32) = (-90.0, -6.0);
const WIDE: f32 = 172.0;
/// Of the title, with the cross at its end.
const TITLE: f32 = 12.0;
/// How high the gun is seen, by itself and with a list below it.
const GUN: (f32, f32) = (75.0, 62.0);
/// So that a gun fits in there.
const CLOSENESS: (f32, f32) = (0.62, 0.52);
/// A row of the list, and every other line.
const ROW: f32 = 10.0;
/// So many rows of the list are seen at once, and so many lines about the chosen one.
const SEEN: usize = 4;
/// How wide the bar beside them is.
const BAR: f32 = 4.0;
const LINES: usize = 3;
/// How wide a letter usually is.
const LETTER: f32 = 5.7;
/// How wide the words are that take a part off.
const BUTTON: f32 = 64.0;
/// How far it may go up, below the title of the page, and down.
const ENDS: (f32, f32) = (46.0, 238.0);
/// Where it opens first: below what is in the backpack.
const OPENS: (f32, f32) = (252.0, 122.0);
/// How far from a mark on the gun a click still means it.
const NEAR: f32 = 6.0;
/// How far something is pulled before it comes along.
const PULL: f32 = 4.0;
/// The place that most come for.
const USUAL: &str = "Sight";

thread_local! {
    /// Where it was moved to, as long as the game runs.
    static CORNER: Cell<(f32, f32)> = const { Cell::new(OPENS) };
}

/// What the player wants by what they did on it.
#[derive(Clone, Debug, PartialEq)]
pub enum Wish {
    Nothing,
    Close,
    Do(Deed),
    /// See the list of what can be done with it.
    Ask(Id),
    /// Take this along with the mouse.
    Pull(Id),
    /// Know all about something.
    Details(Subject),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Parts {
    pub gun: Id,
    /// The number of the chosen place.
    at: Option<u8>,
    row: Option<usize>,
    /// The first row that is seen.
    top: usize,
    /// What the wheel was turned beyond the last whole row: fine ones turn by less at a time.
    turned: f32,
    /// Whether the bar beside the list is held.
    pulls_bar: bool,
    /// Its top left corner without a list, which makes it grow upwards if it has to.
    corner: (f32, f32),
    /// Where the pointer has hold of its title, from that corner.
    title: Option<(f32, f32)>,
    /// Where the right button went down on the gun itself, until it is let go.
    asks: Option<(f32, f32)>,
    /// A part that the pointer went down on, and where.
    pressed: Option<((f32, f32), Id)>,
    /// Whether something is dragged, and so no list is in the way.
    is_dragged_to: bool,
    width: f32,
    turning: Turning,
    /// The places that are there now, from the back of the gun to its front.
    places: Vec<list::Spot>,
    /// What each voxel of the gun belongs to.
    whose: Option<Whose>,
    /// The place of the part that the left button went down on, and where. Let go of there it is
    /// chosen, and pulled the gun is turned.
    taps: Option<((f32, f32), u8)>,
    rows: Vec<Row>,
    /// What those were made from.
    known: Option<(Option<u8>, Stash)>,
}

impl Parts {
    pub fn new(gun: Id, width: f32) -> Self {
        Self {
            gun,
            at: None,
            row: None,
            top: 0,
            turned: 0.0,
            pulls_bar: false,
            corner: CORNER.get(),
            title: None,
            asks: None,
            pressed: None,
            is_dragged_to: false,
            width,
            turning: Turning::from_afar(FIRST, CLOSENESS.0),
            places: Vec::new(),
            whose: None,
            taps: None,
            rows: Vec::new(),
            known: None,
        }
    }

    /// Work out what there is, if anything changed.
    pub fn look(&mut self, locker: &Locker, fixed: &BTreeSet<Id>, in_raid: bool) {
        let is_known = |(at, stash): &(Option<u8>, Stash)| *at == self.at && *stash == locker.stash;
        if self.known.as_ref().is_some_and(is_known) {
            return;
        }
        let whose = || locker.gun(self.gun).map(|gun| models::whose(&gun));
        let found = list::places(locker, self.gun).and_then(|places| {
            // It stays the same as long as only another place is chosen.
            let is_same = self
                .known
                .as_ref()
                .is_some_and(|(_, stash)| *stash == locker.stash);
            let whose = if is_same {
                self.whose.take()
            } else {
                whose().transpose()?
            };
            Ok((places, whose))
        });
        match found {
            Ok((places, whose)) => (self.places, self.whose) = (places, whose),
            Err(error) => {
                let error = format!("{error:#}");
                tracing::warn!(event = events::DETAILS_MISSING, error);
            }
        }
        // It may have gone with what brought it.
        if self
            .at
            .is_some_and(|at| self.places.iter().all(|spot| spot.at != at))
        {
            self.choose(None);
        }
        let rows = self
            .at
            .map(|at| list::rows(locker, self.gun, at, fixed, in_raid));
        self.rows = rows.unwrap_or_default();
        self.row = self.row.filter(|row| *row < self.rows.len());
        self.known = Some((self.at, locker.stash.clone()));
    }

    fn has_list(&self) -> bool {
        self.at.is_some() && !self.is_dragged_to
    }

    /// All of it, always whole on the screen.
    pub fn area(&self) -> Area {
        let compact = TITLE + GUN.0 + ROW + 1.0;
        let high = match self.has_list() {
            true => TITLE + GUN.1 + ROW * (2 + SEEN + LINES) as f32 + 6.0,
            false => compact,
        };
        let (x, y) = self.corner;
        let x = x.min(self.width - WIDE - 2.0).max(2.0);
        let y = y.clamp(ENDS.0, ENDS.1 - compact);
        let y = if y + high > ENDS.1 {
            y + compact - high
        } else {
            y
        };
        Area {
            x: x.round(),
            y: y.max(ENDS.0).round(),
            wide: WIDE,
            high,
        }
    }

    pub fn holds(&self, point: (f32, f32)) -> bool {
        self.area().holds(point)
    }

    fn cross(&self) -> Area {
        let area = self.area();
        Area {
            x: area.x + area.wide - TITLE,
            wide: TITLE,
            high: TITLE,
            ..area
        }
    }

    /// Where the gun is seen.
    fn room(&self) -> Area {
        let area = self.area();
        let high = if self.has_list() { GUN.1 } else { GUN.0 };
        Area {
            y: area.y + TITLE,
            high,
            ..area
        }
    }

    /// The row of the list that is so far down.
    fn line(&self, down: usize) -> Area {
        let room = self.room();
        let y = room.y + room.high + ROW * (down + 1) as f32;
        Area {
            y,
            high: ROW,
            ..room
        }
    }

    /// The groove beside the list and what moves in it, if there is more than is seen.
    fn bar(&self) -> Option<[Area; 2]> {
        let (rows, first) = (self.rows.len(), self.line(0));
        let last = rows.checked_sub(SEEN).filter(|last| *last > 0)?;
        let groove = Area {
            x: first.x + first.wide - BAR,
            wide: BAR,
            high: ROW * SEEN as f32,
            ..first
        };
        let high = (groove.high * SEEN as f32 / rows as f32).round().max(5.0);
        let along = self.top.min(last) as f32 / last as f32;
        let knob = Area {
            y: groove.y + ((groove.high - high) * along).round(),
            high,
            ..groove
        };
        Some([groove, knob])
    }

    /// The bar is held, or let go of. Whether the mouse is busy with it.
    fn pull_bar(&mut self, input: &Input) -> bool {
        self.pulls_bar &= input.holding;
        let Some([groove, knob]) = self.bar().filter(|_| self.has_list()) else {
            self.pulls_bar = false;
            return false;
        };
        self.pulls_bar |= input.click && groove.holds(input.pointer);
        if self.pulls_bar {
            let last = (self.rows.len() - SEEN) as f32;
            let along = input.pointer.1 - groove.y - knob.high / 2.0;
            let along = along / (groove.high - knob.high);
            self.top = (along.clamp(0.0, 1.0) * last).round() as usize;
        }
        self.pulls_bar
    }

    /// Where the places are seen, by their numbers.
    fn marks(&self) -> Vec<(u8, (f32, f32))> {
        let room = self.room();
        let side = self.turning.seen_from(FIRST);
        let mut before: Vec<(f32, f32)> = Vec::new();
        let marks = self.places.iter().map(|spot| {
            // Some are in the same place: then one is as little below or above it as there is room.
            // That is told from the side, so that they stay at their parts when the gun is turned.
            let (x, y) = side.seen_at(spot.point, room, self.width);
            let is_free = |y: f32| {
                let mut others = before.iter();
                !others.any(|(a, b)| (a - x).abs() < NEAR && (b - y).abs() < NEAR)
            };
            let mut steps = (0..).flat_map(|step| [step as f32 * NEAR, step as f32 * -NEAR]);
            let step = steps.find(|step| is_free(y + step)).unwrap_or_default();
            before.push((x, y + step));
            let (x, y) = self.turning.seen_at(spot.point, room, self.width);
            let x = x.clamp(room.x + 5.0, room.x + room.wide - 5.0);
            let y = (y + step).clamp(room.y + 5.0, room.y + room.high - 5.0);
            (spot.at, (x, y))
        });
        marks.collect()
    }

    /// The place that is meant by a point.
    pub fn place_at(&self, (x, y): (f32, f32)) -> Option<u8> {
        let off = |(_, (a, b)): &(u8, (f32, f32))| (a - x).hypot(b - y);
        let marks = self.marks().into_iter().filter(|mark| off(mark) < NEAR);
        marks
            .min_by(|a, b| off(a).total_cmp(&off(b)))
            .map(|(at, _)| at)
    }

    /// The place whose mark or part is pointed at. A mark is meant first, as it may be on a part of
    /// another place.
    pub fn pointed(&self, point: (f32, f32)) -> Option<u8> {
        self.place_at(point).or_else(|| self.part_at(point))
    }

    /// The place of the part that is seen at a point.
    fn part_at(&self, point: (f32, f32)) -> Option<u8> {
        let (room, whose) = (self.room(), self.whose.as_ref()?);
        if !room.holds(point) {
            return None;
        }
        let (from, along) = self.turning.line_at(point, room, self.width);
        let large = voxel(whose.size);
        let from = [from.x, from.y, from.z].map(|n| n / large);
        let place = whose.first_on(from, [along.x, along.y, along.z])?;
        let name = places::title(place);
        let mut spots = self.places.iter();
        let spot = spots.find(|spot| spot.name == name && spot.part.is_some())?;
        Some(spot.at)
    }

    /// The place that things are looked for: the one pointed at, or else the chosen one.
    pub fn looks_for(&self, point: (f32, f32)) -> Option<u8> {
        self.pointed(point).or(self.at)
    }

    /// The names of the pointed and the chosen place, each beside its mark. Where both would be over
    /// each other only the pointed one is named.
    fn labels(&self, pointed: Option<u8>, is_held: bool) -> Vec<(&str, Area)> {
        let room = self.room();
        let chosen = self.at.filter(|at| !is_held && Some(*at) != pointed);
        let marks = self.marks();
        let mut labels: Vec<(&str, Area)> = Vec::new();
        for at in [pointed, chosen].into_iter().flatten() {
            let Some((_, (x, y))) = marks.iter().find(|(place, _)| *place == at) else {
                continue;
            };
            let name = self.name_of(at);
            let wide = name.len() as f32 * LETTER;
            // Above it, or below it where the window ends.
            let up = if y - ROW - 6.0 > room.y {
                -ROW - 5.0
            } else {
                4.0
            };
            let ends = (room.x + 3.0, room.x + room.wide - wide - 3.0);
            let area = Area {
                x: (x - wide / 2.0).max(ends.0).min(ends.1),
                y: y + up,
                wide,
                high: ROW,
            };
            let meets = |other: &Area| {
                let beside = other.x + other.wide < area.x || area.x + area.wide < other.x;
                !beside && (other.y - area.y).abs() < ROW
            };
            if !labels.iter().any(|(_, other)| meets(other)) {
                labels.push((name, area));
            }
        }
        labels
    }

    /// What a click right below the list takes off: what is at the chosen place, as long as nothing
    /// else is chosen.
    fn taken_off(&self) -> Option<Id> {
        match self.rows.first()?.from {
            From::There(id) if self.has_list() && self.row.is_none() => Some(id),
            _ => None,
        }
    }

    /// Where that click goes.
    fn button(&self) -> Area {
        let line = self.line(SEEN);
        Area {
            x: line.x + 3.0,
            y: line.y + 2.0,
            wide: BUTTON,
            ..line
        }
    }

    fn name_of(&self, at: u8) -> &str {
        let spot = self.places.iter().find(|spot| spot.at == at);
        spot.map_or("", |spot| &spot.name)
    }

    fn chosen(&self) -> Option<&Row> {
        self.rows.get(self.row?)
    }

    pub fn choose(&mut self, at: Option<u8>) {
        if self.at.is_some() != at.is_some() {
            let (alone, above) = CLOSENESS;
            self.turning
                .go_to(if at.is_some() { above } else { alone }, 0.0);
        }
        (self.at, self.row, self.top) = (at, None, 0);
    }

    /// Once something was done, so that nobody undoes it by mistake.
    pub fn done(&mut self) {
        (self.row, self.top) = (None, 0);
    }

    /// One step back. Returns whether it stays open.
    pub fn back(&mut self) -> bool {
        if self.row.is_some() {
            self.done();
        } else if self.at.is_some() {
            self.choose(None);
        } else {
            return false;
        }
        true
    }

    /// Something is dragged, or a list is open that has the mouse and the keys.
    pub fn wait(&mut self, input: &Input, is_dragging: bool, delta: f32) {
        (self.width, self.is_dragged_to) = (input.width, is_dragging);
        (self.pressed, self.title, self.asks, self.taps) = (None, None, None, None);
        let nothing = Input {
            pointer: input.pointer,
            width: input.width,
            ..Input::default()
        };
        self.turning.update(&nothing, self.room(), 0.0, delta);
    }

    /// The first click on a row chooses it and the second does it, as everywhere.
    pub fn update(&mut self, input: &Input, delta: f32) -> Wish {
        (self.width, self.is_dragged_to) = (input.width, false);
        let (x, y) = input.pointer;
        if let Some((by_x, by_y)) = self.title.filter(|_| input.holding) {
            self.corner = (x - by_x, y - by_y);
            // It does not go further than it is seen to go.
            let compact = TITLE + GUN.0 + ROW + 1.0;
            self.corner.0 = self.corner.0.min(self.width - WIDE - 2.0).max(2.0);
            self.corner.1 = self.corner.1.clamp(ENDS.0, ENDS.1 - compact);
            CORNER.set(self.corner);
        } else {
            self.title = None;
        }
        if let Some((from, id)) = self.pressed {
            if !input.holding {
                self.pressed = None;
            } else if (from.0 - x).hypot(from.1 - y) > PULL {
                self.pressed = None;
                return Wish::Pull(id);
            }
        }
        // Pulled with the right button the gun is moved, and a click with it asks.
        if let Some((from_x, from_y)) = self.asks {
            if (from_x - x).hypot(from_y - y) > PULL {
                self.asks = None;
            } else if !input.shoving {
                self.asks = None;
                return Wish::Ask(self.gun);
            }
        }
        if let Some((from, at)) = self.taps {
            if (from.0 - x).hypot(from.1 - y) > PULL {
                self.taps = None;
            } else if !input.holding {
                self.taps = None;
                self.choose(Some(at));
                return Wish::Nothing;
            }
        }
        let is_inside = self.holds(input.pointer);
        let mark = self.place_at(input.pointer).filter(|_| is_inside);
        let part_at = |at| self.places.iter().find(|spot| spot.at == at)?.part;
        if is_inside && (input.click || input.context) {
            let Area { y: top, .. } = self.area();
            if self.cross().holds(input.pointer) {
                return if input.click {
                    Wish::Close
                } else {
                    Wish::Nothing
                };
            }
            if y < top + TITLE {
                self.title = input
                    .click
                    .then_some((x - self.corner.0, y - self.corner.1));
                return Wish::Nothing;
            }
            if let Some(at) = mark {
                let part = part_at(at);
                if input.context {
                    return Wish::Ask(part.unwrap_or(self.gun));
                }
                if let Some(id) = part.filter(|_| input.quick) {
                    return Wish::Do(Deed::Across(id));
                }
                self.pressed = part.map(|id| (input.pointer, id));
                self.choose(Some(at));
                return Wish::Nothing;
            }
        }
        let room = self.room();
        let is_on_gun = room.holds(input.pointer);
        if is_inside && is_on_gun && input.context {
            self.asks = Some(input.pointer);
        }
        if is_inside && input.click {
            let part = self.part_at(input.pointer);
            self.taps = part.map(|at| (input.pointer, at));
        }
        let wheel = if is_on_gun { input.wheel } else { 0.0 };
        self.turning.update(input, room, wheel, delta);
        if self.has_list() && is_inside && !is_on_gun {
            let last = self.rows.len().saturating_sub(SEEN);
            if self.pull_bar(input) {
                return Wish::Nothing;
            }
            self.turned -= input.wheel;
            let by = self.turned.trunc();
            self.turned -= by;
            self.top = (self.top as i32 + by as i32).clamp(0, last as i32) as usize;
            let button = self.button().holds(input.pointer);
            if let Some(id) = self.taken_off().filter(|_| button && input.click) {
                return Wish::Do(Deed::Across(id));
            }
            let mut seen = (0..SEEN).filter(|down| down + self.top < self.rows.len());
            let under = seen.find(|down| self.line(*down).holds(input.pointer));
            let under = under.map(|down| down + self.top);
            if let Some(row) = under.filter(|_| input.context) {
                return match self.rows[row].from {
                    From::There(id) | From::Yours(id, _) => Wish::Ask(id),
                    From::Trader(..) => Wish::Nothing,
                };
            }
            if let Some(row) = under.filter(|_| input.click) {
                if self.row == Some(row) {
                    return self.wish();
                }
                self.row = Some(row);
            }
        }
        self.keys(input)
    }

    fn keys(&mut self, input: &Input) -> Wish {
        let along = i32::from(input.right) - i32::from(input.left);
        if along != 0 && !self.places.is_empty() {
            let many = self.places.len() as i32;
            let now = self.places.iter().position(|spot| Some(spot.at) == self.at);
            let usual = self.places.iter().position(|spot| spot.name == USUAL);
            let next = match now {
                Some(now) => (now as i32 + along).rem_euclid(many) as usize,
                None => usual.unwrap_or(0),
            };
            self.choose(Some(self.places[next].at));
        }
        let down = i32::from(input.down) - i32::from(input.up);
        let last = self.rows.len() as i32 - 1;
        if self.has_list() && last >= 0 && (down != 0 || (input.choose && self.row.is_none())) {
            // What is there already is the first, and nobody comes for that.
            let is_there = matches!(self.rows[0].from, From::There(_));
            let first = i32::from(is_there && last > 0);
            let row = self
                .row
                .map_or(first, |row| (row as i32 + down).clamp(0, last))
                as usize;
            self.row = Some(row);
            self.top = self.top.clamp((row + 1).saturating_sub(SEEN), row);
            return Wish::Nothing;
        }
        if input.choose {
            return self.wish();
        }
        if input.details {
            return Wish::Details(match self.chosen().map(|row| &row.from) {
                Some(From::There(id) | From::Yours(id, _)) => Subject::Thing(*id),
                Some(From::Trader(_, _, kind)) => Subject::New(kind),
                None => Subject::Thing(self.gun),
            });
        }
        Wish::Nothing
    }

    /// What the chosen row is for.
    fn wish(&self) -> Wish {
        match (self.chosen(), self.at) {
            (Some(row), Some(at)) if row.why.is_none() => row.wish(self.gun, at),
            _ => Wish::Nothing,
        }
    }
}

#[cfg(test)]
mod tests;
