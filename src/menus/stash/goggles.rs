//! Whether a sight is far enough from the eye, and whether goggles can stay down behind it: for the details of a gun
//! and for the gunbench.

use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

use backup_sim::stash::Id;

use crate::content::kit::Gun;
use crate::content::pack::{CANTED, MAGNIFIER};
use crate::content::placeholders;
use crate::render::hands::{LooksAt, Room, room};
use crate::storage::stash::Locker;

/// From one slot of a rail to the next, in metres.
const SLOT: f32 = 0.01;
/// Real scopes are made for an eye 84 to 102 mm behind them. Closer than this, in metres, nobody looks through one.
const FROM_EYE: f32 = 0.082;
/// Nobody wants a sight so many slots further ahead.
const FURTHEST: u8 = 30;
/// What is told if they do.
pub const FIT: &str = "Fit";

/// The room behind the sights of this gun. All of its models are needed for that, so it is only worked out once for
/// each gun. None if it cannot be worked out, which speaks against nothing.
fn room_on(gun: &Gun) -> Option<Room> {
    static KNOWN: Mutex<BTreeMap<Gun, Option<Room>>> = Mutex::new(BTreeMap::new());
    let known = || KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(room) = known().get(gun) {
        return *room;
    }
    let found = room(gun).ok();
    known().insert(gun.clone(), found);
    found
}

/// So many slots for a distance in metres.
fn slots(metres: f32) -> u8 {
    (metres / SLOT).ceil().max(0.0) as u8
}

/// How many slots further ahead the scope at this place would have to be for an eye, with goggles or without.
/// It is asked for slot after slot, and each is as much further from the eye as the one behind it.
pub fn lacks_for_eye(gun: &Gun, place: &str) -> u8 {
    if place != "sight" || !gun.fitted.contains_key("scope") {
        return 0;
    }
    let (rearmost, ahead) = match gun.slots.get(place) {
        Some(slot) => (gun.clone().in_slot(place, 0), f32::from(*slot) * SLOT),
        None => (gun.clone(), 0.0),
    };
    let far = room_on(&rearmost).and_then(|room| room.to_scope);
    far.map_or(0, |far| slots(FROM_EYE - far - ahead))
}

/// How many slots further ahead what is at this place would have to be for goggles.
pub fn lacks(gun: &Gun, place: &str) -> u8 {
    let looks = match place {
        CANTED => LooksAt::Canted,
        MAGNIFIER => LooksAt::Magnified,
        _ => LooksAt::First,
    };
    room_on(gun).map_or(0, |room| slots(room.lacks[looks as usize]))
}

/// In a few words whether goggles fit, for a gun that has something to look through.
pub fn told(locker: &Locker, id: Id) -> Option<String> {
    far_enough(locker, id, lacks)
}

/// The same of whatever lacks slots.
fn far_enough(locker: &Locker, id: Id, lacks: fn(&Gun, &str) -> u8) -> Option<String> {
    let gun = locker.gun(id)?;
    let on = [MAGNIFIER, "sight"].map(|place| gun.fitted.contains_key(place).then_some(place));
    let place = on.into_iter().flatten().next()?;
    let least = lacks(&gun, place);
    if least == 0 {
        return Some(FIT.into());
    }
    // Not where its rail has a gap, or something else is.
    let catalogue = &locker.catalogue;
    let mounts = &catalogue.kind(&locker.stash.get(id)?.item)?.mounts;
    let mut on = locker.stash.fitted(id);
    let is_it = |at: u8| mounts.get(usize::from(at)).is_some_and(|m| m.name == place);
    let (_, part, on) = on.find(|(at, ..)| is_it(*at))?;
    let slot = on.item.slot?;
    let can = |more: &u8| {
        let mut stash = locker.stash.clone();
        let slot = slot.saturating_add(*more);
        let goes = stash.slide(part, slot, catalogue).is_ok();
        goes && lacks(&gun.clone().in_slot(place, slot), place) == 0
    };
    Some(match (least..=FURTHEST).find(can) {
        Some(1) => "Too close by 1 slot".into(),
        Some(more) => format!("Too close by {more} slots"),
        None => "Too close".into(),
    })
}

/// What to warn of under a gun: its scope is too close to the eye, or goggles do not fit behind it and the player
/// has some.
pub fn warns(locker: &Locker, gun: Id) -> Option<String> {
    let warns = |told: &str, of: &str| {
        let by = told.strip_prefix("Too close")?.strip_prefix(" by ");
        Some(by.map_or(format!("Too close {of}"), |slots| {
            format!("Too close {of}: {slots} forward")
        }))
    };
    let eye = far_enough(locker, gun, lacks_for_eye);
    if let Some(warns) = eye.and_then(|told| warns(&told, "to your eye")) {
        return Some(warns);
    }
    let mut things = locker.stash.things();
    let is_for_night = |kind: &str| {
        let folder = placeholders::looks(kind).model;
        folder.is_some_and(|folder| placeholders::night(folder).is_some())
    };
    let has_any = things.any(|(_, packed)| is_for_night(&packed.item.kind));
    let told = has_any.then(|| told(locker, gun)).flatten()?;
    warns(&told, "for goggles")
}

#[cfg(test)]
mod tests {
    use backup_sim::stash::Grid;

    use super::*;
    use crate::render::hands::plan_tests::put_together;

    #[test]
    fn a_gun_says_how_far_its_scope_has_to_go() {
        let mut locker = Locker::unsaved().unwrap();
        let mut told = |folder, scope, slot| {
            let gun = Gun::new(folder).with("sight", "items/spurr_mount");
            let gun = gun.with("scope", scope).in_slot("sight", slot);
            put_together(&gun, &mut locker).unwrap();
            let id = locker.stash.things().next().unwrap().0;
            let eye = warns(&locker, id);
            let is_too_close = folder == "weapons/mk4";
            assert_eq!(eye.is_some(), is_too_close, "{folder}: {eye:?}");
            let hoot = locker.catalogue.new_item("placeholder:hoot_31");
            let stash = &mut locker.stash;
            stash
                .add_anywhere(&hoot, Grid::Stash, &locker.catalogue)
                .unwrap();
            let told = super::told(&locker, id).unwrap();
            assert_eq!(warns(&locker, id).is_some(), told != FIT);
            told
        };
        assert_eq!(
            told("weapons/novacain", "items/maelstrom_hit_eagle", 9),
            "Fit"
        );
        assert_eq!(
            told("weapons/novacain", "items/nightfarce_attacker", 8),
            "Too close by 2 slots"
        );
        // The next that there is for it is on the handguard.
        assert_eq!(
            told("weapons/mk4", "items/nightfarce_attacker", 7),
            "Too close by 17 slots"
        );
    }

    /// Only one pair of them is too close where it is usually put, and there is another mount for that.
    #[test]
    fn scopes_are_far_enough_from_the_eye_where_they_are_usually_put() {
        let try_all = |scope: &'static str| {
            let mut locker = Locker::unsaved().unwrap();
            let mut close = Vec::new();
            for kind in placeholders::weapons() {
                let folder = placeholders::looks(kind).model.unwrap();
                for mount in ["items/spurr_mount", "items/nosebleed_mount"] {
                    let gun = Gun::new(folder).with("sight", mount).with("scope", scope);
                    let Some(gun) = put_together(&gun, &mut locker) else {
                        continue;
                    };
                    // What is reckoned from its rearmost slot is so.
                    let far = room(&gun).unwrap().to_scope.unwrap();
                    assert_eq!(lacks_for_eye(&gun, "sight"), slots(FROM_EYE - far));
                    if lacks_for_eye(&gun, "sight") > 0 {
                        close.push((folder, mount));
                    }
                }
            }
            close
        };
        let (short, long) = std::thread::scope(|threads| {
            let short = threads.spawn(|| try_all("items/maelstrom_hit_eagle"));
            let long = threads.spawn(|| try_all("items/nightfarce_attacker"));
            (short.join().unwrap(), long.join().unwrap())
        });
        assert_eq!(short, []);
        let mut long = long;
        long.sort_unstable();
        let spurr = "items/spurr_mount";
        assert_eq!(long, [("weapons/mk16", spurr), ("weapons/mk4", spurr)]);
    }
}
