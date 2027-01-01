//! The window on which a gun is looked at and its parts are changed. The gun is turned with the
//! mouse and its places are marked on it. Parts are dragged there and away, or chosen from what
//! goes to a place. It lies beside the tiles and is moved by its title.

mod closely;
mod compare;
mod draw;
pub mod list;
pub mod marks;
pub mod rails;

use std::cell::Cell;
use std::collections::BTreeSet;

use backup_sim::stash::{Id, Stash};

pub use compare::{Change, between, changes, tone, with};
pub use draw::Drawn;
use list::{From, Row};
use marks::Marks;
use rails::Rails;

use super::drag::Subject;
use super::goggles;
use super::inspect::voxel;
use super::layout::{self, Area};
use super::pictures::Shown;
use crate::content::models::Whose;
use crate::content::placeholders;
use crate::logging::events;
use crate::loot::Deed;
use crate::menus::input::Input;
use crate::menus::turning::Turning;
use crate::storage::stash::Locker;

/// From the right, straight, so that the places are where one looks for them.
const FIRST: (f32, f32) = (-90.0, -6.0);
/// What is worn is seen at an angle: straight from the front, a vest looks flat, and what goes into
/// its front and its back is at the same point.
const WORN: (f32, f32) = (-124.0, -14.0);
/// Of the title, with the cross at its end.
const TITLE: f32 = 12.0;
const HIGH: f32 = 181.0;
/// How high the gun is seen.
const GUN: f32 = 62.0;
/// How wide the columns are, from left to right: what changes, the gun with the list, and its details.
/// The one in the middle has what is left, up to so much.
const CHANGES: f32 = 70.0;
const DETAILS: f32 = 86.0;
const MIDDLE: (f32, f32) = (90.0, 140.0);
/// Where there is only room for two, those share this one, up to as wide as that.
const SHARED: (f32, f32) = (74.0, 90.0);
/// Between the tiles on the left and the window, and between that and the right edge.
const BESIDE_TILES: f32 = 3.0;
const EDGE: f32 = 2.0;
/// How close a gun is seen for each pixel of the middle column, so that it fits in there.
const CLOSENESS: f32 = 0.0038;
/// A row of the list.
const ROW: f32 = 9.0;
/// So many rows of the list are seen at once.
const SEEN: usize = 7;
/// How wide the bar beside them is.
const BAR: f32 = 4.0;
/// From the edge of a column to its words.
const INSET: f32 = 4.0;
/// How large the button is that takes a part off.
const BUTTON: (f32, f32) = (50.0, 9.0);
/// How far up and down it may go.
const ENDS: (f32, f32) = (46.0, 238.0);
/// Where its top right corner is first: as far to the right as it can be.
const OPENS: (f32, f32) = (f32::MAX, 47.0);
/// So long something is still told of in the left column after the pointer has left it, in seconds.
const LINGERS: f32 = 0.35;
/// How far from a mark on the gun a click still means it.
const NEAR: f32 = 6.0;
/// A part of which fewer pixels are seen than this has a mark. It is looked at every few pixels.
const ENOUGH: usize = 64;
const STEP: usize = 2;
/// So far beside a part it is still meant, in steps outwards.
const BESIDE: [f32; 4] = [2.0, 4.0, 6.0, 8.0];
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
    /// On the gunbench: have this kind at a place, or nothing.
    Want(u8, Option<String>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Parts {
    pub gun: Id,
    /// What it is like where it is.
    shape: Shape,
    /// The number of the chosen place.
    at: Option<u8>,
    row: Option<usize>,
    /// The first row that is seen.
    top: usize,
    /// What the wheel was turned beyond the last whole row: fine ones turn by less at a time.
    turned: f32,
    /// Whether the bar beside the list is held.
    pulls_bar: bool,
    /// Its top right corner: it grows to the left.
    corner: (f32, f32),
    /// Where the pointer has hold of its title, from that corner.
    title: Option<(f32, f32)>,
    /// Where the right button went down on the gun or a part of it, until it is let go.
    asks: Option<((f32, f32), Id)>,
    /// A part that the pointer went down on, and where.
    pressed: Option<((f32, f32), Id)>,
    /// Whether something is dragged, and so no list is in the way.
    is_dragged_to: bool,
    /// Whether what is dragged is not for this, and so none of it is in the way.
    pub is_aside: bool,
    /// What the left column tells of, and for how long still.
    beside: Option<(Subject, f32)>,
    width: f32,
    turning: Turning,
    /// From where it is seen first.
    first: (f32, f32),
    /// The places that are there now, from the back of the gun to its front.
    places: Vec<list::Spot>,
    /// What each voxel of the gun belongs to.
    whose: Option<Whose>,
    /// The places with a part that is hardly seen.
    hidden: BTreeSet<u8>,
    /// The place that was pointed at last, while the pointer is on the picture of the gun. What
    /// waits for something there is marked.
    near: Option<u8>,
    /// Whether what is only sold is in the list too.
    buys: bool,
    /// Where the pointer was when the list opened under it, until it moves: a second click there was
    /// not meant for what is there now.
    chose: Option<(f32, f32)>,
    rows: Vec<Row>,
    /// What those were made from.
    known: Option<(Option<u8>, bool, Stash)>,
    /// On the gunbench: whether the gun has nearly all of the window, to move parts along its rails.
    is_closely: bool,
    /// Where what is for a rail is marked.
    marks_on: Marks,
    /// What is wrong with its sight, which is said under the gun.
    warns: Option<String>,
}

/// How the window is laid out.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Shape {
    /// Whether it is on the gunbench: it stays where it is, and whatever is clicked is tried at once.
    is_bench: bool,
    /// What is on its left ends here.
    beside: f32,
    /// How high the gun is seen, and so many rows of the list below it.
    gun: f32,
    seen: usize,
    /// How wide the gun is seen at most.
    widest: f32,
}

impl Shape {
    fn beside_the_tiles() -> Self {
        let tiles = layout::window();
        Self {
            is_bench: false,
            beside: tiles.x + tiles.wide,
            gun: GUN,
            seen: SEEN,
            widest: MIDDLE.1,
        }
    }

    /// `beside` is where all else on the gunbench ends.
    fn on_the_bench(beside: f32) -> Self {
        Self {
            is_bench: true,
            beside,
            gun: GUN + 2.0 * ROW,
            seen: SEEN - 2,
            widest: 200.0,
        }
    }
}

/// Points all over an area, so many pixels apart.
fn points(area: Area, apart: usize) -> impl Iterator<Item = (f32, f32)> {
    let across = (0..area.wide as usize).step_by(apart);
    let points = across.flat_map(move |x| {
        let down = (0..area.high as usize).step_by(apart);
        down.map(move |y| (x, y))
    });
    points.map(move |(x, y)| (area.x + x as f32, area.y + y as f32))
}

/// Of what a picture this wide has beside the tiles, how much the middle column has, and the one on its
/// right. The third is whether there is room for one on the left too.
fn columns(shape: Shape, width: f32) -> (f32, f32, bool) {
    let room = width - EDGE - (shape.beside + BESIDE_TILES);
    let middle = room - CHANGES - DETAILS;
    // So much every name needs.
    if middle >= 120.0 {
        return (middle.min(shape.widest), DETAILS, true);
    }
    let middle = (room - SHARED.0).clamp(MIDDLE.0, 124.0);
    (middle, (room - middle).clamp(SHARED.0, SHARED.1), false)
}

fn closeness(shape: Shape, width: f32) -> f32 {
    // On the bench it is as wide as it can be without being higher than its room.
    columns(shape, width).0.min(shape.gun * MIDDLE.1 / GUN) * CLOSENESS
}

impl Parts {
    pub fn new(gun: Id, width: f32) -> Self {
        Self::with(Shape::beside_the_tiles(), gun, width)
    }

    /// The same on the gunbench, right of what ends at `beside`.
    pub fn on_the_bench(gun: Id, beside: f32, width: f32) -> Self {
        Self {
            corner: OPENS,
            ..Self::with(Shape::on_the_bench(beside), gun, width)
        }
    }

    fn with(shape: Shape, gun: Id, width: f32) -> Self {
        Self {
            gun,
            shape,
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
            is_aside: false,
            beside: None,
            width,
            turning: Turning::from_afar(FIRST, closeness(shape, width)),
            first: FIRST,
            places: Vec::new(),
            whose: None,
            hidden: BTreeSet::new(),
            near: None,
            buys: false,
            chose: None,
            rows: Vec::new(),
            known: None,
            is_closely: false,
            marks_on: Marks::default(),
            warns: None,
        }
    }

    /// Work out what there is, if anything changed.
    pub fn look(&mut self, locker: &Locker, fixed: &BTreeSet<Id>, in_raid: bool) {
        let gun = self.gun;
        self.look_with(locker, |at| list::rows(locker, gun, at, fixed, in_raid));
    }

    /// The same with other rows for a place.
    pub fn look_with(&mut self, locker: &Locker, rows_of: impl Fn(u8) -> Vec<Row>) {
        let is_known = |(at, buys, stash): &(Option<u8>, bool, Stash)| {
            *at == self.at && *buys == self.buys && *stash == locker.stash
        };
        if self.known.as_ref().is_some_and(is_known) {
            return;
        }
        let kind = locker.stash.get(self.gun).map(|packed| &packed.item.kind);
        if self.known.is_none() && kind.is_some_and(|kind| !placeholders::is_gun(kind)) {
            self.first = WORN;
            self.turning = Turning::from_afar(WORN, closeness(self.shape, self.width));
        }
        // It stays the same as long as only something else is chosen.
        let is_same = self
            .known
            .as_ref()
            .is_some_and(|(.., stash)| *stash == locker.stash);
        if !is_same {
            self.warns = goggles::warns(locker, self.gun);
        }
        // The gunbench knows its rails already.
        if !is_same && !self.shape.is_bench {
            match Rails::of(locker, self.gun) {
                Ok(rails) => self.mark_on(locker, &rails),
                Err(error) => {
                    let error = format!("{error:#}");
                    tracing::warn!(event = events::DETAILS_MISSING, error);
                }
            }
        }
        let found = list::places(locker, self.gun).and_then(|places| {
            let shown = Shown::of(self.gun, locker).filter(|_| !is_same);
            Ok((places, shown.map(|shown| shown.whose()).transpose()?))
        });
        match found {
            Ok((places, whose)) => {
                self.places = places;
                for spot in &mut self.places {
                    let on_rail = self.marks_on.at.get(&spot.at);
                    spot.point = on_rail.copied().unwrap_or(spot.point);
                }
                if !is_same {
                    self.whose = whose.flatten();
                    self.find_hidden();
                }
            }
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
        let rows = self.at.filter(|_| !self.is_closely).map(rows_of);
        let rows = rows.unwrap_or_default();
        self.rows = if self.buys || self.shape.is_bench {
            rows
        } else {
            list::folded(rows)
        };
        self.row = self.row.filter(|row| *row < self.rows.len());
        self.known = Some((self.at, self.buys, locker.stash.clone()));
    }

    fn has_list(&self) -> bool {
        self.at.is_some() && !self.is_dragged_to && !self.is_closely
    }

    /// Whether there are three columns: with two, the right one has to do for both.
    pub fn is_wide(&self) -> bool {
        columns(self.shape, self.width).2
    }

    pub fn is_on_the_bench(&self) -> bool {
        self.shape.is_bench
    }

    /// What the left column tells of now.
    pub fn told(&self) -> Option<Subject> {
        self.beside.map(|(subject, _)| subject)
    }

    /// Its top right corner, so that it is always whole on the screen.
    fn corner(&self) -> (f32, f32) {
        let (middle, right, is_wide) = columns(self.shape, self.width);
        let all = middle + right + if is_wide { CHANGES } else { 0.0 };
        let most = self.width - EDGE;
        let (x, y) = self.corner;
        let x = x.min(most).max((all + EDGE).min(most));
        (x.round(), y.clamp(ENDS.0, ENDS.1 - HIGH).round())
    }

    /// The gun itself with its details, whatever is on their left.
    pub fn right(&self) -> Area {
        let (_, wide, _) = columns(self.shape, self.width);
        let (x, y) = self.corner();
        Area {
            x: x - wide,
            y,
            wide,
            high: HIGH,
        }
    }

    /// The gun, and the list below it if a place is chosen. While something is dragged, what is below
    /// the gun is free.
    pub fn middle(&self) -> Area {
        let (wide, ..) = columns(self.shape, self.width);
        let right = self.right();
        let high = match self.is_dragged_to {
            false => HIGH,
            true => TITLE + self.shape.gun + ROW + 2.0,
        };
        Area {
            x: right.x - wide,
            wide,
            high,
            ..right
        }
    }

    /// What changes, only while there is something to tell of.
    pub fn left(&self) -> Option<Area> {
        let is_there = self.is_wide() && self.beside.is_some() && !self.is_dragged_to;
        let right = self.right();
        let (middle, ..) = columns(self.shape, self.width);
        is_there.then_some(Area {
            x: right.x - middle - CHANGES,
            wide: CHANGES,
            ..right
        })
    }

    /// All that it covers.
    pub fn areas(&self) -> Vec<Area> {
        if self.is_aside {
            return Vec::new();
        }
        let left = self.left().into_iter();
        left.chain([self.middle(), self.right()]).collect()
    }

    pub fn holds(&self, point: (f32, f32)) -> bool {
        self.areas().iter().any(|area| area.holds(point))
    }

    fn cross(&self) -> Area {
        let area = self.right();
        Area {
            x: area.x + area.wide - TITLE,
            wide: TITLE,
            high: TITLE,
            ..area
        }
    }

    /// Where the gun is seen.
    pub fn room(&self) -> Area {
        let area = self.middle();
        let high = match self.is_closely {
            true => area.high - TITLE - closely::FOOT,
            false => self.shape.gun,
        };
        Area {
            y: area.y + TITLE,
            high,
            ..area
        }
    }

    /// The free room below the gun as long as no place is chosen.
    pub fn free(&self) -> Option<Area> {
        let (area, line) = (self.middle(), self.line(1));
        let is_free = self.at.is_none() && !self.is_dragged_to && !self.is_closely;
        is_free.then_some(Area {
            y: line.y,
            high: area.y + area.high - line.y,
            ..area
        })
    }

    /// Tell of this on the left, or of nothing once it has been gone for a moment.
    pub fn tell(&mut self, subject: Option<Subject>, point: (f32, f32), delta: f32) {
        // It is over what is worn, and out of the way if one goes there.
        let is_on_it = self.left().is_some_and(|left| left.holds(point));
        self.beside = match (subject, self.beside) {
            _ if self.is_dragged_to => None,
            (Some(subject), _) => Some((subject, LINGERS)),
            (None, Some((subject, left))) if left > delta && !is_on_it => {
                Some((subject, left - delta))
            }
            (None, _) => None,
        };
    }

    /// The row of the list that is so far down.
    fn line(&self, down: usize) -> Area {
        let room = self.room();
        let y = room.y + room.high + 2.0 + ROW * (down + 1) as f32;
        Area {
            y,
            high: ROW,
            ..room
        }
    }

    /// The groove beside the list and what moves in it, if there is more than is seen.
    fn bar(&self) -> Option<[Area; 2]> {
        let (rows, first) = (self.rows.len(), self.line(0));
        let last = rows.checked_sub(self.shape.seen).filter(|last| *last > 0)?;
        let groove = Area {
            x: first.x + first.wide - BAR,
            wide: BAR,
            high: ROW * self.shape.seen as f32,
            ..first
        };
        let high = (groove.high * self.shape.seen as f32 / rows as f32)
            .round()
            .max(5.0);
        let along = self.top.min(last) as f32 / last as f32;
        let knob = Area {
            y: groove.y + ((groove.high - high) * along).round(),
            high,
            ..groove
        };
        Some([groove, knob])
    }

    /// Where what is said behind the rows ends: before the bar.
    fn end(&self) -> f32 {
        let area = self.middle();
        let bar = self.bar().map(|[groove, _]| groove.x - 3.0);
        bar.unwrap_or(area.x + area.wide - INSET)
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
            let last = (self.rows.len() - self.shape.seen) as f32;
            let along = input.pointer.1 - groove.y - knob.high / 2.0;
            let along = along / (groove.high - knob.high);
            self.top = (along.clamp(0.0, 1.0) * last).round() as usize;
        }
        self.pulls_bar
    }

    /// Which parts are hardly seen on the gun, as it is seen first: those are
    /// marked, and all others are clicked themselves.
    fn find_hidden(&mut self) {
        self.hidden.clear();
        let there = self.places.iter().filter(|spot| spot.part.is_some());
        let there: Vec<u8> = there.map(|spot| spot.at).collect();
        let side = Turning::from_afar(self.first, closeness(self.shape, self.width));
        let room = self.room();
        let all = points(room, STEP);
        let all = all.filter_map(|point| Some((point, self.seen(room, &side, point).flatten()?)));
        let all: Vec<_> = all.collect();
        // A mark may hide what was left of another part.
        loop {
            // What waits for something has its mark only while that is pointed at.
            let waits = |at: u8| {
                let mut places = self.places.iter();
                places.any(|spot| spot.at == at && spot.waits.is_some())
            };
            let mut marks = self.marks_in(room, &side);
            marks.retain(|(at, _)| !waits(*at));
            let is_free = |(x, y): (f32, f32)| {
                let mut marks = marks.iter();
                !marks.any(|(_, (a, b))| (a - x).hypot(b - y) < NEAR)
            };
            let is_small = |at: &u8| {
                let seen = all.iter().filter(|(_, part)| part == at);
                let seen = seen.filter(|(point, _)| is_free(*point));
                seen.count() * STEP * STEP < ENOUGH
            };
            let small: BTreeSet<u8> = there.iter().copied().filter(is_small).collect();
            if small.is_subset(&self.hidden) {
                break;
            }
            self.hidden.extend(small);
        }
    }

    /// Where the places are that have no part that is seen itself, by their numbers.
    fn marks(&self) -> Vec<(u8, (f32, f32))> {
        self.marks_in(self.room(), &self.turning)
    }

    fn marks_in(&self, room: Area, turning: &Turning) -> Vec<(u8, (f32, f32))> {
        let side = turning.seen_from(self.first);
        let mut before: Vec<(f32, f32)> = Vec::new();
        let step = |by: i32| by as f32 * NEAR;
        let beside: Vec<_> = (0..20)
            .flat_map(|by| [(0.0, step(by)), (0.0, step(-by))])
            .collect();
        let all = (-6..=6).flat_map(|right| (-6..=6).map(move |down| (step(right), step(down))));
        let mut near: Vec<(f32, f32)> = all.collect();
        // Rather along the gun than in a column, which looks as if it belonged to nothing.
        let far = |by: &(f32, f32)| by.0.hypot(by.1 * 1.6);
        near.sort_by(|a, b| far(a).total_cmp(&far(b)).then(b.0.total_cmp(&a.0)));
        let is_marked = |spot: &&list::Spot| match spot.part {
            None => !self.marks_on.without.contains(&spot.at),
            Some(_) => self.hidden.contains(&spot.at),
        };
        let mut marked: Vec<_> = self.places.iter().filter(is_marked).collect();
        // Empty ones are where they belong, and others go out of their way.
        marked.sort_by_key(|spot| (spot.waits.is_some(), spot.part.is_some()));
        let marks = marked.into_iter().filter_map(|spot| {
            // Some are in the same place: then an empty one is as little beside it as there is room,
            // and a part has its mark below or above it. That is told from the side, so that
            // they stay at their parts when the gun is turned.
            let (x, y) = side.seen_at(spot.point, room, self.width);
            let is_free = |(x, y): (f32, f32)| {
                let is_inside = (room.y + 5.0..=room.y + room.high - 5.0).contains(&y)
                    && (room.x + 5.0..=room.x + room.wide - 5.0).contains(&x);
                let mut others = before.iter();
                is_inside && !others.any(|(a, b)| (a - x).abs() < NEAR && (b - y).abs() < NEAR)
            };
            let is_free_by = |by: &&(f32, f32)| is_free((x + by.0, y + by.1));
            let by = match spot.part {
                None => near.iter().find(is_free_by).copied(),
                Some(_) => beside.iter().find(is_free_by).copied(),
            };
            let (right, down) = by.unwrap_or_default();
            before.push((x + right, y + down));
            let point = spot.point + side.moved((right, 0.0), room, self.width);
            let (x, y) = turning.seen_at(point, room, self.width);
            // Seen closely, what is beside the picture would be a heap at its edge.
            if self.shape.is_bench && !room.holds((x, y + down)) {
                return None;
            }
            let x = x.clamp(room.x + 5.0, room.x + room.wide - 5.0);
            let y = (y + down).clamp(room.y + 5.0, room.y + room.high - 5.0);
            Some((spot.at, (x, y)))
        });
        marks.collect()
    }

    /// Whether a place is marked now, with the pointer there and nothing held. An empty one always
    /// is, a hidden part while the pointer is on the gun, and what waits for a part as long as the
    /// place of that one is chosen or was the last to be pointed at.
    fn is_shown(&self, at: u8, pointer: (f32, f32)) -> bool {
        let Some(spot) = self.places.iter().find(|spot| spot.at == at) else {
            return false;
        };
        let is_on_gun = self.room().holds(pointer);
        let near = self.near.filter(|_| is_on_gun);
        let is_meant = self.at == Some(at) || near == Some(at);
        let brings = |from: Option<u8>| {
            let from = self.places.iter().find(|spot| Some(spot.at) == from);
            from.is_some_and(|spot| spot.brings_to.contains(&at))
        };
        match spot.part {
            Some(_) => is_on_gun || is_meant,
            None => spot.waits.is_none() || is_meant || brings(self.at) || brings(near),
        }
    }

    fn mark_near(&self, (x, y): (f32, f32), is_meant: impl Fn(u8) -> bool) -> Option<u8> {
        let off = |(_, (a, b)): &(u8, (f32, f32))| (a - x).hypot(b - y);
        let marks = self.marks().into_iter();
        let marks = marks.filter(|mark| off(mark) < NEAR && is_meant(mark.0));
        marks
            .min_by(|a, b| off(a).total_cmp(&off(b)))
            .map(|(at, _)| at)
    }

    /// The place whose mark or part is pointed at. A mark is meant first, as it may be on a part of
    /// another place.
    pub fn pointed(&self, point: (f32, f32)) -> Option<u8> {
        let mark = self.mark_near(point, |at| self.is_shown(at, point));
        mark.or_else(|| self.part_at(point))
    }

    /// The same for something that is held there. `takes` are the places that it goes to.
    pub fn dropped_on(&self, point: (f32, f32), takes: impl Fn(u8) -> bool) -> Option<u8> {
        let part = || self.part_at(point);
        self.mark_near(point, &takes).or_else(part)
    }

    /// The place of the part that is seen at a point, or of the nearest one if nothing is: a stock
    /// may be a frame with a hole in it, and a barrel is thin.
    fn part_at(&self, point: (f32, f32)) -> Option<u8> {
        let seen = |(x, y): (f32, f32)| {
            let point = (point.0 + x, point.1 + y);
            self.seen(self.room(), &self.turning, point)
        };
        let mut around = BESIDE.iter().flat_map(|far| {
            let turns = (0..8).map(|turn| turn as f32 * std::f32::consts::FRAC_PI_4);
            turns.map(move |turn| (far * turn.cos(), far * turn.sin()))
        });
        match seen((0.0, 0.0)) {
            Some(place) => place,
            None if self.room().holds(point) => around.find_map(|by| seen(by).flatten()),
            None => None,
        }
    }

    /// The place of the part that is exactly at a point, or `Some(None)` for what always belongs to
    /// the gun.
    fn seen(&self, room: Area, turning: &Turning, point: (f32, f32)) -> Option<Option<u8>> {
        let whose = self.whose.as_ref()?;
        if !room.holds(point) {
            return None;
        }
        let (from, along) = turning.line_at(point, room, self.width);
        let large = voxel(whose.size);
        let from = [from.x, from.y, from.z].map(|n| n / large);
        let place = whose.first_on(from, [along.x, along.y, along.z])?;
        let mut spots = self.places.iter();
        let spot = spots.find(|spot| Some(spot.place.as_str()) == place && spot.part.is_some());
        Some(spot.map(|spot| spot.at))
    }

    /// The place that things are looked for: the one pointed at, or else the chosen one.
    pub fn looks_for(&self, point: (f32, f32)) -> Option<u8> {
        self.pointed(point).or(self.at)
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
        let line = self.line(self.shape.seen);
        let (wide, high) = BUTTON;
        Area {
            x: line.x + INSET - 2.0,
            y: line.y + 2.0,
            wide,
            high,
        }
    }

    pub fn chosen_place(&self) -> Option<u8> {
        self.at
    }

    /// What there are details of in a row.
    fn about(&self, row: usize) -> Option<Subject> {
        match self.rows.get(row)?.from {
            From::There(id) | From::Yours(id, _) => Some(Subject::Thing(id)),
            From::Trader(_, _, kind) => Some(Subject::New(kind)),
            From::Folded(_) => None,
        }
    }

    /// The same for the row that is pointed at. A part on the gun is only told of once it is
    /// chosen, or the window would change its size wherever the pointer goes.
    pub fn row_at(&self, point: (f32, f32)) -> Option<Subject> {
        if !self.has_list() {
            return None;
        }
        let mut seen = (0..self.shape.seen).filter(|down| self.line(*down).holds(point));
        self.about(seen.next()? + self.top)
    }

    /// The same for what is chosen: a row, or what is at a place.
    pub fn chosen_subject(&self) -> Option<Subject> {
        if let Some(row) = self.row {
            return self.about(row);
        }
        let spot = self.places.iter().find(|spot| Some(spot.at) == self.at)?;
        spot.part.map(Subject::Thing)
    }

    fn name_of(&self, at: u8) -> &str {
        let spot = self.places.iter().find(|spot| spot.at == at);
        spot.map_or("", |spot| &spot.name)
    }

    fn chosen(&self) -> Option<&Row> {
        self.rows.get(self.row?)
    }

    pub fn choose(&mut self, at: Option<u8>) {
        (self.at, self.row, self.top) = (at, None, 0);
        self.buys = false;
    }

    /// Once something was done, so that nobody undoes it by mistake.
    pub fn done(&mut self) {
        (self.row, self.top) = (None, 0);
    }

    /// Something was tried on the gunbench. The list stays where it is.
    pub fn tried(&mut self) {
        self.row = None;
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

    /// The picture may be another size now.
    fn is_as_wide_as(&mut self, width: f32) {
        if columns(self.shape, self.width) != columns(self.shape, width) {
            self.turning.go_to(closeness(self.shape, width), 0.0);
        }
        self.width = width;
    }

    /// Something is dragged, or a list is open that has the mouse and the keys.
    pub fn wait(&mut self, input: &Input, is_dragging: bool, delta: f32) {
        self.is_dragged_to = is_dragging;
        self.is_as_wide_as(input.width);
        (self.pressed, self.title, self.asks) = (None, None, None);
        let nothing = Input {
            pointer: input.pointer,
            width: input.width,
            ..Input::default()
        };
        self.turning.update(&nothing, self.room(), 0.0, delta);
    }

    /// The first click on a row chooses it and the second does it, as everywhere.
    pub fn update(&mut self, input: &Input, delta: f32) -> Wish {
        (self.is_dragged_to, self.is_aside) = (false, false);
        self.is_as_wide_as(input.width);
        let (x, y) = input.pointer;
        if let Some((by_x, by_y)) = self.title.filter(|_| input.holding) {
            self.corner = (x - by_x, y - by_y);
            // It does not go further than it is seen to go.
            self.corner = self.corner();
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
        if let Some(((from_x, from_y), id)) = self.asks {
            if (from_x - x).hypot(from_y - y) > PULL {
                self.asks = None;
            } else if !input.shoving {
                self.asks = None;
                return Wish::Ask(id);
            }
        }
        self.chose = self
            .chose
            .filter(|from| (from.0 - x).hypot(from.1 - y) <= PULL);
        let is_inside = self.holds(input.pointer);
        let mark = self.pointed(input.pointer).filter(|_| is_inside);
        if mark.is_some() || !self.room().holds(input.pointer) {
            self.near = mark;
        }
        let part_at = |at| self.places.iter().find(|spot| spot.at == at)?.part;
        if is_inside && (input.click || input.context) {
            let (right, top) = self.corner();
            if self.shape.is_bench && y < top + TITLE {
                return Wish::Nothing;
            }
            if self.cross().holds(input.pointer) {
                return if input.click {
                    Wish::Close
                } else {
                    Wish::Nothing
                };
            }
            if y < top + TITLE {
                self.title = input.click.then_some((x - right, y - top));
                return Wish::Nothing;
            }
            if let Some(at) = mark.filter(|_| input.click) {
                let part = part_at(at);
                if let Some(id) = part.filter(|_| input.quick) {
                    return Wish::Do(Deed::Across(id));
                }
                self.pressed = part.map(|id| (input.pointer, id));
                self.chose = Some(input.pointer);
                self.choose(Some(at));
                return Wish::Nothing;
            }
        }
        let room = self.room();
        let is_on_gun = room.holds(input.pointer);
        if is_inside && is_on_gun && input.context {
            let part = mark.and_then(part_at);
            self.asks = Some((input.pointer, part.unwrap_or(self.gun)));
        }
        let wheel = if is_on_gun { input.wheel } else { 0.0 };
        self.zoom(input, wheel);
        self.turning.update(input, room, 0.0, delta);
        if self.has_list() && is_inside && !is_on_gun {
            let last = self.rows.len().saturating_sub(self.shape.seen);
            if self.pull_bar(input) {
                return Wish::Nothing;
            }
            self.turned -= input.wheel;
            let by = self.turned.trunc();
            self.turned -= by;
            self.top = (self.top as i32 + by as i32).clamp(0, last as i32) as usize;
            let button = self.button().holds(input.pointer) && self.chose.is_none();
            if let Some(id) = self.taken_off().filter(|_| button && input.click) {
                return Wish::Do(Deed::Across(id));
            }
            let mut seen = (0..self.shape.seen).filter(|down| down + self.top < self.rows.len());
            let under = seen.find(|down| self.line(*down).holds(input.pointer));
            let under = under.map(|down| down + self.top);
            if let Some(row) = under.filter(|_| input.context) {
                return match self.rows[row].from {
                    From::There(id) | From::Yours(id, _) => Wish::Ask(id),
                    From::Trader(..) | From::Folded(_) => Wish::Nothing,
                };
            }
            if let Some(row) = under.filter(|_| input.click) {
                if self.unfold(row) {
                    return Wish::Nothing;
                }
                // Trying costs nothing there.
                if self.row == Some(row) || self.shape.is_bench {
                    self.row = Some(row);
                    return self.wish();
                }
                self.row = Some(row);
            }
        }
        self.keys(input)
    }

    /// Show what is sold, if this is the line for that.
    fn unfold(&mut self, row: usize) -> bool {
        let folded = self.rows.get(row).map(|row| &row.from);
        let is_it = matches!(folded, Some(From::Folded(_)));
        if is_it {
            (self.buys, self.row) = (true, None);
            // What the player has is still above it.
            self.top = row.saturating_sub(1);
            self.chose = None;
        }
        is_it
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
            self.top = self
                .top
                .clamp((row + 1).saturating_sub(self.shape.seen), row);
            return Wish::Nothing;
        }
        if input.choose {
            if self.row.is_some_and(|row| self.unfold(row)) {
                return Wish::Nothing;
            }
            return self.wish();
        }
        Wish::Nothing
    }

    /// What the chosen row is for.
    fn wish(&self) -> Wish {
        match (self.chosen(), self.at) {
            (Some(row), Some(at)) if self.shape.is_bench => match row.from {
                From::There(_) => Wish::Nothing,
                _ => Wish::Want(at, Some(row.kind.clone())),
            },
            (Some(row), Some(at)) if row.why.is_none() => row.wish(self.gun, at),
            _ => Wish::Nothing,
        }
    }
}

#[cfg(test)]
mod tests;
