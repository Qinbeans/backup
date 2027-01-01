//! What it takes to have a gun as it is wanted: what the player has loose, what is bought, what
//! comes off, and why it cannot be. Nothing is done here but on a copy.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use backup_sim::stash::{Catalogue, Fitted, Grid, Id, Packed, Place, Refusal, Source};

use crate::content::placeholders::{self, MAGAZINE, looks};
use crate::content::traders::MONEY;
use crate::storage::presets::Preset;
use crate::storage::stash::Locker;
use crate::trade::{Bought, Deal, buy, cheapest};

/// The copy on the bench has so many more rows of tiles, so that whatever is taken off there can be
/// tried again.
const SPARE: u8 = 40;

/// A gun as it is wanted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Design {
    /// Its kind.
    pub gun: String,
    pub on: Fitted,
    /// In which slot of its rail a part is, by the number of its place. Without that it is where it goes
    /// by itself.
    pub slots: BTreeMap<u8, u8>,
}

/// Where a part comes from that is not on the gun yet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub name: String,
    /// What it costs, if it is bought.
    pub price: Option<u32>,
}

/// What would be done.
#[derive(Clone, Debug)]
pub struct Plan {
    /// Everything that the player has then.
    pub after: Locker,
    /// The gun in it. None if there is none and none can be bought.
    pub gun: Option<Id>,
    pub lines: Vec<Line>,
    /// What goes to the stash.
    pub off: Vec<String>,
    /// What stays on the gun, in another slot of its rail.
    pub slid: Vec<String>,
    pub total: u32,
    buys: Vec<Bought>,
    /// Why it cannot be done now. Then nothing is.
    pub problems: Vec<String>,
}

/// Which magazine this is. A preset only knows that, and there may be no kind of that name.
fn magazine<'a>(all: &'a Catalogue, kind: &'a str) -> Option<&'a str> {
    let is_known = all.kind(&all.new_item(kind)).is_some();
    let unknown = || all.one_of_family(kind).map(|_| kind).filter(|_| !is_known);
    all.family(kind).or_else(unknown)
}

/// Whether they are the same but for the rounds in them.
pub fn is_same(all: &Catalogue, one: &str, other: &str) -> bool {
    let of = magazine(all, one);
    one == other || (of.is_some() && of == magazine(all, other))
}

/// The name of a kind, or of the magazine that it is.
fn name(all: &Catalogue, kind: &str) -> String {
    // Some magazines are only known by what is in them.
    let known = [Some(kind), all.family(kind), all.one_of_family(kind)];
    let known = known.into_iter().flatten().map(|kind| looks(kind).name);
    let known = { known }.find(|name| *name != "?").unwrap_or("?");
    // What is not in the pack any more is still called something.
    match known {
        "?" => {
            let name = kind.split_once(':').map_or(kind, |(_, name)| name);
            name.replace('_', " ")
        }
        known => known.into(),
    }
}

/// How a gun of the player's is now.
pub fn design(locker: &Locker, gun: Id) -> Option<Design> {
    let on = locker.stash.fitted(gun);
    Some(Design {
        gun: locker.stash.get(gun)?.item.kind.clone(),
        on: on.map(|(at, _, on)| (at, on.item.kind.clone())).collect(),
        slots: clamped(locker, gun)
            .map(|(at, _, slot)| (at, slot))
            .collect(),
    })
}

/// Everything that is clamped to a rail of a gun: its place, itself and its slot.
fn clamped(locker: &Locker, gun: Id) -> impl Iterator<Item = (u8, Id, u8)> {
    let (stash, all) = (&locker.stash, &locker.catalogue);
    let on = stash.fitted(gun);
    on.filter(|(_, id, _)| stash.is_seated(*id, all))
        .filter_map(|(at, id, on)| Some((at, id, on.item.slot?)))
}

impl Design {
    /// To build it again.
    pub fn preset(&self, name: String, all: &Catalogue) -> Preset {
        let mounts = all.kind(&all.new_item(&self.gun));
        let mounts = mounts.map_or(&[][..], |kind| &kind.mounts);
        let parts = self.on.iter().filter_map(|(at, kind)| {
            let place = &mounts.get(usize::from(*at))?.name;
            let kind = all.family(kind).unwrap_or(kind);
            Some((place.clone(), kind.to_owned()))
        });
        let slots = self.slots.iter().filter_map(|(at, slot)| {
            let place = &mounts.get(usize::from(*at))?.name;
            self.on.get(at).map(|_| (place.clone(), *slot))
        });
        Preset {
            name,
            gun: self.gun.clone(),
            parts: parts.collect(),
            slots: slots.collect(),
        }
    }

    /// What was saved, and what of it there is no place for or no such thing any more.
    pub fn of(preset: &Preset, all: &Catalogue) -> (Self, Vec<String>) {
        let mounts = all.kind(&all.new_item(&preset.gun));
        let mounts = mounts.map_or(&[][..], |kind| &kind.mounts);
        let (mut on, mut lost) = (Fitted::new(), Vec::new());
        let mut slots = BTreeMap::new();
        for (place, kind) in &preset.parts {
            let mut places = (0..).zip(mounts);
            let there = places.find(|(_, mount)| mount.name == *place && takes(all, mount, kind));
            match there {
                Some((at, _)) => {
                    on.insert(at, kind.clone());
                    slots.extend(preset.slots.get(place).map(|slot| (at, *slot)));
                }
                None => lost.push(name(all, kind)),
            }
        }
        let gun = preset.gun.clone();
        let mut design = Self { gun, on, slots };
        design.load(all);
        (design, lost)
    }

    /// Have the magazine loaded with something that this gun fires, as far as it is only known which
    /// magazine it is.
    fn load(&mut self, all: &Catalogue) {
        let gun = all.kind(&all.new_item(&self.gun));
        let Some(gun) = gun else { return };
        for (at, mount) in (0..).zip(&gun.mounts) {
            let Some(kind) = self.on.get(&at).filter(|_| mount.name == MAGAZINE) else {
                continue;
            };
            let suits = |kind: &str| all.suits_with(&self.gun, &self.on, &all.new_item(kind));
            if mount.takes(kind) && suits(kind) {
                continue;
            }
            let mut others = mount.takes.iter();
            let other = others.find(|other| is_same(all, other, kind) && suits(other));
            if let Some(other) = other.cloned() {
                self.on.insert(at, other);
            }
        }
    }

    /// Know the slots that everything got on the gun of a plan for this.
    pub fn settle(&mut self, plan: &Plan) {
        let now = plan.gun.and_then(|gun| design(&plan.after, gun));
        let Some(now) = now else { return };
        let same = now.slots.into_iter();
        let same = same.filter(|(at, _)| now.on.get(at) == self.on.get(at));
        self.slots.extend(same);
    }

    /// The same with something else at a place, or nothing. `there` is what can be had. None if it
    /// cannot go there.
    pub fn with(&self, at: u8, part: Option<&str>, there: &Catalogue) -> Option<Self> {
        let on = match part {
            Some(part) => there.with_part(&self.gun, &self.on, at, part)?,
            None => there.without_part(&self.gun, &self.on, at),
        };
        // What is new goes where it goes by itself, and all else stays in its slot.
        let stays = self.slots.iter();
        let stays = stays.filter(|(at, _)| on.contains_key(at) && on.get(at) == self.on.get(at));
        let slots = stays.map(|(at, slot)| (*at, *slot)).collect();
        let gun = self.gun.clone();
        let mut design = Self { gun, on, slots };
        // With another calibre the same magazine is loaded with other rounds.
        let mounts = &there.kind(&there.new_item(&self.gun))?.mounts;
        let magazine = (0..).zip(mounts).find(|(_, m)| m.name == MAGAZINE);
        if let Some((place, mount)) = magazine.filter(|(place, _)| *place != at)
            && let Some(before) = self.on.get(&place)
            && !design.on.contains_key(&place)
        {
            let same = mount.takes.iter().filter(|k| is_same(there, k, before));
            let mut same = same.filter_map(|kind| {
                let on = there.with_part(&design.gun, &design.on, place, kind)?;
                // Only if nothing else changes for it.
                (on.len() == design.on.len() + 1).then_some(on)
            });
            if let Some(on) = same.next() {
                design.on = on;
            }
        }
        Some(design)
    }
}

fn takes(all: &Catalogue, mount: &backup_sim::stash::Mount, kind: &str) -> bool {
    let mut takes = mount.takes.iter();
    takes.any(|one| is_same(all, one, kind))
}

/// What the player has of a kind that is on nothing. Of magazines the fullest comes first, whatever is
/// in it, as long as this gun fires that.
fn loose(locker: &Locker, design: &Design, kind: &str, used: &BTreeSet<Id>) -> Option<Id> {
    let all = &locker.catalogue;
    let things = locker.stash.things().filter(|(id, packed)| {
        let is_loose = matches!(packed.place, Place::Tiles { .. });
        let item = &packed.item;
        is_loose
            && !used.contains(id)
            && !locker.unknown.contains(id)
            && is_same(all, &item.kind, kind)
            && all.suits_with(&design.gun, &design.on, item)
    });
    let best = things.min_by_key(|(id, packed)| {
        let is_home = matches!(packed.place, Place::Tiles { grid, .. } if grid == Grid::Stash);
        let full = all.most(&packed.item).map_or(0, |_| packed.item.count);
        (Reverse(full), !is_home, *id)
    });
    best.map(|(id, _)| id)
}

/// Where a part can be bought now for the least. A magazine comes with whatever is sold in it that
/// the gun fires.
fn offer(locker: &Locker, design: &Design, at: u8, kind: &str) -> Option<Bought> {
    let all = &locker.catalogue;
    if magazine(all, kind).is_none() {
        return cheapest(kind, locker);
    }
    let gun = all.kind(&all.new_item(&design.gun))?;
    let same = gun.mounts.get(usize::from(at))?.takes.iter();
    let same = same.filter(|other| {
        is_same(all, other, kind) && all.suits_with(&design.gun, &design.on, &all.new_item(other))
    });
    // The rounds that were chosen, if those are sold.
    let own = same.clone().any(|other| other == kind);
    let own = own.then(|| cheapest(kind, locker)).flatten();
    own.or_else(|| {
        let offers = same.filter_map(|other| cheapest(other, locker));
        offers.min_by_key(|bought| bought.price)
    })
}

/// The things that can be on a gun of this kind now: what is on it, what the player has loose, and
/// what can be bought. All else is not even shown.
pub fn there(locker: &Locker, gun: Option<Id>, kind: &str) -> Catalogue {
    let all = &locker.catalogue;
    let mut own: BTreeSet<&str> = BTreeSet::new();
    for (_, packed) in locker.stash.things() {
        let is_had = match packed.place {
            Place::Tiles { .. } => true,
            Place::Fitted { to, .. } => Some(to) == gun,
            Place::Worn(_) => false,
        };
        if is_had {
            own.insert(&packed.item.kind);
        }
    }
    all.with_only(kind, |part| {
        own.contains(part) || cheapest(part, locker).is_some()
    })
}

impl Plan {
    /// The same, with room for everything and whatever it costs, to look at.
    pub fn draft(locker: &Locker, gun: Option<Id>, design: &Design) -> Self {
        let mut roomy = locker.to_try();
        roomy.stash.grow(locker.rows().saturating_add(SPARE));
        Self::of(&roomy, gun, design)
    }

    /// For a gun of the player's, or a new one.
    pub fn of(locker: &Locker, gun: Option<Id>, design: &Design) -> Self {
        let mut plan = Self {
            after: locker.to_try(),
            gun,
            lines: Vec::new(),
            off: Vec::new(),
            slid: Vec::new(),
            total: 0,
            buys: Vec::new(),
            problems: Vec::new(),
        };
        plan.after.money = u32::MAX;
        if gun.is_none() {
            plan.buy_gun(&design.gun);
        }
        let Some(gun) = plan.gun else { return plan };
        let all = &locker.catalogue;
        let (mut parts, mut used) = (Vec::new(), BTreeSet::new());
        let before = plan.after.clone();
        let stays = |at: u8, kind: &str| {
            let there = before.stash.fitted(gun).find(|(place, ..)| *place == at);
            let there = there.filter(|(.., on)| {
                is_same(all, &on.item.kind, kind)
                    && all.suits_with(&design.gun, &design.on, &on.item)
            });
            there.map(|(_, id, _)| id)
        };
        // What cannot be had is told, and what needs it goes with it.
        let mut had = design.clone();
        for (at, kind) in &design.on {
            let is_had = stays(*at, kind).is_some()
                || loose(&before, design, kind, &used).is_some()
                || offer(locker, design, *at, kind).is_some();
            if !is_had {
                let name = name(all, kind);
                plan.problems.push(format!("{name}: not sold now"));
                had.on = all.without_part(&had.gun, &had.on, *at);
            }
        }
        for (at, kind) in &had.on {
            if let Some(id) = stays(*at, kind) {
                parts.push((*at, Source::Own(id)));
            } else if let Some(id) = loose(&before, design, kind, &used) {
                used.insert(id);
                parts.push((*at, Source::Own(id)));
                plan.lines.push(Line {
                    name: name(all, kind),
                    price: None,
                });
            } else if let Some(bought) = offer(locker, design, *at, kind) {
                parts.push((*at, Source::New(all.new_item(&bought.kind))));
                plan.buys(bought, all);
            } else {
                let name = name(all, kind);
                plan.problems.push(format!("{name}: not sold now"));
            }
        }
        plan.fit(gun, parts, (design, locker));
        plan.after.money = locker.money.saturating_sub(plan.total);
        if plan.total > locker.money {
            let short = plan.total - locker.money;
            plan.problems.push(format!("You are {short} {MONEY} short"));
        }
        plan
    }

    fn buys(&mut self, bought: Bought, all: &Catalogue) {
        self.total = self.total.saturating_add(bought.price);
        self.lines.push(Line {
            name: name(all, &bought.kind),
            price: Some(bought.price),
        });
        self.buys.push(bought);
    }

    fn buy_gun(&mut self, kind: &str) {
        let all = self.after.catalogue.clone();
        let Some(bought) = cheapest(kind, &self.after) else {
            let name = name(&all, kind);
            return self.problems.push(format!("{name}: not sold now"));
        };
        let next = self.after.stash.next();
        if buy(&mut self.after, &bought.trader, kind, bought.price).is_err() {
            return self
                .problems
                .push("No room in the stash for the gun".into());
        }
        let is_new = |(id, packed): &(Id, &Packed)| *id >= next && packed.item.kind == kind;
        self.gun = self.after.stash.things().find(is_new).map(|(id, _)| id);
        self.buys(bought, &all);
    }

    fn fit(&mut self, gun: Id, parts: Vec<(u8, Source)>, (design, locker): (&Design, &Locker)) {
        let all = &locker.catalogue;
        let names = |ids: &[Id], from: &Locker| {
            let things = ids.iter().filter_map(|id| from.stash.get(*id));
            things.map(|on| name(all, &on.item.kind)).collect()
        };
        let before = self.after.clone();
        match self.after.stash.rebuild(gun, parts, all) {
            Ok(off) => {
                self.off = names(&off, &before);
                self.slide(gun, design, all);
                let was: BTreeMap<Id, u8> =
                    clamped(&before, gun).map(|(_, id, at)| (id, at)).collect();
                let slid = clamped(&self.after, gun)
                    .filter(|(_, id, slot)| was.get(id).is_some_and(|was| was != slot));
                let slid: Vec<Id> = slid.map(|(_, id, _)| id).collect();
                self.slid = names(&slid, &before);
            }
            Err(why) => {
                self.problems.push(match why {
                    Refusal::NoRoom => "No room in the stash for what comes off".into(),
                    Refusal::NoSlot => "No room for all of it on one rail".into(),
                    Refusal::TooLong => "The gun is too long for where it lies".into(),
                    // Something is missing, and that is said already.
                    _ if !self.problems.is_empty() => return,
                    _ => "The parts do not go together".into(),
                });
            }
        }
    }

    /// Have everything in the slots that are wanted, or as near to them as there is room.
    fn slide(&mut self, gun: Id, design: &Design, all: &Catalogue) {
        let mounts = all.kind(&all.new_item(&design.gun));
        let mounts = mounts.map_or(&[][..], |kind| &kind.mounts);
        let on = clamped(&self.after, gun);
        let wanted = on.filter_map(|(at, ..)| {
            let name = mounts.get(usize::from(at))?.name.as_str();
            Some((name, *design.slots.get(&at)?))
        });
        let wanted: Vec<(&str, u8)> = wanted.collect();
        if !wanted.is_empty() {
            // If there is no room for that at all, it stays as it was put on, which is sound.
            let _ = self.after.stash.seat_at(gun, wanted, all);
        }
    }

    /// Whether there is nothing to do.
    pub fn is_done(&self) -> bool {
        let is_same = self.lines.is_empty() && self.off.is_empty() && self.slid.is_empty();
        is_same && self.problems.is_empty()
    }

    /// Do it, all or nothing. Returns the deal that it is, or nothing if it cannot be done.
    pub fn build(self, locker: &mut Locker) -> Option<Deal> {
        if !self.problems.is_empty() || self.is_done() {
            return None;
        }
        (locker.stash, locker.money) = (self.after.stash, self.after.money);
        locker.save();
        Some(match self.buys.is_empty() {
            true => Deal::Arrange,
            false => Deal::Build { buys: self.buys },
        })
    }
}

/// Whether a gun of the player's, that lies there or is worn, is of this kind.
pub fn guns(locker: &Locker) -> Vec<(Id, Place)> {
    let things = locker.stash.things();
    let guns = things.filter(|(_, packed)| placeholders::is_gun(&packed.item.kind));
    let mut guns: Vec<_> = guns.map(|(id, packed)| (id, packed.place)).collect();
    // What is worn comes first.
    guns.sort_by_key(|(id, place)| (!matches!(place, Place::Worn(_)), *id));
    guns
}
