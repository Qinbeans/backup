//! What the largest pack is for: four rifles and what goes in them. Nothing in it is ever lost.

use std::fs;

use backup_sim::character::Stats;
#[cfg(feature = "window")]
use backup_sim::player::Magazines;
use backup_sim::stash::{Denied, Grid, Id, Place, Refusal, Size, Slot, Stash};
use backup_sim::utils::rng::Rng;

use super::stash::Locker;
use crate::content::placeholders::{self, STASH_SIZE};
#[cfg(feature = "window")]
use crate::menus::stash::layout::{LARGEST_PACK, LARGEST_POCKETS};
use crate::online::things::{Contents, Thing, like_real_ones, stash as stash_of, things};
use crate::trade::{Moved, moved as moved_now};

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
    // A bag is told by where it lies.
    let there = |place| match place {
        Place::Tiles {
            grid: Grid::Inside(bag),
            x,
            y,
            turned,
        } => {
            let bag = locker.stash.get(bag).unwrap();
            format!("{x} {y} {turned} in {bag:?}")
        }
        place => format!("{place:?}"),
    };
    let things = locker.stash.things().map(|(id, packed)| {
        let on = match packed.place {
            Place::Fitted { to, .. } => {
                let (gun, under) = (locker.stash.get(to).unwrap(), locker.stash.under(id));
                format!("{} {}", gun.item.kind, there(under.unwrap().1))
            }
            place => there(place),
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
fn it_is_taken_off_and_changed_for_another_with_all_that_is_in_it() {
    let mut locker = four_rifles(Stash::new(STASH_SIZE));
    let small = locker.catalogue.new_item(&kind("sling_bag"));
    let Locker {
        stash, catalogue, ..
    } = &mut locker;
    let small = stash.add_anywhere(&small, Grid::Stash, catalogue).unwrap();
    let pack = stash.worn(Slot::Backpack).unwrap().clone();
    let id = stash.things().find(|(_, one)| **one == pack).unwrap().0;
    let worn = all(&locker);
    let Locker {
        stash, catalogue, ..
    } = &mut locker;
    // Another takes its place, and then it is changed back.
    stash.put(small, BACK, catalogue).unwrap();
    assert_eq!(stash.held_in(id).count(), 9);
    let refused = stash.stow(id, catalogue);
    assert_eq!(refused, Err(Refusal::NotEmpty), "not into another");
    stash.put(id, BACK, catalogue).unwrap();
    assert_eq!(all(&locker), worn);
    // It is not sold by mistake, wherever it is.
    assert!(locker.sell(&[id], 30).is_err());
    locker.stash.quick_move(id, &locker.catalogue).unwrap();
    assert_eq!(locker.sell(&[id], 30), Err(Denied::NotEmpty));
    locker.stash.quick_move(id, &locker.catalogue).unwrap();
    assert_eq!(all(&locker), worn);
    // It needs tiles for itself.
    fill_home(&mut locker);
    let before = all(&locker);
    let Locker {
        stash, catalogue, ..
    } = &mut locker;
    assert_eq!(stash.quick_move(id, catalogue), Err(Refusal::NoRoom));
    assert_eq!(stash.put(small, BACK, catalogue), Err(Refusal::NoRoom));
    assert_eq!(all(&locker), before);
}

/// What 0.6.2 has written is read and left alone, and what is saved now is in a file of its own.
#[test]
fn an_older_game_never_gets_at_what_is_in_bags() {
    let folder = std::env::temp_dir().join(format!("backup-older-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&folder).unwrap();
    let older = r#"{"version": 3, "money": 77, "things": [
        {"kind": "placeholder:medkit", "in": "stash", "x": 0, "y": 0, "turned": false},
        {"kind": "placeholder:sling_bag", "in": "stash", "x": 4, "y": 0, "turned": false}]}"#;
    let old = folder.join("stash.json");
    fs::write(&old, older).unwrap();
    let mut locker = Locker::of(&folder).unwrap();
    assert_eq!((locker.money, locker.stash.things().count()), (77, 2));
    let id = |locker: &Locker, name: &str| {
        let mut things = locker.stash.things();
        things.find(|(_, p)| p.item.kind == kind(name)).unwrap().0
    };
    let (bag, medkit) = (id(&locker, "sling_bag"), id(&locker, "medkit"));
    // Whoever comes home from a raid before anything else was saved keeps the rest.
    let along = locker.taken_along(super::keeping::ROOM).unwrap();
    along.send_home().unwrap();
    assert_eq!(all(&Locker::of(&folder).unwrap()), all(&locker));
    let Locker {
        stash, catalogue, ..
    } = &mut locker;
    stash
        .lay_down(medkit, Grid::Inside(bag), catalogue)
        .unwrap();
    locker.save();
    assert_eq!(fs::read_to_string(&old).unwrap(), older);
    // Whatever an older game does with its own file, this one is whole.
    fs::write(&old, r#"{"version": 3, "money": 1, "things": []}"#).unwrap();
    let again = Locker::of(&folder).unwrap();
    assert_eq!((again.money, all(&again)), (77, all(&locker)));

    // The same from here on: nothing is read, moved or written that a later game has saved.
    let path = folder.join(crate::storage::stash::FILE);
    let later = fs::read_to_string(&path).unwrap();
    let later = later.replacen("\"version\": 4", "\"version\": 5", 1);
    fs::write(&path, &later).unwrap();
    assert!(Locker::of(&folder).is_err() && Locker::kept(&folder).is_none());
    assert_eq!(fs::read_to_string(&path).unwrap(), later);
    assert_eq!(fs::read_dir(&folder).unwrap().count(), 2);
    fs::remove_dir_all(folder).unwrap();
}

/// Bags with things in them are saved, are sent away and come back, whatever was done with them, and
/// a raid leaves alone what is in those at home.
#[test]
fn bags_keep_what_is_in_them_whatever_is_done_and_wherever_it_is_kept() {
    let folder = std::env::temp_dir().join(format!("backup-bags-{}", uuid::Uuid::new_v4()));
    let path = folder.join("stash.json");
    let mut locker = Locker::at(path.clone()).unwrap();
    locker.stash = four_rifles(Stash::new(STASH_SIZE)).stash;
    for thing in [
        "sling_bag",
        "day_pack",
        "chest_rig",
        "medkit",
        "9mm",
        "red_dot",
    ] {
        let item = locker.catalogue.new_item(&kind(thing));
        let Locker {
            stash, catalogue, ..
        } = &mut locker;
        stash.add_anywhere(&item, Grid::Stash, catalogue).unwrap();
    }
    let whole = |locker: &Locker| Contents::of(&things(locker, |_| true));
    let had = whole(&locker);
    let ids: Vec<Id> = (locker.stash.things())
        .filter(|(_, p)| !matches!(p.place, Place::Fitted { .. }))
        .map(|(id, _)| id)
        .collect();
    let mut rng = Rng::new(5);
    let (mut moved, mut held) = (0, 0);
    for _ in 0..600 {
        let mut any = |most: usize| rng.below(most as u32) as usize;
        let (one, other) = (ids[any(ids.len())], ids[any(ids.len())]);
        let Locker {
            stash, catalogue, ..
        } = &mut locker;
        let went = match any(5) {
            0 => stash.quick_move(one, catalogue),
            1 => stash.put(one, Place::Worn(Slot::ALL[any(Slot::ALL.len())]), catalogue),
            2 => stash.stow(one, catalogue),
            _ => stash.lay_down(one, Grid::Inside(other), catalogue),
        };
        if went.is_err() {
            continue;
        }
        moved += 1;
        held += usize::from(ids.iter().any(|id| {
            stash.get(*id).is_some_and(|p| {
                matches!(
                    p.place,
                    Place::Tiles {
                        grid: Grid::Inside(_),
                        ..
                    }
                )
            })
        }));
        let (now, numbered) = (all(&locker), locker.stash.clone());
        assert_eq!(whole(&locker), had);
        locker.save();
        let mut again = Locker::at(path.clone()).unwrap();
        assert_eq!(all(&again), now, "saved");
        let sent = things(&locker, |_| true);
        let text = serde_json::to_string(&sent).unwrap();
        let read: Vec<Thing> = serde_json::from_str(&text).unwrap();
        again.stash = stash_of(&read, &again.made, &again.catalogue).unwrap();
        assert_eq!(all(&again), now, "sent");
        let (same, _) = like_real_ones(&read, &again.made, &again.catalogue).unwrap();
        assert_eq!(moved_now(&sent, &same), Moved::Same);
        let along = locker.taken_along(super::keeping::ROOM).unwrap();
        locker.bring_home(&along).unwrap();
        assert_eq!(all(&locker), now, "home again");
        // Those have other numbers.
        locker.stash = numbered;
    }
    assert!(moved > 100 && held > 50, "{moved} {held}");
    // Whoever dies keeps what is in the bags at home.
    let along = locker.taken_along(super::keeping::ROOM).unwrap();
    let home = things(&locker, |place| !place.goes_along());
    locker.bring_home(&along.lost()).unwrap();
    assert_eq!(things(&locker, |_| true), home);
    fs::remove_dir_all(folder).unwrap();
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
#[cfg(feature = "window")]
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
