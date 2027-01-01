//! Where a part goes that is pulled or stepped along its rail. At the end of a section of rail it takes that
//! along, from hole to hole, with everything that is on it.

use std::cmp::Ordering;

use backup_sim::stash::{Id, Slots};
use backup_sim::utils::vec3::Vec3;

use super::checks::Why;
use super::spots::Good;
use super::why::{Clamped, can_be, clamped};
use crate::menus::stash::parts::Parts;
use crate::menus::stash::parts::rails::Rails;
use crate::storage::stash::Locker;

/// A part snaps to a good spot that is so near in pixels, but so many slots at most, or the mouse would never
/// get it into those beside that. It goes back from so far beside the rail.
const SNAPS: f32 = 5.0;
const SNAPS_OVER: f32 = 0.8;
const BESIDE: f32 = 75.0;

/// Where a part would be.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct To {
    pub slot: u8,
    /// The hole that the section below it comes along to. None if that stays where it is.
    pub hole: Option<u8>,
}

/// A section of rail that something is clamped on, and the holes that it can be in.
#[derive(Clone, Debug)]
pub struct Carrier {
    pub section: Clamped,
    holes: Vec<u8>,
}

/// Every slot that something can be in as far as it is not about what else is there, from the rear.
fn room(locker: &Locker, gun: Id, part: &Clamped) -> Vec<u8> {
    let rail = locker.stash.rail(gun, part.side, &locker.catalogue);
    let fits = |slot: &u8| part.reach.fits(*slot, rail, Slots::NONE);
    (0..Slots::MOST).filter(fits).collect()
}

/// A part with the slots that it can be in, and the section that it is on, if it is on one.
pub struct Along<'a> {
    part: &'a Clamped,
    slots: Vec<u8>,
    pub carrier: Option<Carrier>,
}

impl<'a> Along<'a> {
    pub fn of(locker: &Locker, gun: Id, part: &'a Clamped) -> Self {
        let on = clamped(locker, gun).into_iter();
        let is_it = |on: &Clamped| on.side.is_holes() && on.side.rail() == part.side;
        let section = { on }.find(|on| !part.side.is_holes() && is_it(on));
        Self {
            part,
            slots: room(locker, gun, part),
            carrier: section.map(|section| Carrier {
                holes: room(locker, gun, &section),
                section,
            }),
        }
    }

    /// The first and the last slot that it can be in.
    pub fn ends(&self) -> [Option<u8>; 2] {
        [self.slots.last().copied(), self.slots.first().copied()]
    }

    /// The holes that the section gets to if it is pulled by this part in that slot, each with where the part
    /// is then. Only at the ends of the section there are any.
    fn pulled(&self, rails: &Rails, slot: u8) -> Vec<(u8, Vec3)> {
        let Some(Carrier { section, holes }) = &self.carrier else {
            return Vec::new();
        };
        let lines = rails.on(self.part.side).zip(rails.on(section.side));
        let from =
            lines.and_then(|(line, row)| Some((row, line.at(slot)? - row.at(section.slot)?)));
        let Some((row, from)) = from else {
            return Vec::new();
        };
        let (is_first, is_last) = (
            self.slots.first() == Some(&slot),
            self.slots.last() == Some(&slot),
        );
        let is_past = |hole: &u8| match hole.cmp(&section.slot) {
            Ordering::Less => is_first,
            Ordering::Equal => false,
            Ordering::Greater => is_last,
        };
        let holes = holes.iter().copied().filter(is_past);
        holes
            .filter_map(|hole| Some((hole, row.at(hole)? + from)))
            .collect()
    }

    /// The one that something held there snaps to: the nearest that there is, however far it is pulled past
    /// the end. None if that is nowhere near the rail.
    pub fn nearest(
        &self,
        (parts, rails): (&Parts, &Rails),
        good: &[Good],
        (x, y): (f32, f32),
    ) -> Option<To> {
        let line = rails.on(self.part.side)?;
        let [rear, front] = line.ends()?.map(|end| parts.seen_at(end));
        let way = (front.0 - rear.0, front.1 - rear.1);
        let long = way.0.hypot(way.1).max(0.01);
        let way = (way.0 / long, way.1 / long);
        // Along the rail, and beside it.
        let along = |(a, b): (f32, f32)| (a - rear.0) * way.0 + (b - rear.1) * way.1;
        let beside = (x - rear.0) * way.1 - (y - rear.1) * way.0;
        if beside.abs() > BESIDE {
            return None;
        }
        let off = |at| (along(parts.seen_at(at)) - along((x, y))).abs();
        let least = |all: &mut dyn Iterator<Item = (u8, Vec3)>| {
            all.map(|(one, at)| (one, off(at)))
                .min_by(|a, b| a.1.total_cmp(&b.1))
        };
        let of = |slot: u8| Some((slot, line.at(slot)?));
        let (slot, left) = least(&mut self.slots.iter().copied().filter_map(of))?;
        let pulled = least(&mut self.pulled(rails, slot).into_iter());
        if let Some((hole, _)) = pulled.filter(|(_, off)| *off < left) {
            let hole = Some(hole);
            return Some(To { slot, hole });
        }
        let (first, last) = (line.slots.first()?, line.slots.last()?);
        let apart = long / f32::from((last - first).max(1));
        let good = least(&mut good.iter().filter_map(|good| of(good.slot)));
        let good = good.filter(|(_, off)| *off <= SNAPS.min(apart * SNAPS_OVER));
        let slot = good.map_or(slot, |(slot, _)| slot);
        Some(To { slot, hole: None })
    }

    /// The next one from there, ahead or back. None at the very end.
    pub fn next(&self, from: To, is_ahead: bool) -> Option<To> {
        let after = |all: &[u8], one: u8| match is_ahead {
            true => all.iter().copied().find(|other| *other > one),
            false => all.iter().copied().rfind(|other| *other < one),
        };
        let own = self.carrier.as_ref().map(|carrier| carrier.section.slot);
        // What has come along goes back first.
        let is_back = from.hole.is_some_and(|hole| (Some(hole) < own) == is_ahead);
        let slot = after(&self.slots, from.slot).filter(|_| !is_back);
        if let Some(slot) = slot {
            return Some(To { slot, ..from });
        }
        let carrier = self.carrier.as_ref()?;
        let hole = after(&carrier.holes, from.hole.or(own)?)?;
        Some(To {
            hole: Some(hole).filter(|hole| Some(*hole) != own),
            ..from
        })
    }

    /// Why it cannot be there, if it cannot.
    pub fn why(&self, locker: &Locker, gun: Id, to: To) -> Option<Why> {
        let Some((hole, carrier)) = to.hole.zip(self.carrier.as_ref()) else {
            return can_be(locker, gun, self.part, to.slot).err();
        };
        // Everything else is as it would be then: a hand that gets to one of them may not get to the other.
        let (mut after, all) = (locker.clone(), &locker.catalogue);
        let section = &carrier.section;
        if after.stash.slide(section.id, hole, all).is_err() {
            return can_be(locker, gun, section, hole).err();
        }
        can_be(&after, gun, self.part, to.slot)
            .and_then(|()| {
                let slid = after.stash.slide(self.part.id, to.slot, all);
                slid.map_err(|_| Why::new("No room", "It does not go there"))?;
                can_be(&after, gun, section, hole)
            })
            .err()
    }
}
