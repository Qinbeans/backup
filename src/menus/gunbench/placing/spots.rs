//! The slots of a rail that are good for a part: it likes to snap to them, and everything is put there
//! when that is asked for.

use backup_sim::stash::{Id, Side, Slots};

use super::checks::Wanted;
use super::why::{Clamped, can_be, clamped, is_allowed};
use crate::content::pack::{Item, Shine};
use crate::content::placeholders::looks;
use crate::menus::stash::goggles;
use crate::storage::stash::Locker;

/// How far along the slots that there are for it, from the rear, a sight has room behind it for the eye
/// and is still over the receiver.
const MIDDLE: f32 = 0.35;
const FAR: f32 = 0.75;
/// So many slots further ahead than it has to be for the eye, a scope goes to make room for goggles.
const FOR_GOGGLES: u8 = 4;
/// The same as of sights for a hand below the gun, where nothing says where it usually is.
const HAND: f32 = 0.5;

/// What a part is for, as far as it matters for where it goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Use {
    /// It has an enlarged picture of what is seen through the sight ahead of it.
    Magnifier,
    /// Without a glass: the further apart its ends are the better.
    Irons,
    Sight,
    Canted,
    Laser,
    Torch,
    Grip,
    /// Of rail, in the holes of a handguard.
    Section,
}

impl Use {
    pub fn of(part: &Clamped) -> Self {
        if part.side.is_holes() {
            return Self::Section;
        }
        let folder = looks(&part.kind).model;
        let item = folder.and_then(|folder| Item::load(folder).ok());
        let shines = item.as_ref().and_then(|item| item.shines.as_ref());
        let is_glass = item.as_ref().is_some_and(|item| item.dot.is_some());
        match shines.map(|shines| shines.kind) {
            Some(Shine::Laser) => return Self::Laser,
            Some(Shine::Torch) => return Self::Torch,
            None => {}
        }
        match part.side {
            _ if item.as_ref().is_some_and(|item| item.magnifier.is_some()) => Self::Magnifier,
            _ if item.as_ref().is_some_and(|item| item.canted.is_some()) => Self::Canted,
            Side::Top if !is_glass && part.kind.ends_with("irons") => Self::Irons,
            Side::Top => Self::Sight,
            _ => Self::Grip,
        }
    }
}

/// A slot that is good for something, and what it is called there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Good {
    pub slot: u8,
    pub name: &'static str,
}

/// So far along these slots, from 0 at the rear.
fn along(slots: &[u8], part: f32) -> Option<u8> {
    let last = slots.len().checked_sub(1)?;
    slots.get((last as f32 * part).round() as usize).copied()
}

fn nearest(slots: &[u8], wanted: u8) -> Option<u8> {
    let mut slots: Vec<u8> = slots.to_vec();
    slots.sort_by_key(|slot| slot.abs_diff(wanted));
    slots.first().copied()
}

/// Where a scope goes, among these slots from the rear: as close as is good for the eye, and the first with room for
/// goggles. None of what is no scope.
fn scope(locker: &Locker, gun: Id, part: &Clamped, slots: &[u8]) -> Option<(u8, Option<u8>)> {
    let on = locker.gun(gun)?;
    if part.place != "sight" || !on.fitted.contains_key("scope") {
        return None;
    }
    let lacks = |slot: u8| goggles::lacks(&on.clone().in_slot(&part.place, slot), &part.place);
    let close = slots.first().copied()?;
    let least = close.saturating_add(lacks(close));
    let mut further = slots.iter().copied().filter(|slot| *slot >= least);
    Some((close, further.find(|slot| lacks(*slot) == 0)))
}

/// The good spots for a part that is on a gun, as everything else on it is now, from the rear.
pub fn good(locker: &Locker, gun: Id, part: &Clamped) -> Vec<Good> {
    let all = &locker.catalogue;
    let rail = locker.stash.rail(gun, part.side, all);
    // Where it could be if nothing else were there, so that they stay the same as others move.
    let any: Vec<u8> = (0..Slots::MOST)
        .filter(|slot| part.reach.fits(*slot, rail, Slots::NONE))
        .collect();
    let free: Vec<u8> = any
        .iter()
        .copied()
        .filter(|slot| can_be(locker, gun, part, *slot).is_ok())
        .collect();
    let on = clamped(locker, gun).into_iter();
    let sight = { on }.find(|one| {
        let is_it = one.side == part.side && one.id != part.id;
        is_it && matches!(Use::of(one), Use::Sight | Use::Irons)
    });
    let of = |name, wanted: Option<u8>| {
        let slot = nearest(&free, wanted?)?;
        Some(Good { slot, name })
    };
    let beside = |is_ahead: bool| {
        let sight = sight.as_ref()?;
        let mut free = free.iter().copied();
        match is_ahead {
            true => free.find(|slot| *slot > sight.slot),
            false => free.rfind(|slot| *slot < sight.slot),
        }
    };
    let found = match Use::of(part) {
        Use::Magnifier => vec![of("behind it", beside(false).or(along(&free, 0.0)))],
        Use::Irons | Use::Sight => vec![
            of("close", along(&any, 0.0)),
            match scope(locker, gun, part, &free) {
                Some((_, goggles)) => of("for goggles", goggles),
                None => of("middle", along(&any, MIDDLE)),
            },
            of("far", along(&any, FAR)),
        ],
        Use::Canted => vec![
            beside(false).and_then(|slot| of("behind it", Some(slot))),
            beside(true).and_then(|slot| of("ahead of it", Some(slot))),
        ],
        Use::Laser | Use::Torch => vec![
            of("middle", along(&any, HAND)),
            of("front", along(&any, 1.0)),
        ],
        Use::Section => vec![
            of("rear", along(&any, 0.0)),
            of("middle", along(&any, HAND)),
            of("front", along(&any, 1.0)),
        ],
        Use::Grip => vec![
            of("close", along(&any, 0.0)),
            of("hand", hand(locker, gun, part, &any)),
            of("front", along(&any, 1.0)),
        ],
    };
    let mut good: Vec<Good> = Vec::new();
    for one in found.into_iter().flatten() {
        // On a short rail two of them can be the same.
        if good.iter().all(|other| other.slot != one.slot) {
            good.push(one);
        }
    }
    good.sort_by_key(|one| one.slot);
    good
}

/// Where a hand is below the gun: where its maker puts grips, or else in the middle.
fn hand(locker: &Locker, gun: Id, part: &Clamped, slots: &[u8]) -> Option<u8> {
    let all = &locker.catalogue;
    let kind = all.kind(&locker.stash.get(gun)?.item)?;
    // The second place on a rail is not among those where things usually are.
    let first = part.place.trim_end_matches("_2");
    let rails = kind.rails.iter().filter(|rail| rail.side == part.side);
    let there = locker.stash.rail(gun, part.side, all);
    let rails = rails.filter(|rail| there.hold(rail.slots));
    let usual = rails.filter_map(|rail| rail.usual.get(first)).max();
    let usual = usual.and_then(|slot| nearest(slots, *slot));
    usual.or_else(|| along(slots, HAND))
}

/// Every part on the rails of a gun with the slot that is best for it, by the names of their places. On a
/// short rail the sights begin at its rear, and what is so full that this is no use stays as it is. So do
/// sections of rail: where those are is for the player to say.
pub fn best(locker: &Locker, gun: Id) -> Vec<(String, u8)> {
    let mut parts: Vec<(Use, Clamped)> = clamped(locker, gun)
        .into_iter()
        .map(|part| (Use::of(&part), part))
        .collect();
    parts.sort_by_key(|(of, part)| (*of, part.at));
    let sides = Side::ALL.into_iter().flat_map(|side| {
        let here: Vec<_> = parts.iter().filter(|(_, part)| part.side == side).collect();
        let now = || here.iter().map(|(_, part)| (part.place.clone(), part.slot));
        if side.is_holes() {
            return now().collect();
        }
        let of = |sights| best_on(locker, gun, side, &here, sights);
        let best = of(MIDDLE).or_else(|| of(0.0));
        best.unwrap_or_else(|| now().collect::<Vec<_>>())
    });
    sides.collect()
}

/// The same for these on one side, with the first sight so far along. None if not all of them have a slot
/// then.
fn best_on(
    locker: &Locker,
    gun: Id,
    side: Side,
    here: &[&(Use, Clamped)],
    sights: f32,
) -> Option<Vec<(String, u8)>> {
    let mut found = Vec::new();
    let rail = locker.stash.rail(gun, side, &locker.catalogue);
    let mut taken = Slots::NONE;
    // What has to be behind all others, and the first sight, which that looks through.
    let (mut rear, mut sight) = (None, None);
    // The sight comes first, with room for the other behind it.
    let is_first = |of: Use| matches!(of, Use::Sight | Use::Irons);
    let first = here.iter().position(|(of, _)| is_first(*of));
    let lens = here.iter().find(|(_, part)| part.is_rear);
    let order = first.into_iter().chain(0..here.len());
    for (i, turn) in order.zip(0..) {
        if turn > 0 && Some(i) == first {
            continue;
        }
        let (of, part) = here[i];
        let fits = |part: &Clamped, slot: u8, taken: Slots| {
            let wanted = Wanted {
                locker,
                gun,
                part: part.id,
                side,
                slot,
            };
            part.reach.fits(slot, rail, taken) && is_allowed(&wanted).is_ok()
        };
        let any: Vec<u8> = (0..Slots::MOST)
            .filter(|slot| fits(part, *slot, Slots::NONE))
            .collect();
        let free: Vec<u8> = any
            .iter()
            .copied()
            .filter(|slot| {
                let is_ordered = match part.is_rear {
                    true => sight.is_none_or(|sight| *slot < sight),
                    false => rear.is_none_or(|rear| *slot > rear),
                };
                is_ordered && fits(part, *slot, taken)
            })
            .collect();
        let ahead = sight.and_then(|sight| free.iter().copied().find(|slot| *slot > sight));
        let slot = match of {
            Use::Magnifier => free.last().copied(),
            Use::Sight | Use::Irons if sight.is_none() => {
                let has_room_behind = |slot: &u8| {
                    lens.is_none_or(|(_, lens)| {
                        let taken = part.reach.covered(*slot);
                        (0..*slot).any(|behind| fits(lens, behind, taken))
                    })
                };
                let roomy = free.iter().copied().filter(has_room_behind);
                let roomy: Vec<u8> = roomy.collect();
                let rather = if *of == Use::Irons { 0.0 } else { sights };
                match scope(locker, gun, part, &roomy) {
                    Some((close, goggles)) => Some(
                        goggles
                            .filter(|slot| *slot <= close + FOR_GOGGLES)
                            .unwrap_or(close),
                    ),
                    None => along(&any, rather).and_then(|wanted| nearest(&roomy, wanted)),
                }
            }
            Use::Sight | Use::Irons | Use::Canted => ahead.or(free.last().copied()),
            Use::Laser | Use::Torch => free.last().copied(),
            Use::Section => Some(part.slot),
            Use::Grip => hand(locker, gun, part, &any).and_then(|wanted| nearest(&free, wanted)),
        };
        let slot = slot?;
        taken = taken.with(part.reach.covered(slot));
        if part.is_rear {
            rear = Some(slot);
        } else if is_first(*of) && sight.is_none() {
            sight = Some(slot);
        }
        found.push((part.place.clone(), slot));
    }
    Some(found)
}
