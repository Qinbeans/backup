//! What the largest pack is for: four rifles and what goes in them. Nothing in it is ever lost.

use std::fs;

use backup_sim::character::Stats;
use backup_sim::player::Magazines;
use backup_sim::stash::{Grid, Id, Place, Refusal, Size, Slot, Stash};

use super::stash::Locker;
use crate::content::placeholders::{self, STASH_SIZE};
use crate::menus::stash::layout::{LARGEST_PACK, LARGEST_POCKETS};

const RIFLES: [&str; 4] = ["mk4", "giselle", "hyna", "mk7"];
const BACK: Place = Place::Worn(Slot::Backpack);

pub fn kind(name: &str) -> String {
    format!("placeholder:{name}")
}

fn inside(x: u8, y: u8) -> Place {
    Place::Tiles {
        grid: Grid::Backpack,
        x,
        y,
        turned: false,
    }
}

/// Four rifles as they come, with a magazine in each and five more, in the largest pack. There
/// is no tile left in it.
pub fn four_rifles(stash: Stash) -> Locker {
    let mut locker = Locker::unsaved().unwrap();
    locker.stash = stash;
    let Locker {
        stash, catalogue, ..
    } = &mut locker;
    let pack = catalogue.new_item(&kind("expedition_pack"));
    stash.add(pack, BACK, catalogue).unwrap();
    for (row, gun) in (0..).zip(RIFLES) {
        let gun = catalogue.new_item(&kind(gun));
        let id = stash.add(gun, inside(0, row * 2), catalogue).unwrap();
        placeholders::fit_usual(stash, id, catalogue).unwrap();
        assert_eq!(stash.size(id, catalogue), Some(Size::new(5, 2)));
    }
    for x in 0..5 {
        let magazine = catalogue.new_item(&kind("stanag_magazine"));
        stash.add(magazine, inside(x, 8), catalogue).unwrap();
    }
    locker
}

fn within(locker: &Locker) -> Vec<Id> {
    let is_in = |place| matches!(place, Place::Tiles { grid, .. } if grid == Grid::Backpack);
    let things = locker.stash.things();
    let things = things.filter(|(_, one)| is_in(one.place));
    things.map(|(id, _)| id).collect()
}

pub fn is_empty(locker: &Locker) -> bool {
    within(locker).is_empty()
}

/// Everything and where it is, whatever its number.
fn all(locker: &Locker) -> Vec<String> {
    let things = locker.stash.things().map(|(id, packed)| {
        let on = match packed.place {
            Place::Fitted { to, .. } => {
                let (gun, under) = (locker.stash.get(to).unwrap(), locker.stash.under(id));
                format!("{} {:?}", gun.item.kind, under.unwrap().1)
            }
            place => format!("{place:?}"),
        };
        format!("{:?} {on}", packed.item)
    });
    let mut all: Vec<_> = things.collect();
    all.sort();
    all
}

/// A bandage on every tile that is free at home.
fn fill_home(locker: &mut Locker) {
    let bandage = locker.catalogue.new_item(&kind("bandage"));
    while (locker.stash)
        .add_anywhere(&bandage, Grid::Stash, &locker.catalogue)
        .is_ok()
    {}
}

#[test]
fn four_rifles_with_magazines_fill_it_and_slow_down() {
    let locker = four_rifles(Stash::new(STASH_SIZE));
    let one = locker.catalogue.new_item(&kind("bandage"));
    let more = (locker.stash.clone()).add_anywhere(&one, Grid::Backpack, &locker.catalogue);
    assert_eq!(more, Err(Refusal::NoRoom));
    let grams = locker.grams();
    println!("{grams} g, {}%", Stats::default().speed(grams));
    assert!(grams > 20_000, "{grams}");
    assert!(Stats::default().speed(grams) < 80);
}

#[test]
fn it_is_not_taken_off_or_changed_for_another_while_anything_is_in_it() {
    let mut locker = four_rifles(Stash::new(STASH_SIZE));
    let small = locker.catalogue.new_item(&kind("sling_bag"));
    let Locker {
        stash, catalogue, ..
    } = &mut locker;
    let small = stash.add_anywhere(&small, Grid::Stash, catalogue).unwrap();
    let pack = stash.worn(Slot::Backpack).unwrap().clone();
    let id = stash.things().find(|(_, one)| **one == pack).unwrap().0;
    // At first there is room at home, and then there is none.
    for _ in 0..2 {
        let before = all(&locker);
        let Locker {
            stash, catalogue, ..
        } = &mut locker;
        assert_eq!(stash.quick_move(id, catalogue), Err(Refusal::NotEmpty));
        assert_eq!(stash.throw_away(id, catalogue), Err(Refusal::NotEmpty));
        assert!(stash.put(small, BACK, catalogue).is_err());
        assert!(locker.sell(&[id], 30).is_err());
        assert_eq!(all(&locker), before);
        fill_home(&mut locker);
    }
    // Empty it still needs tiles for itself.
    for id in within(&locker) {
        locker.stash.throw_away(id, &locker.catalogue).unwrap();
    }
    let before = all(&locker);
    let off = locker.stash.quick_move(id, &locker.catalogue);
    assert_eq!(off, Err(Refusal::NoRoom));
    assert_eq!(all(&locker), before);
}

#[test]
fn it_is_saved_and_goes_into_a_raid_and_home_to_a_full_stash() {
    let folder = std::env::temp_dir().join(format!("backup-packed-{}", uuid::Uuid::new_v4()));
    let path = folder.join("stash.json");
    let mut locker = Locker::at(path.clone()).unwrap();
    locker.stash = four_rifles(Stash::new(STASH_SIZE)).stash;
    fill_home(&mut locker);
    locker.save();
    let before = all(&locker);
    let mut again = Locker::at(path.clone()).unwrap();
    assert_eq!(all(&again), before);

    let along = again.taken_along(super::keeping::ROOM).unwrap();
    assert_eq!(along.grams(), locker.grams());
    again.bring_home(&along).unwrap();
    assert_eq!(all(&again), before);
    assert_eq!(all(&Locker::at(path).unwrap()), before);
    fs::remove_dir_all(folder).unwrap();
}

/// The hands know every magazine that anybody can have with them.
#[test]
fn a_gun_can_be_loaded_with_every_magazine_that_there_is_room_for() {
    let tiles = |size: Size| usize::from(size.wide) * usize::from(size.high);
    assert_eq!(
        Magazines::MOST,
        tiles(LARGEST_PACK) + tiles(LARGEST_POCKETS)
    );
    let mut locker = Locker::unsaved().unwrap();
    locker.stash = Stash::new(STASH_SIZE);
    let Locker {
        stash, catalogue, ..
    } = &mut locker;
    for (thing, slot) in [
        ("expedition_pack", Slot::Backpack),
        ("chest_rig", Slot::Vest),
    ] {
        let item = catalogue.new_item(&kind(thing));
        stash.add(item, Place::Worn(slot), catalogue).unwrap();
    }
    let magazine = catalogue.new_item(&kind("g9_magazine"));
    while stash.add_along(&magazine, catalogue).is_ok() {}
    let stock = locker.stock().unwrap();
    let known = Magazines::new(stock.magazines.iter().copied());
    assert_eq!(known.iter().count(), Magazines::MOST);
}
