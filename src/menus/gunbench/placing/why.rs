//! Why a part cannot be in a slot: what is in the way, by its name.

use backup_sim::stash::{Id, Slots};

use super::checks::{Wanted, Why, is_far_from_the_eye, is_in_arms_reach};
pub use crate::menus::stash::parts::rails::{Clamped, clamped};
use crate::storage::stash::Locker;

/// Whether something can be there as far as it is not about what is beside it.
pub fn is_allowed(wanted: &Wanted) -> Result<(), Why> {
    is_in_arms_reach(wanted)?;
    is_far_from_the_eye(wanted)
}

/// Whether a part can be in another slot of its rail as the gun is now.
pub fn can_be(locker: &Locker, gun: Id, part: &Clamped, slot: u8) -> Result<(), Why> {
    let all = &locker.catalogue;
    let rail = locker.stash.rail(gun, part.side, all);
    let (reach, free) = (part.reach, Slots::NONE);
    if !reach.fits(slot, rail, free) {
        let fits = |slot: &u8| reach.fits(*slot, rail, free);
        let first = (0..Slots::MOST).find(fits);
        let last = (0..Slots::MOST).rev().find(fits);
        let (Some(first), Some(last)) = (first, last) else {
            return Err(Why::new("No room", "This rail is too short for it"));
        };
        let is_on_a_section = || {
            let on = clamped(locker, gun).into_iter();
            { on }.any(|on| on.side.is_holes() && on.side.rail() == part.side)
        };
        return Err(match (first..=last).contains(&slot) {
            _ if part.side.is_holes() => Why::new("No room", "The holes end here"),
            true => Why::new("No room", "There is a gap in the rail"),
            false if is_on_a_section() => {
                Why::new("No room", "It ends here, but the rail can be moved too")
            }
            false => Why::new("No room", "The rail ends here"),
        });
    }
    let others = clamped(locker, gun).into_iter();
    let others: Vec<Clamped> = others
        .filter(|other| other.side == part.side && other.id != part.id)
        .collect();
    let covered = reach.covered(slot);
    let in_the_way = others
        .iter()
        .filter(|other| other.reach.covered(other.slot).meet(covered));
    if let Some(other) = in_the_way.min_by_key(|other| other.slot.abs_diff(slot)) {
        let taken = locker.stash.taken(gun, part.side, Some(part.id), all);
        return Err(match reach.nearest(slot, rail, taken) {
            Some(_) => Why::new("No room", format!("{} is in the way", other.name())),
            None => Why::new("No room", "There is no room left on this rail"),
        });
    }
    let behind = others.iter().filter(|other| other.slot <= slot);
    if let Some(other) = behind.clone().next().filter(|_| part.is_rear) {
        let says = format!("It goes behind {}", other.name());
        return Err(Why::new("Too far", says));
    }
    let mut rear = others.iter().filter(|other| other.is_rear);
    if let Some(other) = rear.find(|other| other.slot >= slot && !part.is_rear) {
        let says = format!("It goes ahead of {}", other.name());
        return Err(Why::new("Too far back", says));
    }
    is_allowed(&Wanted {
        locker,
        gun,
        part: part.id,
        side: part.side,
        slot,
    })?;
    // The rules have the last word.
    let mut stash = locker.stash.clone();
    let slid = stash.slide(part.id, slot, all);
    slid.map_err(|_| Why::new("No room", "It does not go there"))
}
