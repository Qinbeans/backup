//! The gunbench: a gun is put together there out of what the player has and what can be bought, and
//! nothing is changed or paid until it is built. Only the view draws.

mod keys;
mod lists;
mod placing;
mod plan;
mod view;

use std::collections::BTreeSet;

use backup_sim::stash::{Catalogue, Id, Place, Side, Stash};

use placing::{Placing, Rails};
pub use plan::Plan;
use plan::{Design, guns, there};
pub use view::View;

use super::boxes::Area;
use super::input::{Input, Typed};
use super::shop::Heard;
use super::stash::drag::Subject;
use super::stash::panel::small;
use super::stash::parts::list::{From, Row};
use super::stash::parts::{Parts, Wish};
use crate::content::placeholders::looks;
use crate::content::recipes;
use crate::logging::events;
use crate::loot::Deed;
use crate::storage::presets::{MOST, NAME, Preset};
use crate::storage::stash::Locker;
use crate::trade::Deal;

/// What is on the left: the guns, the presets below them, and what it costs.
const LEFT: Area = Area {
    x: 6.0,
    y: 47.0,
    wide: 90.0,
    high: 181.0,
};
const LINE: f32 = 9.0;
/// From its edge to the words.
const INSET: f32 = 4.0;
/// So many guns and presets are seen at once.
const GUNS: usize = 5;
const PRESETS: usize = 7;

/// Something that is clicked there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Spot {
    Gun(usize),
    Preset(usize),
    Save,
    Rename,
    Delete,
    Build,
}

/// What somebody does at it.
#[derive(Debug, Default)]
pub struct Gunbench {
    /// The gun that is on it, if the player has it.
    gun: Option<Id>,
    design: Option<Design>,
    parts: Option<Parts>,
    /// How everything would be, to look at, and what it really takes.
    draft: Option<Plan>,
    plan: Option<Plan>,
    /// What those were made from.
    known: Option<(Locker, Design)>,
    /// The preset that was chosen last, and the first gun and preset that are seen.
    preset: Option<usize>,
    tops: (usize, usize),
    /// The name that is being typed for that preset.
    typed: Option<String>,
    /// Whether that is still the name that it had: the first letter begins a new one.
    is_old: bool,
    /// What of the preset there is no such thing of any more.
    lost: Vec<String>,
    /// What the arrows are on.
    on: Option<Spot>,
    /// How far the list of what it takes is moved.
    scrolled: usize,
    /// What is pointed at in the list of a place, and everything with it on the gun.
    tried: Option<(Subject, Option<Stash>)>,
    /// Delete was chosen once.
    deletes: bool,
    says: Option<&'static str>,
    /// The rails of the gun as it would be, and the one that the wheel was last turned at.
    rails: Rails,
    near: Option<Side>,
    /// A click on a mark brought the eye to its rail, so that one step back is away from it.
    is_brought: bool,
    /// Parts are moved along a rail.
    placing: Option<Placing>,
    /// The place of a part that was just tried with the mouse still down, and where that went down.
    grabs: Option<((f32, f32), u8)>,
}

impl Gunbench {
    /// Somebody comes to it: with what they wear on it, or else any gun.
    pub fn open(locker: &Locker) -> Self {
        let mut bench = Self::default();
        if let Some((gun, _)) = guns(locker).first() {
            bench.put_on(*gun, locker);
        }
        bench
    }

    /// Whether letters are for a name now.
    pub fn is_typing(&self) -> bool {
        self.typed.is_some()
    }

    /// What the next click there is for: to delete or to build something, or neither.
    pub fn asks(&self) -> (bool, bool) {
        let parts = self.parts.as_ref();
        let is_choosing = parts.is_some_and(|parts| parts.chosen_place().is_some());
        (self.deletes, is_choosing)
    }

    /// One step back. Returns whether there was one.
    pub fn back(&mut self) -> bool {
        if self.placing.is_some() {
            self.stop_placing();
            return true;
        }
        self.go_back();
        let parts = self.parts.as_mut();
        parts.is_some_and(|parts| parts.chosen_place().is_some() && parts.back())
    }

    fn put_on(&mut self, gun: Id, locker: &Locker) {
        (self.gun, self.design) = (Some(gun), plan::design(locker, gun));
        (self.preset, self.parts) = (None, None);
        self.lost.clear();
    }

    /// Put what was saved on the bench: the gun that is there already, or else one that the player
    /// has, or a new one.
    fn apply(&mut self, preset: usize, locker: &Locker) {
        let Some(saved) = locker.presets.get(preset) else {
            return;
        };
        let is_it = |id: &Id| {
            let gun = locker.stash.get(*id);
            gun.is_some_and(|gun| gun.item.kind == saved.gun)
        };
        let mut others = guns(locker).into_iter().map(|(id, _)| id);
        self.gun = self.gun.filter(is_it).or_else(|| others.find(is_it));
        let (design, lost) = Design::of(saved, &locker.catalogue);
        (self.design, self.lost) = (Some(design), lost);
        (self.preset, self.parts) = (Some(preset), None);
    }

    /// Work out what it takes, if anything changed.
    fn look(&mut self, locker: &Locker, width: f32) {
        let kind = |gun| Some(&locker.stash.get(gun)?.item.kind);
        let is_wanted = |kind: &String| {
            self.design
                .as_ref()
                .is_some_and(|design| design.gun == *kind)
        };
        // It may have gone, or be another one, if things are not as they were thought to be.
        let is_there = self.gun.is_none_or(|gun| kind(gun).is_some_and(is_wanted));
        if self.design.is_none() || !is_there {
            *self = Self::open(locker);
        }
        let Some(design) = &mut self.design else {
            return;
        };
        let is_known = |(before, of): &(Locker, Design)| {
            let is_same = before.stash == locker.stash && before.money == locker.money;
            is_same && before.charisma == locker.charisma && *of == *design
        };
        if !self.known.as_ref().is_some_and(is_known) {
            let draft = Plan::draft(locker, self.gun, design);
            // What is new goes somewhere by itself, and stays there from then on.
            design.settle(&draft);
            let mut plan = Plan::of(locker, self.gun, design);
            let lost = self.lost.iter();
            let lost = lost.map(|name| format!("{name}: does not exist any more"));
            plan.problems.splice(0..0, lost);
            (self.draft, self.plan) = (Some(draft), Some(plan));
            self.known = Some((locker.clone(), design.clone()));
            (self.scrolled, self.tried) = (0, None);
            self.rails = self.draft.as_ref().map_or_else(Rails::default, rails);
            if let Some(placing) = &mut self.placing {
                placing.forget();
            }
        }
        let Some(draft) = &self.draft else { return };
        let Some(gun) = draft.gun else {
            self.parts = None;
            return;
        };
        if self.parts.as_ref().is_none_or(|parts| parts.gun != gun) {
            let beside = LEFT.x + LEFT.wide;
            self.parts = Some(Parts::on_the_bench(gun, beside, width));
            (self.placing, self.near, self.is_brought) = (None, None, false);
        }
        if let Some(parts) = &mut self.parts {
            parts.mark_on(&draft.after, &self.rails);
            let (gun, design) = (self.gun, &*design);
            parts.look_with(&draft.after, |at| rows(locker, gun, design, draft, at));
        }
    }

    /// Whatever is done at it in a frame. `may` is why nothing can be bought now, if so. Returns
    /// what was built, and what is heard.
    pub fn update(
        &mut self,
        (input, typed): (&Input, &Typed),
        locker: &mut Locker,
        may: Result<(), &'static str>,
        delta: f32,
    ) -> (Option<Deal>, Option<Heard>) {
        self.look(locker, input.width);
        if self.is_typing() {
            self.write(typed, input, locker);
            return (None, None);
        }
        if input.click || input.choose {
            self.says = None;
        }
        if input.click {
            self.on = None;
        }
        let clicked = self.spots(locker).into_iter();
        let mut clicked = clicked.filter(|(_, area)| input.click && area.holds(input.pointer));
        if let Some((spot, _)) = clicked.next() {
            let done = self.click(spot, locker, may);
            self.look(locker, input.width);
            return done;
        }
        if LEFT.holds(input.pointer) && input.wheel != 0.0 {
            self.wheel(input, locker);
        }
        if self.placing.is_some() {
            self.place(input, locker, delta);
            return (None, None);
        }
        self.scroll(input);
        if let Some(spot) = self.walk(input, locker) {
            let done = self.click(spot, locker, may);
            self.look(locker, input.width);
            return done;
        }
        self.drag_on(input);
        if self.placing.is_some() || self.begin(input) {
            return (None, None);
        }
        let may_pull = self.offers().is_some();
        let (Some(parts), Some(draft)) = (&mut self.parts, &self.draft) else {
            return (None, None);
        };
        let before = parts.chosen_place();
        let wish = parts.update(input, delta);
        let chosen = parts
            .chosen_place()
            .filter(|at| input.click && before != Some(*at));
        let told = parts.row_at(input.pointer).or(parts.chosen_subject());
        parts.tell(told, input.pointer, delta);
        let told = parts.told();
        let wanted = match &wish {
            Wish::Want(at, kind) => Some((*at, kind.clone())),
            // Something is taken off.
            Wish::Do(Deed::Across(id)) => match draft.after.stash.get(*id).map(|on| on.place) {
                Some(Place::Fitted { at, .. }) => Some((at, None)),
                _ => None,
            },
            _ => None,
        };
        let pulled = match wish {
            Wish::Pull(id) if may_pull => draft.after.stash.get(id).map(|on| on.place),
            _ => None,
        };
        if let Some(Place::Fitted { at, .. }) = pulled {
            self.take(at, Some(input.pointer));
        } else if let Some((at, kind)) = wanted {
            parts.tried();
            self.try_out(at, kind.as_deref(), locker);
            self.look(locker, input.width);
            self.grabs = (kind.is_some() && input.click).then_some((input.pointer, at));
        } else {
            self.try_on(told, locker);
        }
        if let Some(at) = chosen {
            self.bring_to(at);
        }
        (None, None)
    }

    /// Work out how everything would be with what is pointed at in the list on the gun, and with what
    /// goes on or comes off for that.
    fn try_on(&mut self, told: Option<Subject>, locker: &Locker) {
        if told == self.tried.as_ref().map(|(subject, _)| *subject) {
            return;
        }
        let with = |subject| {
            let (parts, draft) = (self.parts.as_ref()?, self.draft.as_ref()?);
            let kind = match subject {
                Subject::Thing(id) => {
                    let thing = draft.after.stash.get(id)?;
                    let is_loose = matches!(thing.place, Place::Tiles { .. });
                    is_loose.then_some(thing.item.kind.as_str())?
                }
                Subject::New(kind) => kind,
                Subject::Place(..) => return None,
            };
            let design = self.design.as_ref()?;
            let at = parts.chosen_place()?;
            let there = there(locker, self.gun, &design.gun);
            let with = design.with(at, Some(kind), &there)?;
            Some(Plan::draft(locker, self.gun, &with).after.stash)
        };
        self.tried = told.map(|subject| (subject, with(subject)));
    }

    /// Have something at a place, with all that it needs and without what is in its way.
    fn try_out(&mut self, at: u8, kind: Option<&str>, locker: &Locker) {
        let Some(design) = &self.design else { return };
        let there = there(locker, self.gun, &design.gun);
        if let Some(design) = design.with(at, kind, &there) {
            (self.design, self.preset) = (Some(design), None);
            self.lost.clear();
        }
    }

    fn click(
        &mut self,
        spot: Spot,
        locker: &mut Locker,
        may: Result<(), &'static str>,
    ) -> (Option<Deal>, Option<Heard>) {
        let deletes = std::mem::take(&mut self.deletes);
        match (spot, self.preset) {
            (Spot::Gun(i), _) => {
                if let Some((gun, _)) = guns(locker).get(i) {
                    self.put_on(*gun, locker);
                }
            }
            (Spot::Preset(i), _) => self.apply(i, locker),
            (Spot::Save, _) => self.save(locker),
            (Spot::Rename, Some(i)) => {
                self.typed = locker.presets.get(i).map(|preset| preset.name.clone());
                self.is_old = true;
            }
            (Spot::Delete, Some(i)) if deletes && i < locker.presets.len() => {
                locker.presets.remove(i);
                self.preset = None;
                let last = locker.presets.len().saturating_sub(PRESETS);
                self.tops.1 = self.tops.1.min(last);
                locker.save();
            }
            (Spot::Delete, _) => self.deletes = true,
            (Spot::Rename, None) => {}
            (Spot::Build, _) => return self.build(locker, may),
        }
        (None, None)
    }

    /// The first click shows what is used and bought, and only the next one does it.
    fn build(
        &mut self,
        locker: &mut Locker,
        may: Result<(), &'static str>,
    ) -> (Option<Deal>, Option<Heard>) {
        if self.placing.is_some() {
            self.stop_placing();
            return (None, None);
        }
        if let Some(parts) = self.parts.as_mut().filter(|p| p.chosen_place().is_some()) {
            parts.choose(None);
            return (None, None);
        }
        if !recipes::has_gunbench(&locker.made) {
            self.says = Some("Make the gunbench first");
            return (None, Some(Heard::Refusal));
        }
        if let Err(why) = may {
            self.says = Some(why);
            return (None, Some(Heard::Refusal));
        }
        let Some(plan) = self.plan.clone() else {
            return (None, None);
        };
        let gun = plan.gun;
        let Some(deal) = plan.build(locker) else {
            return (None, Some(Heard::Refusal));
        };
        self.gun = gun;
        self.design = gun.and_then(|gun| plan::design(locker, gun));
        self.says = Some("Built");
        (Some(deal), Some(Heard::Deal))
    }

    /// Keep what is on the bench, and ask for a name.
    fn save(&mut self, locker: &mut Locker) {
        let Some(design) = &self.design else { return };
        if locker.presets.len() >= MOST {
            self.says = Some("No more presets");
            return;
        }
        let gun = looks(&design.gun).name;
        let names = (1..=MOST).map(|i| {
            // The number is what tells them apart.
            let mut gun = gun.to_owned();
            while !has_room(&format!("{gun} {i}")) && gun.pop().is_some() {}
            format!("{} {i}", gun.trim_end())
        });
        let is_free = |name: &String| locker.presets.iter().all(|one| one.name != *name);
        let name = { names }.find(is_free).unwrap_or_default();
        locker
            .presets
            .push(design.preset(name.clone(), &locker.catalogue));
        locker.save();
        let last = locker.presets.len() - 1;
        self.preset = Some(last);
        self.tops.1 = (last + 1).saturating_sub(PRESETS);
        (self.typed, self.is_old) = (Some(name), true);
    }

    /// A name is typed. It stays as it was if nothing is left of it.
    fn write(&mut self, typed: &Typed, input: &Input, locker: &mut Locker) {
        let Some(name) = &mut self.typed else { return };
        if typed.erase {
            name.pop();
            self.is_old = false;
        }
        let letters = typed.letters.iter().filter(|one| !one.is_control());
        for letter in letters {
            if std::mem::take(&mut self.is_old) {
                name.clear();
            }
            name.push(*letter);
            if !has_room(name) {
                name.pop();
            }
        }
        if !(typed.enter || input.back || input.click) {
            return;
        }
        let name = self.typed.take().unwrap_or_default().trim().to_owned();
        let preset = self.preset.and_then(|i| locker.presets.get_mut(i));
        if let Some(preset) = preset.filter(|_| !input.back && !name.is_empty()) {
            preset.name = name;
            locker.save();
        }
    }

    fn wheel(&mut self, input: &Input, locker: &Locker) {
        let by = -input.wheel.signum() as i32;
        let turned = |top: usize, all: usize, seen: usize| {
            (top as i32 + by).clamp(0, all.saturating_sub(seen) as i32) as usize
        };
        if input.pointer.1 < LEFT.y + LINE * (GUNS + 1) as f32 {
            self.tops.0 = turned(self.tops.0, guns(locker).len(), GUNS);
        } else {
            self.tops.1 = turned(self.tops.1, locker.presets.len(), PRESETS);
        }
    }

    /// Where everything on the left is that can be clicked.
    fn spots(&self, locker: &Locker) -> Vec<(Spot, Area)> {
        let line = |down: usize| Area {
            y: LEFT.y + LINE * down as f32,
            high: LINE,
            ..LEFT
        };
        let mut spots = Vec::new();
        for down in 0..GUNS.min(guns(locker).len()) {
            spots.push((Spot::Gun(self.tops.0 + down), line(down + 1)));
        }
        let mut below = GUNS + 2;
        for down in 0..PRESETS.min(locker.presets.len()) {
            spots.push((Spot::Preset(self.tops.1 + down), line(below + down)));
        }
        below += PRESETS;
        if self.design.is_some() {
            spots.push((Spot::Save, line(below)));
        }
        if self.preset.is_some() {
            let half = Area {
                wide: LEFT.wide / 2.0,
                ..line(below + 1)
            };
            let right = Area {
                x: half.x + half.wide,
                ..half
            };
            spots.push((Spot::Rename, half));
            spots.push((Spot::Delete, right));
        }
        let foot = LEFT.y + LEFT.high;
        let build = Area {
            y: foot - 15.0,
            high: 13.0,
            x: LEFT.x + 2.0,
            wide: LEFT.wide - 4.0,
        };
        spots.push((Spot::Build, build));
        spots
    }
}

/// Where the rails are on the gun of a plan.
fn rails(draft: &Plan) -> Rails {
    let found = draft.gun.map(|gun| Rails::of(&draft.after, gun));
    found
        .unwrap_or_else(|| Ok(Rails::default()))
        .unwrap_or_else(|error| {
            let error = format!("{error:#}");
            tracing::warn!(event = events::DETAILS_MISSING, error);
            Rails::default()
        })
}

/// What can be at a place now, with what is there first. What is locked or on other guns is not
/// among it.
fn rows(locker: &Locker, gun: Option<Id>, design: &Design, draft: &Plan, at: u8) -> Vec<Row> {
    let (all, stash) = (&locker.catalogue, &draft.after.stash);
    let mut rows = Vec::new();
    let Some(on) = draft.gun else { return rows };
    let now = stash.fitted(on).find(|(place, ..)| *place == at);
    if let Some((_, id, packed)) = now {
        rows.push(Row {
            kind: packed.item.kind.clone(),
            name: looks(&packed.item.kind).name.into(),
            from: From::There(id),
            many: 1,
            why: None,
            also: None,
        });
    }
    let there = there(locker, gun, &design.gun);
    let mounts = there.kind(&there.new_item(&design.gun));
    let mount = mounts.and_then(|kind| kind.mounts.get(usize::from(at)));
    let (mut yours, mut sold) = (Vec::new(), Vec::new());
    for kind in mount.iter().flat_map(|mount| &mount.takes) {
        if design.on.get(&at) == Some(kind) {
            continue;
        }
        let Some(with) = design.with(at, Some(kind), &there) else {
            continue;
        };
        let also = also(all, design, &with, at);
        let name = looks(kind).name;
        // One of these that is on nothing, in the copy, as what came off lies there too.
        let own: BTreeSet<Id> = stash
            .things()
            .filter(|(_, packed)| {
                packed.item.kind == *kind && matches!(packed.place, Place::Tiles { .. })
            })
            .map(|(id, _)| id)
            .collect();
        let row = |from, many| Row {
            kind: kind.clone(),
            name: name.into(),
            from,
            many,
            why: None,
            also: also.clone(),
        };
        if let Some(id) = own.first() {
            yours.push(row(From::Yours(*id, None), own.len()));
        } else if let Some(bought) = crate::trade::cheapest(kind, locker) {
            let trader = crate::content::traders::all().iter();
            let mut trader = trader.filter(|one| one.id == bought.trader);
            let known = all.kind(&all.new_item(kind)).and(kind_of(kind));
            if let Some((trader, known)) = trader.next().zip(known) {
                let from = From::Trader(trader.call_sign, bought.price, known);
                sold.push((bought.price, row(from, 1)));
            }
        }
    }
    yours.sort_by(|a, b| a.name.cmp(&b.name));
    sold.sort_by_key(|(price, _)| *price);
    rows.extend(yours);
    rows.extend(sold.into_iter().map(|(_, row)| row));
    rows
}

/// The name of a kind for as long as the game runs.
fn kind_of(kind: &str) -> Option<&'static str> {
    crate::content::placeholders::kind(kind.trim_start_matches("placeholder:")).ok()
}

/// What goes on and comes off together with a part.
fn also(all: &Catalogue, now: &Design, then: &Design, at: u8) -> Option<String> {
    let places = now.on.keys().chain(then.on.keys());
    let places: BTreeSet<u8> = places.copied().filter(|place| *place != at).collect();
    let (mut on, mut off) = (Vec::new(), Vec::new());
    let mut is_reloaded = false;
    for place in places {
        let (before, after) = (now.on.get(&place), then.on.get(&place));
        if before == after {
            continue;
        }
        let same = before.zip(after);
        if same.is_some_and(|(one, other)| plan::is_same(all, one, other)) {
            is_reloaded = true;
            continue;
        }
        on.extend(after.map(|kind| looks(kind).name));
        off.extend(before.map(|kind| looks(kind).name));
    }
    if is_reloaded {
        on.push("other rounds");
    }
    match (on.join(", "), off.join(", ")) {
        (on, off) if on.is_empty() && off.is_empty() => None,
        (on, off) if off.is_empty() => Some(format!("Adds {on}")),
        (on, off) if on.is_empty() => Some(format!("Takes off {off}")),
        (on, off) => Some(format!("Adds {on}. Takes off {off}")),
    }
}

/// Whether a name can be seen as a whole, with the mark behind it while it is typed.
fn has_room(name: &str) -> bool {
    let room = LEFT.wide - 2.0 * INSET;
    name.chars().count() <= NAME && small::width(&format!("{name}_")) <= room
}

/// How a preset is told apart from others of its name.
fn gun_of(preset: &Preset) -> &'static str {
    looks(&preset.gun).name
}

#[cfg(test)]
mod tests;
