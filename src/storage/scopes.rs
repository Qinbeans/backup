//! Stashes from before a scope was in two parts. It held itself then, and weighed and cost as much
//! as it does now with this mount.

use std::collections::BTreeMap;

use backup_sim::stash::{Catalogue, Grid, Place, Stash};

/// The first version of the file in which a scope needs a mount.
pub(super) const IN_TWO_PARTS: u32 = 3;
const SCOPE: &str = "placeholder:maelstrom_hit_eagle";
const MOUNT: &str = "placeholder:scalawag_leap";
/// The places where the one and the other go.
const ON_GUN: &str = "sight";
const ON_MOUNT: &str = "scope";

/// A scope that was on the gun itself is on a mount from now on.
pub(super) fn put_on_a_mount(fitted: &mut BTreeMap<String, String>) {
    if fitted.get(ON_GUN).is_some_and(|kind| kind == SCOPE) {
        fitted.insert(ON_GUN.into(), MOUNT.into());
        fitted.insert(ON_MOUNT.into(), SCOPE.into());
    }
}

/// Every scope that lies somewhere by itself gets its mount beside it, or wherever there is room.
/// Returns what those are worth that there is no room for.
pub(super) fn add_mounts(stash: &mut Stash, catalogue: &Catalogue) -> u32 {
    let loose = stash.things().filter(|(_, packed)| {
        packed.item.kind == SCOPE && !matches!(packed.place, Place::Fitted { .. })
    });
    let mount = catalogue.new_item(MOUNT);
    let mut owed = 0;
    for _ in 0..loose.count() {
        let grids = [Grid::Stash, Grid::Backpack, Grid::Vest].into_iter();
        let mut added = grids.map(|grid| stash.add_anywhere(&mount, grid, catalogue));
        if !added.any(|added| added.is_ok()) {
            owed += catalogue.kind(&mount).map_or(0, |kind| kind.price);
        }
    }
    owed
}

#[cfg(test)]
mod tests {
    use std::fs;

    use backup_sim::stash::Slot;

    use super::super::stash::Locker;
    use super::super::stash::tests::new_file;
    use super::*;

    /// How many there are of a kind, and how many of those are on something.
    fn count(locker: &Locker, kind: &str) -> (usize, usize) {
        let things = || locker.stash.things().filter(|(_, p)| p.item.kind == kind);
        let on = |place| matches!(place, Place::Fitted { .. });
        (
            things().count(),
            things().filter(|(_, p)| on(p.place)).count(),
        )
    }

    /// As it was written until then: a scope on a worn gun, one on a gun in the stash, one that lies
    /// there and one in the backpack.
    const OLD: &str = r#"{"version": 2, "money": 100, "rows": 13, "things": [
        {"kind": "placeholder:mk4", "in": "worn", "slot": 0, "count": 12, "dials": [1, 2, 0],
         "fitted": {"barrel": "placeholder:mk4_barrel", "bolt": "placeholder:gate_bolt",
         "charging_handle": "placeholder:gate_handle", "grip": "placeholder:gate_grip",
         "handguard": "placeholder:mk4_handguard", "magazine": "placeholder:stanag_magazine",
         "sight": "placeholder:maelstrom_hit_eagle", "stock": "placeholder:mk4_stock",
         "trigger": "placeholder:mk4_trigger"}},
        {"kind": "placeholder:saba", "in": "stash", "x": 0, "y": 0, "turned": false, "count": 0,
         "fitted": {"sight": "placeholder:maelstrom_hit_eagle"}},
        {"kind": "placeholder:smg9", "in": "stash", "x": 5, "y": 0, "turned": false, "count": 0,
         "fitted": {"sight": "placeholder:red_dot"}},
        {"kind": "placeholder:backpack", "in": "worn", "slot": 4},
        {"kind": "placeholder:maelstrom_hit_eagle", "in": "backpack", "x": 0, "y": 0, "turned": false},
        {"kind": "placeholder:maelstrom_hit_eagle", "in": "stash", "x": 0, "y": 4, "turned": true}]}"#;

    #[test]
    fn scopes_from_an_old_save_get_a_mount_each_and_only_once() {
        let (folder, path) = new_file();
        fs::write(&path, OLD).unwrap();
        let locker = Locker::at(path.clone()).unwrap();
        assert!(!path.with_extension("json.broken").exists());
        assert_eq!(count(&locker, SCOPE), (4, 2));
        assert_eq!(count(&locker, MOUNT), (4, 2));
        assert_eq!(
            (locker.money, count(&locker, "placeholder:red_dot")),
            (100, (1, 1))
        );
        // The gun has all that it had, and its sight is set as it was.
        let gun = locker.worn(Slot::FirstWeapon).unwrap();
        let on = locker.fitted(gun);
        assert_eq!((on["sight"], on["scope"], on.len()), (MOUNT, SCOPE, 10));
        let item = &locker.stash.get(gun).unwrap().item;
        assert_eq!(item.dials, [1, 2, 0]);
        assert_eq!(locker.magazine_in(gun).unwrap().unwrap().rounds, 12);
        // Saved once, it stays like that: whoever takes one apart gets no second mount.
        locker.save();
        let again = Locker::at(path.clone()).unwrap();
        assert_eq!(count(&again, MOUNT), (4, 2));
        assert_eq!(count(&again, SCOPE), (4, 2));
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_full_stash_is_paid_for_the_mount() {
        let (folder, path) = new_file();
        let bandages = (0..130).filter(|tile| *tile > 1).map(|tile| {
            let (x, y) = (tile % 10, tile / 10);
            format!(r#"{{"kind": "placeholder:bandage", "in": "stash", "x": {x}, "y": {y}, "turned": false}}"#)
        });
        let bandages: Vec<_> = bandages.collect();
        let old = format!(
            r#"{{"version": 2, "money": 7, "rows": 13, "things": [{}, {}]}}"#,
            r#"{"kind": "placeholder:maelstrom_hit_eagle", "in": "stash", "x": 0, "y": 0, "turned": false}"#,
            bandages.join(", ")
        );
        fs::write(&path, old).unwrap();
        let locker = Locker::at(path).unwrap();
        assert_eq!(count(&locker, SCOPE), (1, 0));
        assert_eq!(count(&locker, MOUNT), (0, 0));
        assert_eq!(locker.money, 7 + 250);
        fs::remove_dir_all(folder).unwrap();
    }

    /// What it was in one piece, in grams and money.
    #[test]
    fn the_two_parts_are_together_what_it_was() {
        let locker = Locker::unsaved().unwrap();
        let kinds = [SCOPE, MOUNT].map(|kind| {
            let all = &locker.catalogue;
            let kind = all.kind(&all.new_item(kind)).unwrap();
            (kind.grams, kind.price)
        });
        let [(a, b), (c, d)] = kinds;
        assert_eq!((a + c, b + d), (520, 1450));
    }
}
