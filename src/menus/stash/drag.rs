mod unload;

use std::collections::BTreeSet;

use backup_sim::stash::{Catalogue, Grid, Id, Packed, Place, Refusal, Stash};

use super::bag::{self, Bag, Does};
use super::context::{Choice, Context};
use super::inspect::Inspect;
use super::layout::{self, Area, Seen, TILE};
use super::panel;
use super::parts::{Parts, Wish};
use super::pictures::Shown;
use super::swap::Swap;
use super::work::{self, Work};
use crate::content::placeholders;
use crate::logging::events;
use crate::loot::Deed;
use crate::menus::input::Input;
use crate::menus::needs::Needs;
use crate::storage::stash::Locker;

/// Seconds for which it says why something was refused.
const SAID_FOR: f32 = 2.5;

/// How many rows of the stash a notch of the wheel and an arrow go on, and with Page Up and Page
/// Down one row of those that were seen stays.
const NOTCH: f32 = 2.0;
const ARROW: i32 = 4;
const PAGE: i32 = layout::ROWS as i32 - 1;
/// With something held over an edge of the stash it goes on by itself: how far from the edge that
/// is, in pixels, on both sides of it, and the seconds until it begins and for each row after that.
const EDGE: (f32, f32) = (12.0, 3.0);
const EDGE_BEGINS: f32 = 0.3;
const EDGE_GOES_ON: f32 = 0.09;

/// What details can be shown of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Subject {
    Thing(Id),
    /// A place on a thing, by its number: what goes there.
    Place(Id, u8),
    /// Something of this kind as it is sold.
    New(&'static str),
}

/// Something held with the mouse.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Held {
    pub id: Id,
    pub turned: bool,
    /// The tile of the thing that the pointer holds, from its top left.
    pub by: (u8, u8),
    /// Where it would go, and whether it may.
    pub over: Option<(Target, Result<(), Refusal>)>,
}

/// Where something can be let go of.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Target {
    Place(Place),
    /// Onto another thing, to be fitted to it.
    Thing(Id),
    /// Wherever there is room on the other side.
    Across,
}

impl Target {
    /// The gun or whatever else a part is put on.
    pub fn on(self) -> Option<Id> {
        match self {
            Self::Thing(to) | Self::Place(Place::Fitted { to, .. }) => Some(to),
            Self::Place(_) | Self::Across => None,
        }
    }
}

/// Moves things around in a stash with the mouse, and onto each other.
#[derive(Debug, Default)]
pub struct Drag {
    pub held: Option<Held>,
    /// What was clicked last.
    pub selected: Option<Id>,
    /// The first row of the stash that is seen.
    pub top: u8,
    /// Whether the bar beside the stash is held.
    pulls_bar: bool,
    /// Seconds until the next row comes, while something is held over an edge of the stash.
    edge: Option<f32>,
    /// What stays where it is.
    pub fixed: BTreeSet<Id>,
    /// What has not been found yet.
    pub unknown: BTreeSet<Id>,
    /// What can be done with something, while that is asked.
    pub context: Option<Context>,
    /// What the panel with the details is about: what was pointed at or chosen last.
    about: Option<Subject>,
    /// Whether that panel is there. It stays until it is asked for once more.
    has_panel: bool,
    /// Whether the key for that did something in the last frame.
    used_key: bool,
    /// What the player looks at closely, and nothing else goes on meanwhile.
    pub inspected: Option<Inspect>,
    /// The window of a gun, beside the tiles.
    pub parts: Option<Parts>,
    /// The window of a bag that lies there. Only one of the two is open.
    pub bag: Option<Bag>,
    /// During a raid some things can be used.
    pub in_raid: bool,
    /// On the range nothing is sold, and nothing is thrown away.
    pub to_try: bool,
    /// What the player wants to use now.
    uses: Option<Id>,
    /// The magazine or gun that is being loaded or unloaded in a raid.
    pub work: Option<Work>,
    /// The magazine of a gun that is being changed by hand in a raid.
    pub swap: Option<Swap>,
    /// What was done in a raid since the last time that this was taken from here.
    pub deeds: Vec<Deed>,
    /// Why the last thing could not go there, and the seconds for which that is still said.
    refused: Option<(Target, Refusal, f32)>,
    /// What was let go of last.
    let_go: Option<Id>,
    /// How wide the picture is.
    width: f32,
}

impl Drag {
    /// For a copy of one's things on the range, with the row that was seen first.
    pub fn to_try(top: u8) -> Self {
        Self {
            to_try: true,
            top,
            ..Self::default()
        }
    }

    /// What lies under a point.
    pub fn under(&self, point: (f32, f32), stash: &Stash, catalogue: &Catalogue) -> Option<Id> {
        let panel = self.panel();
        let is_behind = panel.is_some_and(|area| area.holds(point))
            || self.parts.as_ref().is_some_and(|parts| parts.holds(point));
        if is_behind {
            // They lie over whatever is there.
            return None;
        }
        let seen = self.seen();
        let is_in_bag = self.is_in_bag(point);
        let covers = |place, id| {
            let is_in = matches!(
                place,
                Place::Tiles {
                    grid: Grid::Inside(_),
                    ..
                }
            );
            let area = layout::area(id, place, seen, stash, catalogue);
            area.filter(|_| is_in == is_in_bag)
        };
        let mut things = stash.things();
        let found = things
            .find(|(id, packed)| covers(packed.place, *id).is_some_and(|area| area.holds(point)));
        found.map(|(id, _)| id)
    }

    /// The thing that everything said now is about: the one whose list is open, whatever lies under
    /// that list, or else what is pointed at.
    pub fn meant(&self, point: (f32, f32), stash: &Stash, catalogue: &Catalogue) -> Option<Id> {
        match &self.context {
            Some(context) => Some(context.id),
            None => self.under(point, stash, catalogue),
        }
    }

    /// Whether the window of a bag is there.
    fn is_in_bag(&self, point: (f32, f32)) -> bool {
        self.bag.as_ref().is_some_and(|bag| bag.holds(point))
    }

    /// What there are details of under a point.
    fn subject(&self, point: (f32, f32), stash: &Stash, all: &Catalogue) -> Option<Subject> {
        let id = self.under(point, stash, all);
        let id = id.filter(|id| !self.unknown.contains(id));
        id.map(Subject::Thing)
    }

    /// The place on something that things are looked for: one of the gun in the window, the one
    /// that was asked about, or else an empty one that is pointed at.
    pub fn looks_for(&self, point: (f32, f32), stash: &Stash, all: &Catalogue) -> Option<(Id, u8)> {
        if self.held.is_some() || self.context.is_some() {
            return None;
        }
        if let Some(parts) = &self.parts {
            return Some((parts.gun, parts.looks_for(point)?));
        }
        if self.under(point, stash, all).is_some() {
            return None;
        }
        match self.about.filter(|_| self.has_panel)? {
            Subject::Place(on, at) => Some((on, at)),
            Subject::Thing(_) | Subject::New(_) => None,
        }
    }

    /// What is seen of all that there is.
    pub fn seen(&self) -> Seen {
        Seen {
            selected: self.selected,
            top: self.top,
            open: self.bag.as_ref().map(Bag::open),
        }
    }

    /// Go up and down in a stash that is higher than the screen. Returns whether the pointer has
    /// the bar beside it, and so nothing else.
    fn scroll(&mut self, input: &Input, rows: u8, delta: f32) -> bool {
        let last = layout::last_top(rows);
        self.pulls_bar &= input.holding;
        let bar = layout::bar(rows, self.top);
        if let Some([groove, _]) =
            bar.filter(|_| input.click && self.context.is_none() && !self.is_in_bag(input.pointer))
        {
            let wide = layout::Area {
                x: groove.x - 2.0,
                wide: groove.wide + 5.0,
                ..groove
            };
            self.pulls_bar = wide.holds(input.pointer);
        }
        if self.pulls_bar {
            self.top = layout::top_at(input.pointer.1, rows);
            return true;
        }
        let mut by = -(input.wheel * NOTCH).round() as i32;
        by += ARROW * (i32::from(input.down) - i32::from(input.up));
        by += PAGE * (i32::from(input.page_down) - i32::from(input.page_up));
        by += self.over_edge(input.pointer, delta);
        // What is open at a thing belongs to where that is.
        if self.context.is_none() {
            let top = i32::from(self.top) + by;
            self.top = top.clamp(0, i32::from(last)) as u8;
        }
        false
    }

    /// The rows to go on now, as something is held over an edge of the stash.
    fn over_edge(&mut self, (x, y): (f32, f32), delta: f32) -> i32 {
        let window = layout::window();
        let (outside, inside) = EDGE;
        let bottom = window.y + window.high;
        let is_beside = !(window.x..window.x + window.wide).contains(&x) || self.is_in_bag((x, y));
        let by = match y - window.y {
            _ if self.held.is_none() || is_beside => 0,
            over if (-outside..inside).contains(&over) => -1,
            _ if (bottom - inside..bottom + outside).contains(&y) => 1,
            _ => 0,
        };
        if by == 0 {
            self.edge = None;
            return 0;
        }
        let left = self.edge.unwrap_or(EDGE_BEGINS) - delta;
        let goes_on = left <= 0.0;
        self.edge = Some(if goes_on { EDGE_GOES_ON } else { left });
        if goes_on { by } else { 0 }
    }

    /// Go to where something is that was moved into the stash.
    fn go_to(&mut self, id: Id, stash: &Stash, catalogue: &Catalogue) {
        let Some(packed) = stash.get(id) else { return };
        let (
            Place::Tiles {
                grid, y, turned, ..
            },
            Some(size),
        ) = (packed.place, stash.size(id, catalogue))
        else {
            return;
        };
        if grid == Grid::Stash {
            let end = y.saturating_add(size.turned(turned).high);
            self.top = self.top.max(end.saturating_sub(layout::ROWS)).min(y);
        }
    }

    /// What is wrong with where the thing is held, or was let go of a moment ago.
    pub fn refused(&self) -> Option<(Target, Refusal)> {
        match self.held {
            Some(held) => held.over.and_then(|(to, may)| Some((to, may.err()?))),
            None => self.refused.map(|(to, why, _)| (to, why)),
        }
    }

    /// As if this had been let go of there.
    #[cfg(test)]
    pub fn refuse(&mut self, what: Id, target: Target, why: Refusal) {
        (self.refused, self.let_go) = (Some((target, why, 1.0)), Some(what));
    }

    /// What that is.
    pub fn refused_what(&self) -> Option<Id> {
        self.held.map(|held| held.id).or(self.let_go)
    }

    /// What comes off with what is held, pointed at or asked about, if that goes where it would go.
    pub fn takes_off(&self, point: (f32, f32), stash: &Stash, all: &Catalogue) -> Vec<Id> {
        if let Some(held) = self.held {
            let place = match held.over {
                Some((_, Err(_))) => return Vec::new(),
                Some((Target::Thing(gun), _)) => stash.mount(held.id, gun, all).ok(),
                Some((Target::Place(place), _)) => Some(place),
                Some((Target::Across, _)) | None => None,
            };
            return match place {
                Some(place) => stash.comes_off(held.id, place, all).unwrap_or_default(),
                None => stash.comes_off_with(held.id, all),
            };
        }
        let id = self.meant(point, stash, all);
        let id = id.filter(|id| !self.unknown.contains(id));
        id.map_or_else(Vec::new, |id| stash.comes_off_with(id, all))
    }

    /// What the panel with the details is about, if it is there.
    pub fn details(&self) -> Option<Subject> {
        self.about
            .filter(|_| self.has_panel && self.parts.is_none())
    }

    /// Where that panel is. While something is held, it is not over the places for that.
    pub fn panel(&self) -> Option<Area> {
        if !self.has_panel || self.inspected.is_some() || self.parts.is_some() {
            return None;
        }
        let area = panel::area(self.width);
        (self.held.is_none() || panel::is_beside_all(area)).then_some(area)
    }

    /// The gun that something is held against, and the place on it if that is known.
    pub fn against(&self) -> Option<(Id, Option<u8>)> {
        match self.held.and_then(|held| held.over) {
            Some((Target::Thing(gun), _)) => Some((gun, None)),
            Some((Target::Place(Place::Fitted { to, at }), _)) => Some((to, Some(at))),
            _ => None,
        }
    }

    /// Whether the key for the details did something in the last frame.
    pub fn has_used_key(&self) -> bool {
        self.used_key
    }

    /// Open the window of the gun that the pointer is on, or else close the one that is open, or else
    /// show or hide the panel.
    fn show_or_hide(&mut self, point: (f32, f32), stash: &Stash, all: &Catalogue) {
        self.used_key = true;
        let subject = self.subject(point, stash, all);
        let open = self.parts.as_ref().map(|parts| parts.gun);
        match subject {
            Some(Subject::Thing(gun)) if is_gun(gun, stash) && open != Some(gun) => {
                return self.open(gun, self.width);
            }
            _ if open.is_some() => return self.parts = None,
            _ => {}
        }
        // In a raid the same key ends the search.
        self.used_key = self.has_panel || subject.is_some() || !self.in_raid;
        self.has_panel = self.used_key && !self.has_panel;
        self.about = subject.or(self.about);
    }

    /// Let the panel, or the window of a gun, tell of what is held, chosen or pointed at now. The panel
    /// stays as it is where nothing is.
    fn follow_pointer(&mut self, point: (f32, f32), stash: &Stash, all: &Catalogue, delta: f32) {
        let is_free = self.context.is_none() && self.inspected.is_none();
        // A gun has a window for that.
        let is_other =
            |subject: &Subject| !matches!(subject, Subject::Thing(id) if is_gun(*id, stash));
        let pointed = self.subject(point, stash, all);
        let pointed = pointed.filter(|subject| is_free && is_other(subject));
        let refused = self.refused().and_then(|(on, _)| on.on());
        let refused = refused.filter(|on| self.parts.as_ref().is_some_and(|it| it.gun == *on));
        let refused = refused
            .and_then(|_| self.refused_what())
            .map(Subject::Thing);
        if let Some(parts) = &mut self.parts {
            let row = parts.row_at(point).filter(|_| is_free);
            let now = refused
                .or(row)
                .or(pointed)
                .or_else(|| parts.chosen_subject());
            return parts.tell(now, point, delta);
        }
        let held = self.held.map(|held| Subject::Thing(held.id));
        self.about = held.filter(is_other).or(pointed).or(self.about);
    }

    /// Whether what is held has nothing to do with the window, or was pulled off the gun there: then
    /// the window is not over the places where it goes.
    fn is_window_aside(&self, point: (f32, f32), stash: &Stash, all: &Catalogue) -> bool {
        let (Some(held), Some(parts)) = (self.held, &self.parts) else {
            return false;
        };
        let Some(packed) = stash.get(held.id) else {
            return false;
        };
        if matches!(packed.place, Place::Fitted { to, .. } if to == parts.gun) {
            return parts.is_aside || !parts.room().holds(point);
        }
        let answer = stash.takes(parts.gun, &packed.item, Some(held.id), all);
        !crate::menus::fits::has_place(answer) && !work::is_loose(held.id, stash, all)
    }

    /// Whether a list or a panel is open that has to be closed first.
    pub fn asks(&self) -> bool {
        self.context.is_some()
            || self.inspected.is_some()
            || self.parts.is_some()
            || self.bag.is_some()
    }

    /// Whether the next click throws something away.
    pub fn is_sure(&self) -> bool {
        self.context.as_ref().is_some_and(Context::is_sure)
    }

    /// Whether something is open that nothing else is seen beside.
    pub fn covers_all(&self) -> bool {
        self.inspected.is_some()
    }

    /// Go one step back: what is held stays where it was, and what was opened last is closed
    /// first. Returns whether there was anything.
    pub fn close(&mut self) -> bool {
        if self.held.take().is_some() {
            return true;
        }
        let was_open = self.context.is_some() || self.inspected.is_some();
        (self.context, self.inspected) = (None, None);
        if was_open {
            return true;
        }
        let Some(parts) = &mut self.parts else {
            return self.bag.take().is_some() || std::mem::take(&mut self.has_panel);
        };
        if !parts.back() {
            self.parts = None;
        }
        true
    }

    /// The same for what belongs to somebody, with the window of a gun. That has the mouse where
    /// it is, and the arrows wherever the mouse is.
    pub fn go_on(&mut self, input: &Input, locker: &mut Locker, delta: f32) -> bool {
        let mut left = *input;
        let mut moved = false;
        (self.width, self.used_key) = (input.width, false);
        let is_on_panel = self.panel().is_some_and(|area| area.holds(input.pointer));
        if is_on_panel && self.context.is_none() && (input.click || input.context) {
            if let Some(Subject::Thing(id)) = self.about.filter(|_| input.click) {
                self.inspected = Shown::of(id, locker).map(|_| Inspect::new(id));
            }
            return false;
        }
        if is_on_panel {
            left.wheel = 0.0;
        }
        let was_refused = self.refused.is_some();
        // A list lies over the window, and what is held is not let go of by a key.
        let is_free = self.context.is_none() && self.inspected.is_none();
        let is_held = self.held.is_some();
        if let Some(parts) = &mut self.parts {
            parts.look(locker, &self.fixed, self.in_raid || self.to_try);
            (left.up, left.down, left.left, left.right) = (false, false, false, false);
            if is_free && !is_held {
                let is_inside = parts.holds(input.pointer);
                let wish = parts.update(input, delta);
                if is_inside {
                    if input.click || input.context {
                        // As a click anywhere else, it ends what was going on.
                        (self.work, self.swap) = (None, None);
                    }
                    (left.click, left.context, left.quick, left.wheel) = (false, false, false, 0.0);
                }
                moved |= self.follow(wish, input, locker);
            } else {
                parts.wait(input, is_held, delta);
                let (stash, all) = (&locker.stash, &locker.catalogue);
                let is_aside = self.is_window_aside(input.pointer, stash, all);
                if let Some(parts) = &mut self.parts {
                    parts.is_aside = is_aside;
                }
            }
        }
        moved |= self.update(&left, &mut locker.stash, &locker.catalogue, delta);
        self.forget(&locker.stash);
        if !was_refused {
            self.go_to_refuser(locker, input.width);
        }
        if let Some(parts) = self.parts.as_mut().filter(|_| self.held.is_none()) {
            parts.is_aside = false;
        }
        let (stash, all) = (&locker.stash, &locker.catalogue);
        self.follow_pointer(input.pointer, stash, all, delta);
        if let Some(parts) = &mut self.parts {
            parts.look(locker, &self.fixed, self.in_raid || self.to_try);
        }
        moved
    }

    /// If another gun than the one in the window has just refused something that it would take after
    /// something else, that one is meant, and its window is opened instead.
    fn go_to_refuser(&mut self, locker: &Locker, width: f32) {
        let on = self.refused().and_then(|(target, _)| target.on());
        let (Some(gun), Some(part), None) = (on, self.refused_what(), self.held) else {
            return;
        };
        if self.parts.as_ref().is_none_or(|parts| parts.gun == gun) {
            return;
        }
        let item = locker.stash.get(part).map(|packed| &packed.item);
        let needs = item.and_then(|item| Needs::of(locker, gun, item, Some(part)));
        if needs.is_some_and(|needs| needs.effort() > 0) {
            self.open(gun, width);
        }
    }

    /// Do what is wanted in the window. Returns whether something was moved.
    fn follow(&mut self, wish: Wish, input: &Input, locker: &mut Locker) -> bool {
        let (stash, all) = (&mut locker.stash, &locker.catalogue);
        match wish {
            // Only on the gunbench.
            Wish::Nothing | Wish::Want(..) => {}
            Wish::Close => self.parts = None,
            Wish::Ask(id) => {
                let (at, width) = (input.pointer, input.width);
                self.context = Context::new(id, at, width, stash, all, &self.fixed, self.in_raid);
                if let Some(parts) = &mut self.parts {
                    // The rows may be others once something was done.
                    parts.done();
                    let gun = parts.gun;
                    self.context = self.context.take().map(|context| context.in_window(gun));
                }
                if self.to_try {
                    self.context = self.context.take().map(Context::harmless);
                }
            }
            Wish::Pull(id) => {
                let is_loose = !self.fixed.contains(&id) && stash.get(id).is_some();
                self.held = is_loose.then_some(Held {
                    id,
                    turned: false,
                    by: (0, 0),
                    over: None,
                });
            }
            Wish::Do(deed) => {
                let Some(parts) = &mut self.parts else {
                    return false;
                };
                parts.done();
                let gun = parts.gun;
                if self.takes_time(&deed, stash, all) {
                    return false;
                }
                let done = self.act(deed, stash, all);
                self.let_go = None;
                self.refused = done.err().map(|why| (Target::Thing(gun), why, SAID_FOR));
                return done.is_ok();
            }
        }
        false
    }

    /// Look into a bag where it lies.
    fn look_into(&mut self, bag: Id, stash: &Stash, catalogue: &Catalogue) {
        self.parts = None;
        if self.bag.as_ref().is_none_or(|open| open.id != bag) {
            self.bag = Bag::new(bag, self.width, stash, catalogue);
        }
    }

    /// Open the window of a gun.
    fn open(&mut self, gun: Id, width: f32) {
        self.bag = None;
        self.selected = Some(gun);
        if self.parts.as_ref().is_none_or(|parts| parts.gun != gun) {
            self.parts = Some(Parts::new(gun, width));
        }
    }

    /// Returns whether something was moved. `delta` is the time since the last frame.
    pub fn update(
        &mut self,
        input: &Input,
        stash: &mut Stash,
        catalogue: &Catalogue,
        delta: f32,
    ) -> bool {
        self.width = input.width;
        let refused = self.refused.map(|(to, why, left)| (to, why, left - delta));
        self.refused = refused.filter(|(.., left)| *left > 0.0);
        if let Some(inspect) = &mut self.inspected {
            let goes_on = stash.get(inspect.id).is_some() && inspect.update(input, delta);
            if !goes_on {
                self.inspected = None;
            }
            return false;
        }
        if input.details && self.context.is_none() && self.held.is_none() {
            self.show_or_hide(input.pointer, stash, catalogue);
        }
        if self.context.is_none()
            && self.held.is_none()
            && let Some(bag) = &mut self.bag
        {
            let does = bag.update(input);
            if does == Does::Close {
                self.bag = None;
            }
            if does != Does::Nothing {
                (self.work, self.swap) = (None, None);
                return false;
            }
        }
        if self.scroll(input, stash.room(Grid::Stash, catalogue).high, delta) {
            return false;
        }
        if input.click || input.context {
            (self.work, self.swap) = (None, None);
        }
        if let Some(swap) = &mut self.swap {
            let Some(deed) = swap.update(delta) else {
                return false;
            };
            let then = swap.then.take();
            self.swap = None;
            // Meanwhile a reload that had begun may have changed what there is.
            let done = self.act(deed, stash, catalogue).is_ok();
            if let Some(then) = then.filter(|_| done) {
                self.work_on(Work::new(then), stash, catalogue);
            }
            tracing::debug!(event = events::SWAP_DONE, done);
            return done;
        }
        if let Some(work) = &mut self.work {
            // Nothing else goes on meanwhile.
            let Some(deed) = work.update(delta) else {
                return false;
            };
            let is_over = work.is_single();
            let went = self.act(deed, stash, catalogue).is_ok();
            if !went || is_over {
                self.work = None;
            }
            return went;
        }
        if input.context {
            self.held = None;
            self.refused = None;
            let under = self.under(input.pointer, stash, catalogue);
            let id = under.filter(|id| !self.unknown.contains(id));
            let (at, width, in_raid) = (input.pointer, input.width, self.in_raid);
            self.context = id
                .and_then(|id| Context::new(id, at, width, stash, catalogue, &self.fixed, in_raid));
            if self.parts.is_some() {
                self.context = self.context.take().map(Context::beside_window);
            }
            if self.to_try {
                self.context = self.context.take().map(Context::harmless);
            }
            return false;
        }
        if input.click
            && let Some(mut context) = self.context.take()
        {
            let Some(choice) = context.under(input.pointer) else {
                return false;
            };
            match &choice {
                Choice::Discard => context.ask_again(),
                Choice::Mix => context.ask_for_mix(),
                Choice::Which(choices) => context.show(choices.clone()),
                Choice::More(kind) => context.add_to_mix(kind),
                Choice::LoadMix(mix) => {
                    let work = Work::mix(mix, context.id);
                    return !mix.is_empty() && self.work_on(work, stash, catalogue);
                }
                _ => return self.choose(choice, context.id, stash, catalogue),
            }
            self.context = Some(context);
            return false;
        }
        if self.context.is_some() {
            return false;
        }
        if input.click && input.quick {
            self.held = None;
            self.refused = None;
            let under = self.under(input.pointer, stash, catalogue);
            let Some(id) = under.filter(|id| !self.fixed.contains(id)) else {
                return false;
            };
            let deed = match self.quickly(id, stash, catalogue) {
                Ok(deed) => deed,
                Err(why) => {
                    self.let_go = Some(id);
                    self.refused = Some((Target::Across, why, SAID_FOR));
                    return false;
                }
            };
            if self.takes_time(&deed, stash, catalogue) {
                return false;
            }
            let moved = self.act(deed, stash, catalogue);
            self.go_to(id, stash, catalogue);
            self.refused = moved.err().map(|why| (Target::Across, why, SAID_FOR));
            return moved.is_ok();
        }
        if input.click {
            self.held = self.pick_up(input.pointer, stash, catalogue);
            self.refused = None;
        }
        let Some(mut held) = self.held else {
            return false;
        };
        if input.turn {
            held.turned = !held.turned;
            held.by = (held.by.1, held.by.0);
        }
        let target = self.target(input.pointer, held, stash, catalogue);
        held.over = target.map(|to| {
            let deed = moves(held.id, to, stash, catalogue);
            (
                to,
                deed.carry_out(&self.fixed, &mut stash.clone(), catalogue),
            )
        });
        self.held = Some(held);
        if input.holding {
            return false;
        }
        // Let go of. What is refused is still where it was.
        self.held = None;
        self.let_go = Some(held.id);
        let Some((to, may)) = held.over else {
            return false;
        };
        if let Err(why) = may {
            self.refused = Some((to, why, SAID_FOR));
            return false;
        }
        if let Target::Thing(to) = to
            && work::is_loose(held.id, stash, catalogue)
        {
            let (from, most) = (held.id, u16::MAX);
            return self.move_rounds(Deed::Fill { from, to, most }, stash, catalogue);
        }
        let deed = moves(held.id, to, stash, catalogue);
        if self.takes_time(&deed, stash, catalogue) {
            return false;
        }
        let before = stash.get(held.id).map(|packed| packed.place);
        if self.act(deed, stash, catalogue).is_err() {
            return false;
        }
        if let Target::Thing(gun) = to {
            // Show what became of it.
            self.selected = Some(gun);
        }
        let now = stash.get(held.id).map(|packed| packed.place);
        // One that is only clicked is looked at. To tidy up does not change what is shown.
        let shown = now == before || matches!(now, Some(Place::Worn(_)));
        let kind = stash.get(held.id).map(|packed| packed.item.kind.clone());
        let is_gun = kind.is_some_and(|kind| placeholders::is_gun(&kind));
        if now == before
            && (!is_gun || self.selected == Some(held.id))
            && has_parts(held.id, stash, catalogue)
            && self.parts.as_ref().is_none_or(|parts| parts.gun != held.id)
        {
            // A first click chooses a gun. A helmet or a carrier has nothing else to show.
            let again = self.selected == Some(held.id);
            self.open(held.id, input.width);
            if !again {
                return false;
            }
            self.open(held.id, input.width);
        }
        let has_places = has_places(held.id, stash, catalogue);
        if now == before
            && (!has_places || self.selected == Some(held.id))
            && bag::can_open(held.id, stash, catalogue)
        {
            // What carries plates shows those first.
            self.look_into(held.id, stash, catalogue);
        }
        if shown && has_places {
            self.selected = Some(held.id);
        }
        now != before
    }

    /// Where something goes that is moved to the other side at once. At home, with a bag open, that is
    /// into it or out of it.
    fn quickly(&self, id: Id, stash: &Stash, catalogue: &Catalogue) -> Result<Deed, Refusal> {
        let bag = self
            .bag
            .as_ref()
            .filter(|bag| bag.id != id && !self.in_raid);
        let Some(bag) = bag else {
            return Ok(Deed::Across(id));
        };
        let is_in = |packed: &Packed| matches!(packed.place, Place::Tiles { grid, .. } if grid == Grid::Inside(bag.id));
        let to = match stash.get(id).is_some_and(is_in) {
            true => Grid::Stash,
            false => Grid::Inside(bag.id),
        };
        let place = stash.free_place(id, to, catalogue)?;
        Ok(Deed::Put { id, place })
    }

    /// Move rounds: at home all at once, and in a raid one after another, but for loose ones onto
    /// others.
    fn move_rounds(&mut self, deed: Deed, stash: &mut Stash, catalogue: &Catalogue) -> bool {
        let work = Work::new(deed.clone());
        if self.in_raid
            && !work
                .on()
                .is_some_and(|id| work::is_loose(id, stash, catalogue))
        {
            return self.work_on(work, stash, catalogue);
        }
        let done = self.act(deed, stash, catalogue);
        self.refused = done.err().map(|why| (Target::Across, why, SAID_FOR));
        done.is_ok()
    }

    /// Begin with this in a raid, or do all of it at home, until there is no room or a kind is
    /// missing.
    fn work_on(&mut self, mut work: Work, stash: &mut Stash, catalogue: &Catalogue) -> bool {
        let Some(first) = work.deed() else {
            return false;
        };
        let may = first.carry_out(&self.fixed, &mut stash.clone(), catalogue);
        self.refused = may.err().map(|why| (Target::Across, why, SAID_FOR));
        if may.is_err() {
            return false;
        }
        if self.in_raid {
            self.work = Some(work);
            return false;
        }
        while let Some(deed) = work.update(f32::INFINITY) {
            if self.act(deed, stash, catalogue).is_err() {
                break;
            }
        }
        true
    }

    /// What is not there any more, as somebody else took it, can not be held or worked on.
    pub fn forget(&mut self, stash: &Stash) {
        let is_there = |id: Id| stash.get(id).is_some();
        self.held = self.held.filter(|held| is_there(held.id));
        self.selected = self.selected.filter(|id| is_there(*id));
        self.parts.take_if(|parts| !is_there(parts.gun));
        self.bag.take_if(|bag| !is_there(bag.id));
        let is_known = |subject: &Subject| match *subject {
            Subject::Thing(id) | Subject::Place(id, _) => is_there(id),
            Subject::New(_) => true,
        };
        self.about = self.about.filter(is_known);
        self.context.take_if(|context| !is_there(context.id));
        self.uses = self.uses.filter(|id| is_there(*id));
        let is_worked_on = |work: &mut Work| !work.on().is_some_and(is_there);
        self.work.take_if(is_worked_on);
        self.swap
            .take_if(|swap| !swap.changes.iter().all(|change| is_there(change.gun)));
    }

    /// Do it, and remember it for whoever runs the raid.
    pub fn act(
        &mut self,
        deed: Deed,
        stash: &mut Stash,
        catalogue: &Catalogue,
    ) -> Result<(), Refusal> {
        deed.carry_out(&self.fixed, stash, catalogue)?;
        for hidden in [&mut self.fixed, &mut self.unknown] {
            stash.keep_unknown(hidden);
        }
        // Whoever puts a bag on sees all that is in it already.
        self.bag
            .take_if(|bag| !bag::can_open(bag.id, stash, catalogue));
        if self.in_raid {
            self.deeds.push(deed);
        }
        Ok(())
    }

    /// In a raid the magazine of a gun is not changed at once. Returns whether that is what
    /// this does, and has begun.
    fn takes_time(&mut self, deed: &Deed, stash: &Stash, catalogue: &Catalogue) -> bool {
        if !self.in_raid {
            return false;
        }
        let swap = Swap::new(deed.clone(), &self.fixed, stash, catalogue);
        let Some(swap) = swap else {
            return false;
        };
        self.selected = swap.changes.last().map(|change| change.gun);
        self.refused = None;
        self.swap = Some(swap);
        true
    }

    /// What was asked for in the list at the pointer.
    fn choose(&mut self, choice: Choice, id: Id, stash: &mut Stash, all: &Catalogue) -> bool {
        // Folded is the whole gun, wherever that was asked for.
        let id = match stash.get(id).map(|packed| packed.place) {
            Some(Place::Fitted { to, .. }) if choice == Choice::Flip => to,
            _ => id,
        };
        match choice {
            Choice::Use => self.uses = Some(id),
            Choice::Look => self.selected = Some(id),
            Choice::Details => (self.about, self.has_panel) = (Some(Subject::Thing(id)), true),
            Choice::Others => {
                if let Some(Place::Fitted { to, at }) = stash.get(id).map(|packed| packed.place) {
                    self.open(to, self.width);
                    if let Some(parts) = &mut self.parts {
                        parts.choose(Some(at));
                    }
                }
            }
            // One can look at a gun and change it at once.
            Choice::Open => self.look_into(id, stash, all),
            Choice::Inspect if has_parts(id, stash, all) => self.open(id, self.width),
            Choice::Inspect | Choice::Closely => self.inspected = Some(Inspect::new(id)),
            _ => {}
        }
        if choice == Choice::UnloadGun {
            return self.unload(id, stash, all);
        }
        let Some(deed) = choice.deed(id) else {
            self.go_to(id, stash, all);
            return false;
        };
        if matches!(
            choice,
            Choice::Load(_) | Choice::Unload | Choice::Chamber(_) | Choice::Clear
        ) {
            return self.move_rounds(deed, stash, all);
        }
        if self.takes_time(&deed, stash, all) {
            return false;
        }
        let kind = stash.get(id).map(|packed| packed.item.kind.clone());
        if let Err(why) = self.act(deed, stash, all) {
            let to = match choice {
                Choice::Fit(gun) => Target::Thing(gun),
                _ => Target::Across,
            };
            self.let_go = Some(id);
            self.refused = Some((to, why, SAID_FOR));
            return false;
        }
        if choice == Choice::DiscardForGood {
            tracing::info!(event = events::THING_THROWN_AWAY, thing = kind);
            self.selected = self.selected.filter(|shown| stash.get(*shown).is_some());
        }
        if let Choice::Fit(gun) = choice {
            self.selected = Some(gun);
        }
        self.go_to(id, stash, all);
        true
    }

    /// What the player has just chosen to use.
    pub fn used(&mut self) -> Option<Id> {
        self.uses.take()
    }

    /// Where the held thing would go. What can be fitted goes onto things that have places.
    fn target(
        &self,
        point: (f32, f32),
        held: Held,
        stash: &Stash,
        catalogue: &Catalogue,
    ) -> Option<Target> {
        let item = &stash.get(held.id)?.item;
        if let Some(parts) = self.parts.as_ref().filter(|parts| parts.holds(point)) {
            // Never what is behind the window.
            let to = parts.gun;
            let takes = |at| {
                let answer = stash.takes_at(to, at, item, Some(held.id), catalogue);
                crate::menus::fits::has_place(answer.map(|()| at))
            };
            let place = parts.dropped_on(point, takes);
            let place = place.map(|at| Place::Fitted { to, at });
            let from = stash.get(held.id)?.place;
            let is_on_it = matches!(from, Place::Fitted { to: on, .. } if on == to);
            // Let go of on the gun that it is on, a part stays there.
            let place = place.filter(|place| *place != from);
            let meant = place.filter(|place| {
                let answer = match place {
                    Place::Fitted { at, .. } => {
                        stash.takes_at(to, *at, item, Some(held.id), catalogue)
                    }
                    _ => Ok(()),
                };
                answer != Err(Refusal::DoesNotFit)
            });
            // Not quite the right place still is the right gun.
            let gun = (!is_on_it && held.id != to).then_some(Target::Thing(to));
            return meant.map(Target::Place).or(gun);
        }
        if catalogue.is_fitted(item) {
            let thing = self.under(point, stash, catalogue);
            let thing = thing.filter(|id| *id != held.id && has_places(*id, stash, catalogue));
            if let Some(thing) = thing {
                return Some(Target::Thing(thing));
            }
        }
        if work::is_loose(held.id, stash, catalogue) {
            let onto = self.under(point, stash, catalogue).filter(|id| {
                *id != held.id
                    && !self.fixed.contains(id)
                    && (work::is_loose(*id, stash, catalogue)
                        || work::can_be_filled(*id, stash, catalogue))
            });
            if let Some(onto) = onto {
                return Some(Target::Thing(onto));
            }
        }
        let place = layout::place(point, held.by, held.turned, self.seen(), stash, catalogue);
        place.map(Target::Place)
    }

    fn pick_up(&self, point: (f32, f32), stash: &Stash, catalogue: &Catalogue) -> Option<Held> {
        let under = self.under(point, stash, catalogue);
        let id = under.filter(|id| !self.fixed.contains(id))?;
        let packed = stash.get(id)?;
        let (turned, by) = match packed.place {
            Place::Worn(_) | Place::Fitted { .. } => (false, (0, 0)),
            Place::Tiles { turned, .. } => {
                let area = layout::whole(id, packed.place, self.seen(), stash, catalogue)?;
                let tile = |at: f32, from: f32| ((at - from) / TILE) as u8;
                (turned, (tile(point.0, area.x), tile(point.1, area.y)))
            }
        };
        Some(Held {
            id,
            turned,
            by,
            over: None,
        })
    }
}

fn is_gun(id: Id, stash: &Stash) -> bool {
    let packed = stash.get(id);
    packed.is_some_and(|packed| placeholders::is_gun(&packed.item.kind))
}

/// Whether something can be fitted to it.
pub fn has_places(id: Id, stash: &Stash, catalogue: &Catalogue) -> bool {
    let kind = stash.get(id).and_then(|p| catalogue.kind(&p.item));
    kind.is_some_and(|kind| !kind.mounts.is_empty())
}

/// Whether what is on it is changed in the window: guns, helmets and plate carriers alike.
pub fn has_parts(id: Id, stash: &Stash, catalogue: &Catalogue) -> bool {
    has_places(id, stash, catalogue)
}

/// What it is to let go of something there.
fn moves(id: Id, to: Target, stash: &Stash, catalogue: &Catalogue) -> Deed {
    match to {
        Target::Thing(to) if work::is_loose(id, stash, catalogue) => Deed::Fill {
            from: id,
            to,
            most: u16::MAX,
        },
        Target::Thing(on) => Deed::Fit { id, on },
        Target::Place(place @ Place::Fitted { .. }) => Deed::FitAt { id, place },
        Target::Place(place) => Deed::Put { id, place },
        Target::Across => Deed::Across(id),
    }
}

#[cfg(test)]
mod tests {
    use backup_sim::stash::{Grid, Slot};

    use super::*;
    use crate::content::placeholders::STASH_SIZE;
    use crate::storage::packed;
    use crate::storage::stash::Locker;

    /// The middle of a tile.
    fn tile(grid: Grid, x: u8, y: u8) -> (f32, f32) {
        let (left, top) = layout::grid(grid);
        let middle = |from: f32, n: u8| from + (f32::from(n) + 0.5) * TILE;
        (middle(left, x), middle(top, y))
    }

    fn worn(slot: Slot) -> (f32, f32) {
        let (area, _) = layout::slot(slot);
        (area.x + area.wide / 2.0, area.y + area.high / 2.0)
    }

    /// Drag from one point to another, turning on the way if asked to.
    fn drag(locker: &mut Locker, from: (f32, f32), to: (f32, f32), turn: bool) -> bool {
        drag_with(&mut Drag::default(), locker, from, to, turn)
    }

    fn drag_with(
        drag: &mut Drag,
        locker: &mut Locker,
        from: (f32, f32),
        to: (f32, f32),
        turn: bool,
    ) -> bool {
        let mut step = |pointer, click, holding, turn| {
            let input = Input {
                pointer,
                click,
                holding,
                turn,
                ..Default::default()
            };
            drag.update(&input, &mut locker.stash, &locker.catalogue, 0.1)
        };
        assert!(!step(from, true, true, false));
        assert!(!step(to, false, true, turn));
        step(to, false, false, false)
    }

    /// A new pistol, a bandage in the first row, and room for 31 rows.
    fn high_stash() -> Locker {
        let mut locker = Locker::unsaved().unwrap();
        locker.stash.grow(31);
        let bandage = locker.catalogue.new_item("placeholder:bandage");
        let first = at(0, 0);
        locker.stash.add(bandage, first, &locker.catalogue).unwrap();
        locker
    }

    fn at(x: u8, y: u8) -> Place {
        Place::Tiles {
            grid: Grid::Stash,
            x,
            y,
            turned: false,
        }
    }

    #[test]
    fn a_high_stash_goes_up_and_down_with_wheel_keys_and_bar() {
        let mut locker = high_stash();
        let mut drag = Drag::default();
        let mut after = |drag: &mut Drag, input: Input| {
            drag.update(&input, &mut locker.stash, &locker.catalogue, 0.1);
            drag.top
        };
        let nothing = Input::default();
        let wheel = |wheel| Input { wheel, ..nothing };
        assert_eq!(after(&mut drag, wheel(1.0)), 0, "it is at the top");
        assert_eq!(after(&mut drag, wheel(-1.0)), 2);
        assert_eq!(after(&mut drag, wheel(-100.0)), 18, "31 rows, and 13 seen");
        let key = |up, down, page_up, page_down| Input {
            up,
            down,
            page_up,
            page_down,
            ..nothing
        };
        assert_eq!(after(&mut drag, key(true, false, false, false)), 14);
        assert_eq!(after(&mut drag, key(false, false, true, false)), 2);
        assert_eq!(after(&mut drag, key(false, true, false, false)), 6);
        assert_eq!(after(&mut drag, key(false, false, false, true)), 18);

        // The bar, however far the pointer strays from it, until it is let go.
        let [groove, knob] = layout::bar(31, 18).unwrap();
        assert_eq!(knob.y + knob.high, groove.y + groove.high);
        let pull = |x, y, click, holding| Input {
            pointer: (x, y),
            click,
            holding,
            ..nothing
        };
        assert_eq!(after(&mut drag, pull(groove.x, groove.y, true, true)), 0);
        let middle = groove.y + groove.high / 2.0;
        assert_eq!(after(&mut drag, pull(300.0, middle, false, true)), 9);
        assert_eq!(after(&mut drag, pull(300.0, 239.0, false, true)), 18);
        assert_eq!(after(&mut drag, pull(300.0, middle, false, false)), 18);
        assert_eq!(after(&mut drag, pull(groove.x, middle, false, true)), 18);

        // As high as the screen, there is nowhere to go.
        assert_eq!(layout::bar(13, 0), None);
        let mut low = Locker::unsaved().unwrap();
        let mut drag = Drag::default();
        drag.update(&wheel(-3.0), &mut low.stash, &low.catalogue, 0.1);
        assert_eq!(drag.top, 0);
    }

    #[test]
    fn things_are_carried_to_the_last_row_and_taken_from_there() {
        let mut locker = high_stash();
        let mut drag = Drag::default();
        let mut step = |drag: &mut Drag, pointer, click, holding, time| {
            let input = Input {
                pointer,
                click,
                holding,
                ..Input::default()
            };
            drag.update(&input, &mut locker.stash, &locker.catalogue, time)
        };
        let window = layout::window();
        let below = (window.x + 5.0, window.y + window.high + 6.0);
        step(&mut drag, tile(Grid::Stash, 0, 0), true, true, 0.1);
        step(&mut drag, below, false, true, 0.1);
        assert_eq!(drag.top, 0, "not at once");
        for _ in 0..60 {
            step(&mut drag, below, false, true, 0.05);
        }
        assert_eq!(drag.top, 18);
        assert!(step(&mut drag, tile(Grid::Stash, 4, 12), false, false, 0.1));
        assert_eq!(place_of(&locker, "bandage"), at(4, 30));

        // The lower half of something is seen in the first row, and taken by that.
        let medkit = locker.catalogue.new_item("placeholder:medkit");
        let medkit = locker.stash.add(medkit, at(0, 9), &locker.catalogue);
        let medkit = medkit.unwrap();
        drag.top = 10;
        let area = |locker: &Locker, top| {
            let packed = locker.stash.get(medkit).unwrap();
            let selected = None;
            layout::area(
                medkit,
                packed.place,
                Seen {
                    selected,
                    top,
                    ..Seen::default()
                },
                &locker.stash,
                &locker.catalogue,
            )
        };
        assert_eq!(area(&locker, 10).unwrap().high, TILE);
        assert_eq!(area(&locker, 11), None);
        let lower = tile(Grid::Stash, 1, 0);
        let to = tile(Grid::Stash, 6, 5);
        assert!(drag_with(&mut drag, &mut locker, lower, to, false));
        assert_eq!(place_of(&locker, "medkit"), at(5, 14));
        // What is not seen is not under the pointer.
        let (stash, all) = (&locker.stash, &locker.catalogue);
        assert_eq!(drag.under(tile(Grid::Stash, 4, 13), stash, all), None);
    }

    #[test]
    fn what_is_moved_into_the_stash_is_seen_there() {
        let mut locker = high_stash();
        let all = locker.catalogue.clone();
        // Helmets, five in two rows, and the pistol goes below them.
        for _ in 0..45 {
            let item = all.new_item("placeholder:helmet");
            locker.stash.add_anywhere(&item, Grid::Stash, &all).unwrap();
        }
        let mut drag = Drag::default();
        let input = Input {
            pointer: worn(Slot::FirstWeapon),
            click: true,
            holding: true,
            quick: true,
            ..Input::default()
        };
        assert!(drag.update(&input, &mut locker.stash, &all, 0.1));
        let gun = locker
            .stash
            .things()
            .find(|(_, p)| p.item.kind == "placeholder:g9");
        let (id, gun) = gun.unwrap();
        assert!(matches!(gun.place, Place::Tiles { y: 13.., .. }), "{gun:?}");
        assert!(drag.top > 0);
        assert!(layout::area(id, gun.place, drag.seen(), &locker.stash, &all).is_some());
    }

    fn place_of(locker: &Locker, kind: &str) -> Place {
        let mut things = locker.stash.things();
        let kind = format!("placeholder:{kind}");
        things.find(|(_, p)| p.item.kind == kind).unwrap().1.place
    }

    /// One with everything but the Saba and its magazines, so that there is room to move.
    fn with_room() -> Locker {
        let mut locker = Locker::with_everything().unwrap();
        for kind in ["saba", "saba_magazine", "saba_magazine"] {
            let kind = format!("placeholder:{kind}");
            let mut things = locker.stash.things();
            let (id, _) = things.find(|(_, p)| p.item.kind == kind).unwrap();
            drop(things);
            locker.stash.throw_away(id, &locker.catalogue).unwrap();
        }
        locker
    }

    #[test]
    fn things_are_dragged_turned_worn_and_refused() {
        let mut locker = with_room();
        let stash = |x, y| tile(Grid::Stash, x, y);
        // The submachine gun, held by its third tile, goes down and onto its side.
        assert!(drag(&mut locker, stash(2, 0), stash(8, 5), true));
        let turned = Place::Tiles {
            grid: Grid::Stash,
            x: 8,
            y: 3,
            turned: true,
        };
        assert_eq!(place_of(&locker, "smg9"), turned);
        // Onto the shotgun, and past the edge, it is refused.
        assert!(!drag(&mut locker, stash(8, 3), stash(0, 2), false));
        assert!(!drag(&mut locker, stash(8, 3), stash(9, 12), false));
        assert_eq!(place_of(&locker, "smg9"), turned);
        // It can be worn as a weapon and not on the head.
        assert!(!drag(&mut locker, stash(8, 3), worn(Slot::Helmet), false));
        assert!(drag(
            &mut locker,
            stash(8, 3),
            worn(Slot::SecondWeapon),
            false
        ));
        // The backpack gives room for a magazine, and stays on while that is in it.
        let inside = tile(Grid::Backpack, 3, 3);
        assert!(!drag(&mut locker, stash(8, 0), inside, false));
        assert!(drag(&mut locker, stash(1, 5), worn(Slot::Backpack), false));
        assert!(drag(&mut locker, stash(8, 0), inside, false));
        assert!(!drag(&mut locker, worn(Slot::Backpack), stash(0, 9), false));
        // Dropped nowhere, a thing stays where it was.
        assert!(!drag(
            &mut locker,
            worn(Slot::Backpack),
            (300.0, 230.0),
            false
        ));
        assert_eq!(place_of(&locker, "backpack"), Place::Worn(Slot::Backpack));
        assert!(locker.stash.missing(&locker.catalogue).is_empty());
    }

    /// Every tile of the largest pack can be reached, down to its last row.
    #[test]
    fn the_largest_pack_is_filled_and_emptied_with_the_mouse() {
        let mut locker = packed::four_rifles(Stash::new(STASH_SIZE));
        let empty = Stash::new(STASH_SIZE);
        let room = locker.stash.room(Grid::Backpack, &locker.catalogue);
        for (x, y) in (0..room.high).flat_map(|y| (0..room.wide).map(move |x| (x, y))) {
            let point = tile(Grid::Backpack, x, y);
            assert!(point.1 < 240.0 && point.0 < 320.0);
            let found = Drag::default().under(point, &locker.stash, &locker.catalogue);
            assert!(found.is_some(), "{x}, {y}");
        }
        // A smaller bag takes its place, and nothing falls out.
        let (count, bag) = (locker.stash.things().count(), packed::kind("sling_bag"));
        let bag = locker.catalogue.new_item(&bag);
        locker.stash.add(bag, at(0, 0), &locker.catalogue).unwrap();
        let back = worn(Slot::Backpack);
        let first = tile(Grid::Stash, 0, 0);
        assert!(drag(&mut locker, first, back, false));
        assert_eq!(place_of(&locker, "sling_bag"), Place::Worn(Slot::Backpack));
        assert!(drag(&mut locker, first, back, false));
        assert_eq!(place_of(&locker, "sling_bag"), at(0, 0));
        assert!(drag(&mut locker, back, tile(Grid::Stash, 5, 5), false));
        assert!(drag(&mut locker, tile(Grid::Stash, 5, 5), back, false));
        assert_eq!(locker.stash.things().count(), count + 1);

        // The last row goes home and comes back, turned on its way.
        let (last, home) = (tile(Grid::Backpack, 4, 8), tile(Grid::Stash, 3, 3));
        assert!(drag(&mut locker, last, home, true));
        assert!(drag(&mut locker, home, last, true));
        let mut drag = Drag::default();
        for y in [0, 2, 4, 6, 8, 8, 8, 8, 8] {
            let x = (0..5).find(|x| {
                let point = tile(Grid::Backpack, *x, y);
                let found = drag.under(point, &locker.stash, &locker.catalogue);
                found.is_some()
            });
            let input = Input {
                pointer: tile(Grid::Backpack, x.unwrap(), y),
                click: true,
                holding: true,
                quick: true,
                ..Input::default()
            };
            assert!(drag.update(&input, &mut locker.stash, &locker.catalogue, 0.1));
        }
        assert!(packed::is_empty(&locker));
        assert!(drag_with(
            &mut drag,
            &mut locker,
            back,
            tile(Grid::Stash, 6, 8),
            false
        ));
        assert_eq!(locker.stash.things().count(), count + 1);
        assert_eq!(
            locker.stash.room(Grid::Backpack, &locker.catalogue),
            empty.room(Grid::Backpack, &locker.catalogue)
        );
    }

    #[test]
    fn one_looks_into_a_bag_that_lies_there() {
        let mut locker = packed::four_rifles(Stash::new(STASH_SIZE));
        let count = locker.stash.things().count();
        let mut drag = Drag::default();
        let mut input = Input {
            width: 426.0,
            ..Input::default()
        };
        let mut press = |drag: &mut Drag, locker: &mut Locker, from, to, quick| {
            (input.pointer, input.click, input.holding) = (from, true, true);
            input.quick = quick;
            let first = drag.go_on(&input, locker, 0.1);
            (input.pointer, input.click, input.quick) = (to, false, false);
            let on_the_way = drag.go_on(&input, locker, 0.1);
            input.holding = false;
            drag.go_on(&input, locker, 0.1) || first || on_the_way
        };
        let lies = tile(Grid::Stash, 1, 1);
        assert!(press(
            &mut drag,
            &mut locker,
            worn(Slot::Backpack),
            lies,
            false
        ));
        assert_eq!(drag.bag, None);
        press(&mut drag, &mut locker, lies, lies, false);
        let open = drag.bag.as_ref().unwrap().open();
        assert!(open.area.y >= 46.0 && open.area.y + open.area.high <= 240.0);
        let inside = |drag: &Drag, x: u8, y: u8| {
            let (left, top) = drag.bag.as_ref().unwrap().open().tiles;
            let middle = |from: f32, n: u8| from + (f32::from(n) + 0.5) * TILE;
            (middle(left, x), middle(top, y))
        };
        // Moved by its title, it is still whole on the screen, and so is what is in it.
        let title = (open.area.x + 8.0, open.area.y + 5.0);
        press(&mut drag, &mut locker, title, (900.0, 900.0), false);
        let moved = drag.bag.as_ref().unwrap().area();
        assert!(moved.x > open.area.x && moved.x + moved.wide <= 426.0);
        press(
            &mut drag,
            &mut locker,
            (moved.x + 8.0, moved.y + 5.0),
            title,
            false,
        );
        for (x, y) in (0..10).flat_map(|y| (0..5).map(move |x| (x, y))) {
            let point = inside(&drag, x, y);
            let found = drag.under(point, &locker.stash, &locker.catalogue);
            assert!(found.is_some(), "{x}, {y}");
        }
        // Out of it, and into it again.
        let (first, home) = (inside(&drag, 1, 0), tile(Grid::Stash, 6, 0));
        assert!(press(&mut drag, &mut locker, first, home, false));
        assert_eq!(place_of(&locker, "mk4"), at(5, 0));
        assert!(
            !press(&mut drag, &mut locker, lies, first, false),
            "not itself"
        );
        assert!(press(&mut drag, &mut locker, home, first, true));
        let bag = drag.bag.as_ref().unwrap().id;
        let into = Place::Tiles {
            grid: Grid::Inside(bag),
            x: 0,
            y: 0,
            turned: false,
        };
        assert_eq!(place_of(&locker, "mk4"), into);
        assert!(press(&mut drag, &mut locker, first, first, true));
        assert!(matches!(
            place_of(&locker, "mk4"),
            Place::Tiles {
                grid: Grid::Stash,
                ..
            }
        ));
        // The cross closes it, and so does putting it on.
        let cross = drag.bag.as_ref().unwrap().cross();
        let cross = (cross.x + 5.0, cross.y + 5.0);
        press(&mut drag, &mut locker, cross, cross, false);
        assert_eq!(drag.bag, None);
        press(&mut drag, &mut locker, lies, lies, false);
        assert!(drag.asks() && drag.close() && !drag.asks());
        press(&mut drag, &mut locker, lies, lies, false);
        assert!(
            press(&mut drag, &mut locker, lies, worn(Slot::Helmet), false) || drag.bag.is_some()
        );
        drag.close();
        assert!(press(
            &mut drag,
            &mut locker,
            lies,
            worn(Slot::Backpack),
            false
        ));
        assert_eq!(drag.bag, None);
        assert_eq!(locker.stash.things().count(), count);
    }

    #[test]
    fn a_click_with_shift_moves_things_across() {
        let mut locker = Locker::with_everything().unwrap();
        let mut drag = Drag::default();
        let mut click = |locker: &mut Locker, pointer| {
            let input = Input {
                pointer,
                click: true,
                holding: true,
                quick: true,
                ..Input::default()
            };
            let moved = drag.update(&input, &mut locker.stash, &locker.catalogue, 0.1);
            assert_eq!(drag.held, None);
            (moved, drag.refused().map(|(_, why)| why))
        };
        let medkit = tile(Grid::Stash, 3, 4);
        let refused = (false, Some(Refusal::NoRoom));
        assert_eq!(click(&mut locker, medkit), refused, "no backpack");
        assert_eq!(click(&mut locker, tile(Grid::Stash, 0, 4)), (true, None));
        assert_eq!(place_of(&locker, "backpack"), Place::Worn(Slot::Backpack));
        assert_eq!(click(&mut locker, medkit), (true, None));
        let inside = tile(Grid::Backpack, 0, 0);
        assert!(matches!(
            place_of(&locker, "medkit"),
            Place::Tiles {
                grid: Grid::Backpack,
                ..
            }
        ));
        assert_eq!(click(&mut locker, inside), (true, None));
        assert!(matches!(
            place_of(&locker, "medkit"),
            Place::Tiles {
                grid: Grid::Stash,
                ..
            }
        ));
    }

    #[test]
    fn a_right_click_asks_what_to_do() {
        let mut locker = Locker::with_everything().unwrap();
        let mut drag = Drag {
            in_raid: true,
            ..Drag::default()
        };
        let mut press = |locker: &mut Locker, pointer, right: bool| {
            let input = Input {
                pointer,
                click: !right,
                context: right,
                ..Input::default()
            };
            let moved = drag.update(&input, &mut locker.stash, &locker.catalogue, 0.1);
            let rows = drag.context.iter().flat_map(|context| {
                let rows = context.choices.iter().enumerate();
                rows.map(|(i, (_, words))| (words.clone(), context.row(i)))
            });
            let rows: Vec<_> = rows.collect();
            (moved, rows, drag.used())
        };
        let names = |rows: &[(String, layout::Area)]| -> Vec<String> {
            rows.iter().map(|(words, _)| words.clone()).collect()
        };
        let middle = |(_, area): &(String, layout::Area)| (area.x + 5.0, area.y + 5.0);

        let (_, rows, _) = press(&mut locker, tile(Grid::Stash, 0, 4), true);
        assert_eq!(
            names(&rows),
            ["Look inside: empty", "Details", "Inspect", "Put on"],
            "the backpack"
        );
        assert!(press(&mut locker, middle(&rows[3]), false).0);
        assert_eq!(place_of(&locker, "backpack"), Place::Worn(Slot::Backpack));

        let (_, rows, _) = press(&mut locker, tile(Grid::Stash, 3, 4), true);
        assert_eq!(
            names(&rows),
            ["Use", "Details", "Inspect", "Take"],
            "the medkit"
        );
        let (moved, rows, used) = press(&mut locker, middle(&rows[0]), false);
        assert!(!moved && rows.is_empty());
        let kind = &locker.stash.get(used.unwrap()).unwrap().item.kind;
        assert_eq!(kind, "placeholder:medkit");

        let (_, rows, _) = press(&mut locker, tile(Grid::Stash, 6, 7), true);
        let words = names(&rows);
        assert_eq!(words[2], "Take", "the red dot");
        assert!(words.contains(&"Fit to the G9".to_owned()), "{words:?}");
        let (moved, rows, _) = press(&mut locker, (1.0, 1.0), false);
        assert!(!moved && rows.is_empty(), "a click beside it closes it");
    }

    #[test]
    fn a_full_bag_is_thrown_away_only_after_it_was_said_what_is_in_it() {
        let mut locker = packed::four_rifles(Stash::new(STASH_SIZE));
        let mut drag = Drag::default();
        let lies = tile(Grid::Stash, 1, 1);
        assert!(drag_with(
            &mut drag,
            &mut locker,
            worn(Slot::Backpack),
            lies,
            false
        ));
        let mut press = |locker: &mut Locker, pointer, right: bool| {
            let input = Input {
                pointer,
                click: !right,
                context: right,
                ..Input::default()
            };
            drag.go_on(&input, locker, 0.1);
            let rows = drag.context.iter().flat_map(|context| {
                let rows = context.choices.iter().enumerate();
                rows.map(|(i, (_, words))| (words.clone(), context.row(i)))
            });
            rows.collect::<Vec<_>>()
        };
        let row = |rows: &[(String, layout::Area)], begin: &str| {
            let (_, area) = rows.iter().find(|(words, _)| words.starts_with(begin))?;
            Some((area.x + 5.0, area.y + 5.0))
        };
        let rows = press(&mut locker, lies, true);
        assert!(row(&rows, "Look inside (9)").is_some(), "{rows:?}");
        let before = locker.stash.things().count();
        let rows = press(&mut locker, row(&rows, "Throw away").unwrap(), false);
        assert_eq!(locker.stash.things().count(), before);
        let sure = row(&rows, "Sure? With 9 things in it").unwrap();
        press(&mut locker, sure, false);
        assert!(locker.stash.things().count() <= before - 10);
    }

    /// Full or empty, the list says the same until it was searched.
    #[test]
    fn a_bag_that_was_not_searched_does_not_say_what_is_in_it() {
        let mut locker = packed::four_rifles(Stash::new(STASH_SIZE));
        let bag = locker.stash.worn(Slot::Backpack).unwrap().clone();
        let mut things = locker.stash.things();
        let (bag, _) = things.find(|(_, packed)| **packed == bag).unwrap();
        drop(things);
        locker.stash.quick_move(bag, &locker.catalogue).unwrap();
        let says = |locker: &Locker| {
            let fixed = BTreeSet::new();
            let (stash, all) = (&locker.stash, &locker.catalogue);
            let context = Context::new(bag, (10.0, 60.0), 426.0, stash, all, &fixed, true);
            let details = crate::menus::stash::details::Details::of(locker, bag)
                .unwrap()
                .unwrap();
            let numbers = details
                .numbers
                .iter()
                .map(|n| format!("{} {}", n.what, n.value));
            (
                context.unwrap().choices[0].1.clone(),
                numbers.collect::<Vec<_>>(),
            )
        };
        let (words, numbers) = says(&locker);
        assert_eq!(words, "Look inside (9)");
        assert!(numbers.contains(&"Inside 9 things".into()), "{numbers:?}");
        locker.stash.close(bag);
        let full = says(&locker);
        assert_eq!(full.0, "Look inside (?)");
        assert!(full.1.contains(&"Inside ?".into()), "{:?}", full.1);
        let held: Vec<Id> = locker.stash.held_in(bag).map(|(id, _)| id).collect();
        for id in held {
            locker.stash.throw_away(id, &locker.catalogue).unwrap();
        }
        assert_eq!(says(&locker), full, "empty");
    }

    #[test]
    fn attachments_are_dragged_onto_guns_and_off_again() {
        let mut locker = with_room();
        let mut drag = Drag::default();
        let stash = |x, y| tile(Grid::Stash, x, y);
        let mut go = |locker: &mut Locker, from, to| {
            let moved = drag_with(&mut drag, locker, from, to, false);
            let refused = drag.refused().map(|(_, why)| why);
            (moved, refused, drag.selected)
        };
        let id = |locker: &Locker, kind: &str| {
            let kind = format!("placeholder:{kind}");
            let mut things = locker.stash.things();
            things.find(|(_, p)| p.item.kind == kind).unwrap().0
        };
        // The red dot onto the submachine gun, in place of its irons, which need some room.
        let smg9 = id(&locker, "smg9");
        let (dot, gun) = (stash(6, 7), stash(1, 1));
        assert_eq!(go(&mut locker, dot, gun), (true, None, Some(smg9)));
        let on = place_of(&locker, "red_dot");
        assert!(matches!(on, Place::Fitted { to, .. } if to == smg9));
        assert!(matches!(
            place_of(&locker, "smg9_irons"),
            Place::Tiles { .. }
        ));
        // The shell holder does not go there, and it says so.
        let (holder, does_not) = (stash(7, 7), Some(Refusal::DoesNotFit));
        let before = place_of(&locker, "shell_holder");
        assert_eq!(go(&mut locker, holder, gun), (false, does_not, Some(smg9)));
        assert_eq!(place_of(&locker, "shell_holder"), before);
        let bernard = id(&locker, "bernard");
        let (moved, ..) = go(&mut locker, holder, stash(2, 3));
        assert!(moved);
        assert_eq!(locker.fitted(bernard).len(), 7);
        // To move another gun leaves this one chosen.
        let bare = (stash(1, 1), stash(7, 11));
        assert_eq!(go(&mut locker, bare.0, bare.1), (true, None, Some(bernard)));
        assert_eq!(go(&mut locker, bare.1, bare.0), (true, None, Some(bernard)));
        // The first click on another gun chooses it, and the second opens its window.
        assert_eq!(go(&mut locker, gun, gun), (false, None, Some(smg9)));
        assert!(drag.parts.is_none());
        assert!(!drag_with(&mut drag, &mut locker, gun, gun, false));
        assert_eq!(drag.parts.as_ref().map(|parts| parts.gun), Some(smg9));
        drag.parts = None;
        // A magazine goes into a gun that it is dropped on, and one for another does not.
        let area = |locker: &Locker, id: Id| {
            let place = locker.stash.get(id).unwrap().place;
            let (stash, all) = (&locker.stash, &locker.catalogue);
            let area = layout::area(id, place, Seen::default(), stash, all).unwrap();
            (area.x + 3.0, area.y + 3.0)
        };
        let piercing = id(&locker, "smg9_magazine_armour_piercing");
        let from = area(&locker, piercing);
        assert!(drag_with(&mut drag, &mut locker, from, gun, false));
        let inside = locker.stash.magazine_in(smg9, &locker.catalogue);
        assert_eq!(inside.map(|(id, _)| id), Some(piercing));
        let wrong = area(&locker, id(&locker, "g9_magazine_hollow_point"));
        assert!(!drag_with(&mut drag, &mut locker, wrong, gun, false));
    }

    /// The one on this tile of the stash: what it is, and how many rounds there are.
    fn on(locker: &Locker, (x, y): (u8, u8)) -> (Id, String, u16) {
        let drag = Drag::default();
        let (stash, all) = (&locker.stash, &locker.catalogue);
        let id = drag.under(tile(Grid::Stash, x, y), stash, all).unwrap();
        let item = &stash.get(id).unwrap().item;
        (id, item.kind.replace("placeholder:", ""), item.count)
    }

    /// Choose this from the list of what is on a tile.
    fn ask(drag: &mut Drag, locker: &mut Locker, (x, y): (u8, u8), words: &str) -> bool {
        let pointer = tile(Grid::Stash, x, y);
        let right = Input {
            pointer,
            context: true,
            ..Input::default()
        };
        drag.update(&right, &mut locker.stash, &locker.catalogue, 0.1);
        let has = |(_, says): &(Choice, String)| says.starts_with(words);
        if !drag.context.as_ref().unwrap().choices.iter().any(has) {
            // It is one of several kinds.
            let first = words.split(' ').next().unwrap();
            let more = if first == "Load" {
                "Load  >"
            } else {
                "Chamber a round  >"
            };
            assert!(!click_on(drag, locker, more));
        }
        let context = drag.context.as_ref().unwrap();
        let row = context.choices.iter().position(has).unwrap();
        let area = context.row(row);
        let click = Input {
            pointer: (area.x + 5.0, area.y + 5.0),
            click: true,
            ..Input::default()
        };
        drag.update(&click, &mut locker.stash, &locker.catalogue, 0.1)
    }

    const MAGAZINE: (u8, u8) = (2, 7);
    const BALL: (u8, u8) = (5, 9);
    const HOLLOW: (u8, u8) = (6, 9);

    #[test]
    fn magazines_are_emptied_and_filled_at_once_at_home() {
        let mut locker = Locker::with_everything().unwrap();
        let mut drag = Drag::default();
        let (_, kind, holds) = on(&locker, MAGAZINE);
        assert_eq!((kind.as_str(), holds), ("g9_magazine", 15));
        let (_, kind, loose) = on(&locker, BALL);
        assert_eq!(kind, "9mm");
        let most = 50.min(loose + holds);
        assert!(ask(&mut drag, &mut locker, MAGAZINE, "Unload"));
        assert_eq!(on(&locker, MAGAZINE).2, 0);
        assert_eq!(on(&locker, BALL).2, most, "they join the others");
        // An empty one takes any kind, and is called after it.
        assert!(ask(&mut drag, &mut locker, MAGAZINE, "Load 9 mm hollow"));
        let (_, kind, rounds) = on(&locker, MAGAZINE);
        assert_eq!((kind.as_str(), rounds), ("g9_magazine_hollow_point", 15));
        // Another kind does not go on top.
        assert!(!drag_with(
            &mut drag,
            &mut locker,
            tile(Grid::Stash, BALL.0, BALL.1),
            tile(Grid::Stash, MAGAZINE.0, MAGAZINE.1),
            false
        ));
        assert_eq!(on(&locker, MAGAZINE).2, 15);
        // Rounds that are dropped on it go in.
        assert!(ask(&mut drag, &mut locker, MAGAZINE, "Unload"));
        let before = on(&locker, HOLLOW).2;
        assert!(drag_with(
            &mut drag,
            &mut locker,
            tile(Grid::Stash, HOLLOW.0, HOLLOW.1),
            tile(Grid::Stash, MAGAZINE.0, MAGAZINE.1),
            false
        ));
        assert_eq!(on(&locker, MAGAZINE).2, 15);
        assert_eq!(on(&locker, HOLLOW).2, before - 15);
    }

    #[test]
    fn in_a_raid_a_magazine_is_changed_as_slowly_as_in_a_reload() {
        use backup_sim::STEP_RATE;
        use backup_sim::player::Loading;

        let mut locker = with_worn_gun();
        let gun = locker.worn(Slot::FirstWeapon).unwrap();
        let weapon = locker.gun(gun).unwrap().rules().unwrap();
        let Loading::Magazines { out, back_in, .. } = weapon.loading else {
            panic!("the G9 takes magazines");
        };
        let seconds = |steps: u16| f32::from(steps) / STEP_RATE as f32;
        let full = locker.catalogue.new_item("placeholder:g9_magazine");
        let other = locker
            .stash
            .add_anywhere(&full, Grid::Stash, &locker.catalogue);
        let other = other.unwrap();
        let inside = |locker: &Locker| {
            let inside = locker.stash.magazine_in(gun, &locker.catalogue);
            inside.map(|(id, _)| id)
        };
        let own = inside(&locker).unwrap();
        let from = |locker: &Locker, id| {
            let Place::Tiles { x, y, .. } = locker.stash.get(id).unwrap().place else {
                panic!("it is in a gun");
            };
            tile(Grid::Stash, x, y)
        };
        let input = |click| Input {
            click,
            ..Input::default()
        };
        let mut drag = Drag {
            in_raid: true,
            ..Drag::default()
        };
        let begin = |drag: &mut Drag, locker: &mut Locker| {
            let start = from(locker, other);
            assert!(!drag_with(
                drag,
                locker,
                start,
                worn(Slot::FirstWeapon),
                false
            ));
            assert_eq!(inside(locker), Some(own), "not yet");
            let swap = drag.swap.as_mut().unwrap();
            assert!(swap.is_new());
            swap.takes(&[weapon]);
            assert_eq!(drag.selected, Some(gun));
        };
        let wait = |drag: &mut Drag, locker: &mut Locker, time| {
            drag.update(&input(false), &mut locker.stash, &locker.catalogue, time)
        };

        // A click ends it, and everything is where it was.
        begin(&mut drag, &mut locker);
        assert!(!wait(&mut drag, &mut locker, 0.3));
        drag.update(&input(true), &mut locker.stash, &locker.catalogue, 0.1);
        assert!(drag.swap.is_none());
        assert!(!wait(&mut drag, &mut locker, 10.0));
        assert_eq!(inside(&locker), Some(own));

        begin(&mut drag, &mut locker);
        assert!(!wait(&mut drag, &mut locker, seconds(out)));
        let heard = |drag: &mut Drag| drag.swap.as_mut()?.heard().map(|heard| heard.sound);
        assert_eq!(heard(&mut drag), Some("magazine_out"));
        assert_eq!(heard(&mut drag), None, "only once");
        assert!(!wait(&mut drag, &mut locker, seconds(back_in) - 0.05));
        assert_eq!(heard(&mut drag), Some("magazine_in"));
        assert!(wait(&mut drag, &mut locker, 0.06));
        assert_eq!(inside(&locker), Some(other));
        assert!(drag.swap.is_none());

        // What does not touch the magazine is done at once, and so is everything at home.
        let start = from(&locker, own);
        assert!(drag_with(
            &mut drag,
            &mut locker,
            start,
            tile(Grid::Stash, 9, 9),
            false
        ));
        drag.in_raid = false;
        let start = from(&locker, own);
        let to = worn(Slot::FirstWeapon);
        assert!(drag_with(&mut drag, &mut locker, start, to, false));
        assert_eq!(inside(&locker), Some(own));
    }

    #[test]
    fn in_a_raid_they_go_in_one_by_one_until_something_else_is_done() {
        let mut locker = Locker::with_everything().unwrap();
        let mut drag = Drag {
            in_raid: true,
            ..Drag::default()
        };
        let wait = |drag: &mut Drag, locker: &mut Locker, steps| {
            let step = |_| {
                let input = Input::default();
                drag.update(&input, &mut locker.stash, &locker.catalogue, 0.05)
            };
            (0..steps).map(step).filter(|moved| *moved).count()
        };
        assert!(!ask(&mut drag, &mut locker, MAGAZINE, "Unload"));
        assert_eq!(wait(&mut drag, &mut locker, 21), 5, "one in 0.2 s");
        assert_eq!(on(&locker, MAGAZINE).2, 10);
        // A click ends it.
        let away = Input {
            click: true,
            ..Input::default()
        };
        drag.update(&away, &mut locker.stash, &locker.catalogue, 0.05);
        assert!(drag.work.is_none());
        assert_eq!(wait(&mut drag, &mut locker, 40), 0);
        // Filling it takes longer, and ends when it is full.
        assert!(!ask(&mut drag, &mut locker, MAGAZINE, "Load 9 mm ball"));
        assert_eq!(wait(&mut drag, &mut locker, 15), 2, "one in 0.35 s");
        assert_eq!(wait(&mut drag, &mut locker, 200), 3);
        assert!(drag.work.is_none());
        assert_eq!(on(&locker, MAGAZINE).2, 15);
    }

    /// Click on this in the list that is open.
    fn click_on(drag: &mut Drag, locker: &mut Locker, words: &str) -> bool {
        let context = drag.context.clone().unwrap();
        let mut rows = (0..).zip(&context.choices);
        let row = rows.find(|(_, (_, there))| there.contains(words));
        let area = context.row(row.unwrap_or_else(|| panic!("no {words}: {context:?}")).0);
        let click = Input {
            pointer: (area.x + 5.0, area.y + 5.0),
            click: true,
            ..Input::default()
        };
        drag.update(&click, &mut locker.stash, &locker.catalogue, 0.1)
    }

    #[test]
    fn a_mix_is_loaded_with_a_few_clicks() {
        for in_raid in [false, true] {
            let mut locker = Locker::with_everything().unwrap();
            let mut drag = Drag {
                in_raid,
                ..Drag::default()
            };
            let (id, ..) = on(&locker, MAGAZINE);
            let all = locker.catalogue.clone();
            locker.stash.empty(id, u16::MAX, &all).unwrap();
            assert!(!ask(&mut drag, &mut locker, MAGAZINE, "Load a mix"));
            for kind in ["9 mm ball", "9 mm ball", "9 mm hollow point"] {
                assert!(!click_on(&mut drag, &mut locker, kind));
            }
            let begun = click_on(&mut drag, &mut locker, "Load 2 + 1 in turn");
            assert_eq!(begun, !in_raid, "it takes time in a raid");
            for _ in 0..200 {
                drag.update(&Input::default(), &mut locker.stash, &all, 0.05);
            }
            let layers = all.layers(&locker.stash.get(id).unwrap().item);
            let each = [("placeholder:9mm", 2), ("placeholder:9mm_hollow_point", 1)];
            let each = each.map(|(kind, many)| (kind.to_owned(), many));
            assert_eq!(layers, vec![each; 5].concat());
            assert_eq!(drag.deeds.len(), if in_raid { 15 } else { 0 });
        }
    }

    #[test]
    fn a_chamber_is_filled_and_cleared_from_the_list() {
        for in_raid in [false, true] {
            let mut locker = Locker::with_everything().unwrap();
            let mut drag = Drag {
                in_raid,
                ..Drag::default()
            };
            let chamber = |locker: &Locker| {
                let (id, ..) = on(locker, (0, 0));
                locker.stash.get(id).unwrap().item.chamber.clone()
            };
            for (words, then) in [
                ("Chamber 9 mm ball", Some("placeholder:9mm")),
                ("Clear the chamber", None),
            ] {
                let before = chamber(&locker);
                ask(&mut drag, &mut locker, (0, 0), words);
                if in_raid {
                    assert_eq!(chamber(&locker), before, "not at once");
                    for _ in 0..25 {
                        drag.update(
                            &Input::default(),
                            &mut locker.stash,
                            &locker.catalogue,
                            0.05,
                        );
                    }
                    assert!(drag.work.is_none());
                }
                assert_eq!(chamber(&locker).as_deref(), then);
            }
        }
    }

    #[test]
    fn things_are_thrown_away_only_when_asked_twice_and_only_at_home() {
        let mut locker = Locker::with_everything().unwrap();
        let mut drag = Drag::default();
        let gun = (0, 0);
        let (id, kind, _) = on(&locker, gun);
        assert_eq!(kind, "smg9");
        let on_it = locker.stash.fitted(id).count();
        let before = locker.stash.things().count();
        assert!(!ask(&mut drag, &mut locker, gun, "Throw away"));
        assert!(locker.stash.get(id).is_some(), "it asks again");
        let context = drag.context.clone().unwrap();
        let (_, words) = context.choices.last().unwrap();
        assert_eq!(words, "Sure? Gone for good");
        let area = context.row(context.choices.len() - 1);
        let click = Input {
            pointer: (area.x + 5.0, area.y + 5.0),
            click: true,
            ..Input::default()
        };
        assert!(drag.update(&click, &mut locker.stash, &locker.catalogue, 0.1));
        assert!(locker.stash.get(id).is_none());
        assert_ne!(drag.selected, Some(id));
        assert_eq!(locker.stash.things().count(), before - 1 - on_it);

        let mut raid = Drag {
            in_raid: true,
            ..Drag::default()
        };
        let right = Input {
            pointer: tile(Grid::Stash, MAGAZINE.0, MAGAZINE.1),
            context: true,
            ..Input::default()
        };
        raid.update(&right, &mut locker.stash, &locker.catalogue, 0.1);
        let choices = raid.context.unwrap().choices;
        assert!(choices.iter().all(|(choice, _)| *choice != Choice::Discard));
    }

    fn with_worn_gun() -> Locker {
        let locker = Locker::unsaved().unwrap();
        assert!(locker.worn(Slot::FirstWeapon).is_some());
        locker
    }

    #[test]
    fn a_pointer_that_only_lies_there_opens_nothing() {
        let mut locker = with_worn_gun();
        let gun = locker.worn(Slot::FirstWeapon).unwrap();
        let mut drag = Drag::default();
        let mut go = |drag: &mut Drag, context| {
            let input = Input {
                pointer: worn(Slot::FirstWeapon),
                context,
                width: 427.0,
                ..Input::default()
            };
            drag.update(&input, &mut locker.stash, &locker.catalogue, 5.0);
            (drag.details(), drag.context.is_some())
        };
        for _ in 0..3 {
            assert_eq!(go(&mut drag, false), (None, false));
        }
        assert_eq!(go(&mut drag, true), (None, true));
        drag.close();
        drag.unknown.insert(gun);
        assert_eq!(go(&mut drag, true), (None, false), "it is not found yet");
    }

    #[test]
    fn asked_for_details_stay_until_they_are_hidden() {
        let mut locker = Locker::dressed();
        let mut drag = Drag::default();
        let helmet = worn(Slot::Helmet);
        let id = drag
            .under(helmet, &locker.stash, &locker.catalogue)
            .unwrap();
        // Even what cannot be moved can be looked at.
        drag.fixed.insert(id);
        let mut go = |drag: &mut Drag, pointer, context, click| {
            let input = Input {
                pointer,
                context,
                click,
                width: 427.0,
                ..Input::default()
            };
            drag.go_on(&input, &mut locker, 0.1)
        };
        go(&mut drag, helmet, true, false);
        let context = drag.context.clone().unwrap();
        let choices: Vec<_> = context.choices.iter().map(|(choice, _)| choice).collect();
        assert_eq!(choices, [&Choice::Details, &Choice::Inspect]);
        let row = context.row(0);
        let row = (row.x + 5.0, row.y + 5.0);
        assert!(!go(&mut drag, row, false, true));
        assert_eq!(drag.details(), Some(Subject::Thing(id)));
        go(&mut drag, (2.0, 2.0), false, false);
        assert_eq!(
            drag.details(),
            Some(Subject::Thing(id)),
            "wherever the pointer is"
        );
        go(&mut drag, (2.0, 2.0), false, true);
        assert_eq!(drag.details(), Some(Subject::Thing(id)));
        // Something else that is pointed at takes its place.
        let vest = worn(Slot::Vest);
        go(&mut drag, vest, false, false);
        let second = drag.details();
        assert!(second.is_some() && second != Some(Subject::Thing(id)));
        assert!(drag.close() && drag.details().is_none());
        assert!(!drag.close(), "nothing is left but the page");
    }

    #[test]
    fn the_key_shows_and_hides_the_details_and_a_click_on_them_shows_it_large() {
        let mut locker = Locker::dressed();
        let helmet = locker.worn(Slot::Helmet).unwrap();
        let mut drag = Drag::default();
        let mut go = |drag: &mut Drag, pointer, details, click| {
            let input = Input {
                pointer,
                details,
                click,
                width: 427.0,
                ..Input::default()
            };
            drag.go_on(&input, &mut locker, 0.1);
        };
        let on_helmet = worn(Slot::Helmet);
        go(&mut drag, on_helmet, true, false);
        assert_eq!(drag.details(), Some(Subject::Thing(helmet)));
        assert!(drag.has_used_key() && drag.parts.is_none());
        go(&mut drag, on_helmet, true, false);
        assert_eq!((drag.details(), drag.panel()), (None, None));
        go(&mut drag, on_helmet, true, false);
        let panel = drag.panel().unwrap();
        go(&mut drag, (panel.x + 9.0, panel.y + 9.0), false, true);
        assert!(
            drag.inspected
                .is_some_and(|inspected| inspected.id == helmet)
        );
        assert!(
            drag.close() && drag.details().is_some(),
            "it is still there"
        );
    }

    #[test]
    fn while_a_thing_is_looked_at_closely_nothing_else_happens() {
        let mut locker = Locker::dressed();
        let mut drag = Drag::default();
        let mut step = |input: &Input| {
            let input = Input {
                width: 426.0,
                ..*input
            };
            drag.update(&input, &mut locker.stash, &locker.catalogue, 0.1);
            (drag.inspected.is_some(), drag.held.is_some(), drag.asks())
        };
        let pointer = worn(Slot::Helmet);
        let context = true;
        step(&Input {
            pointer,
            context,
            ..Default::default()
        });
        // The second in the list.
        let mut input = Input {
            pointer: (pointer.0 + 20.0, pointer.1 + 18.0),
            click: true,
            holding: true,
            ..Default::default()
        };
        assert_eq!(step(&input), (true, false, true));
        input.click = false;
        input.pointer = tile(Grid::Stash, 0, 0);
        assert_eq!(step(&input), (true, false, true), "it is only turned");
        // Beside it, over its way back.
        (input.click, input.pointer) = (true, (100.0, 38.0));
        assert_eq!(step(&input), (false, false, false));
    }
}
