use std::collections::BTreeMap;

use backup_sim::character::Character;
use backup_sim::stash::{Grid, Id, Place, Slot, Stash};
use backup_sim::utils::rng::Rng;

use super::*;
use crate::content::placeholders::{self, Loads};
use crate::content::traders;
use crate::online::things::{At, Thing, stash, things};
use crate::storage::stash::Locker;

const BANDAGE: &str = "placeholder:bandage";

fn lies_first(locker: &Locker, kind: &str) -> Id {
    let mut things = locker.stash.things();
    let lies = |place: &Place| matches!(place, Place::Tiles { .. });
    let found = things.find(|(_, p)| p.item.kind == kind && lies(&p.place));
    found.unwrap().0
}

#[test]
fn what_is_done_here_can_be_done_again_there() {
    let mut here = Locker::unsaved().unwrap();
    let mut there = here.clone();
    let mut character = Character::default();
    let trader = traders::all().iter().find(|t| t.sells.contains(&BANDAGE));
    let trader = trader.unwrap();
    let price = backup_sim::stash::asked(here.catalogue.value_new(BANDAGE, []), trader.asks);
    let deal = Deal::Buy {
        trader: trader.id.into(),
        kind: BANDAGE.into(),
        price,
    };
    buy(&mut here, trader.id, BANDAGE, price).unwrap();
    let after = things(&here, |_| true);
    deal.settle(&after, &mut there, &mut character).unwrap();
    assert_eq!(there.money, here.money);

    let id = lies_first(&here, BANDAGE);
    let takes = traders::all().iter().find(|t| t.takes.contains(BANDAGE));
    let takes = takes.unwrap();
    let price = backup_sim::stash::paid(here.stash.value(id, &here.catalogue), takes.pays);
    let at = At::of(here.stash.get(id).unwrap().place).unwrap();
    assert_eq!(sell(&mut here, takes.id, &[id], price + 1), Err(Why::Price));
    assert_eq!(
        sell(&mut here, takes.id, &[id, id], price * 2),
        Err(Why::NotForSale)
    );
    assert_eq!(things(&here, |_| true), after, "nothing was sold");
    sell(&mut here, takes.id, &[id], price).unwrap();
    let deal = Deal::Sell {
        trader: takes.id.into(),
        at: vec![at],
        price,
    };
    let after = things(&here, |_| true);
    deal.settle(&after, &mut there, &mut character).unwrap();
    assert_eq!(there.money, here.money);
}

/// A bag is sold empty, and there it is seen that what was in it is only somewhere else.
#[test]
fn a_bag_is_sold_empty_and_moves_with_what_is_in_it() {
    const BAG: &str = "placeholder:sling_bag";
    let mut here = Locker::unsaved().unwrap();
    let Locker {
        stash, catalogue, ..
    } = &mut here;
    let bag = catalogue.new_item(BAG);
    let bag = stash.add_anywhere(&bag, Grid::Stash, catalogue).unwrap();
    let mut there = here.clone();
    let mut character = Character::default();
    let bandage = {
        let item = here.catalogue.new_item(BANDAGE);
        let add = |locker: &mut Locker| {
            let Locker {
                stash, catalogue, ..
            } = locker;
            stash.add_anywhere(&item, Grid::Stash, catalogue).unwrap()
        };
        add(&mut there);
        add(&mut here)
    };
    let before = things(&here, |_| true);
    let into = Grid::Inside(bag);
    here.stash.lay_down(bandage, into, &here.catalogue).unwrap();
    let after = things(&here, |_| true);
    let deal = Deal::of_moving(&before, &after);
    assert_eq!(deal, Deal::Arrange);
    deal.settle(&after, &mut there, &mut character).unwrap();
    // What is worn comes first there. The order says nothing, and nobody goes by it.
    let sorted = |mut things: Vec<Thing>| {
        things.sort();
        things
    };
    assert_eq!(sorted(things(&there, |_| true)), sorted(after.clone()));

    let takes = traders::all().iter().find(|t| t.takes.contains(BAG));
    let takes = takes.unwrap();
    let price = backup_sim::stash::paid(here.stash.value(bag, &here.catalogue), takes.pays);
    let sold = sell(&mut here, takes.id, &[bag], price);
    assert_eq!(sold, Err(Why::NotEmpty));
    assert_eq!(things(&here, |_| true), after);
    // Whoever says that they sold it all the same is not believed.
    let deal = Deal::Sell {
        trader: takes.id.into(),
        at: vec![At::of(here.stash.get(bag).unwrap().place).unwrap()],
        price,
    };
    let money = there.money;
    let settled = deal.settle(&before[..before.len() - 2], &mut there, &mut character);
    assert_eq!(settled, Err(Why::NotEmpty));
    assert_eq!(there.money, money);
    // And neither is a thing in a bag twice.
    let mut twice = after.clone();
    let bag = twice.iter_mut().find(|t| !t.holds.is_empty()).unwrap();
    bag.holds.push(bag.holds[0].clone());
    assert_eq!(moved(&after, &twice), Moved::More);
    assert!(
        crate::online::things::stash(&twice, &there.made, &there.catalogue).is_err(),
        "on the same tiles"
    );
}

#[test]
fn things_move_and_go_but_never_come() {
    let locker = Locker::dressed();
    let before = things(&locker, |_| true);
    assert_eq!(moved(&before, &before), Moved::Same);
    let fewer = &before[1..];
    assert_eq!(moved(&before, fewer), Moved::Fewer);
    assert_eq!(moved(fewer, &before), Moved::More);
    assert_eq!(Deal::of_moving(&before, fewer), Deal::ThrowAway);
    // Two worn plates do not become a good one and a bad one.
    let worn = |one: u16, other: u16| {
        let mut all = vec![before[0].clone(); 2];
        for (thing, count) in all.iter_mut().zip([one, other]) {
            thing.kind = "placeholder:helmet".into();
            (thing.count, thing.on) = (count, BTreeMap::new());
        }
        all
    };
    assert_eq!(moved(&worn(5, 5), &worn(9, 1)), Moved::More);
    assert_eq!(moved(&worn(5, 1), &worn(1, 5)), Moved::Same);
}

/// Magazines count by their family, and nobody shall gain by calling an empty one another name.
#[test]
fn magazines_of_a_family_cost_the_same() {
    let catalogue = placeholders::catalogue().unwrap();
    let mut prices = BTreeMap::new();
    for (kind, loads) in placeholders::loading() {
        if let Loads::Magazine(family, _) = loads {
            let price = catalogue.kind(&catalogue.new_item(kind)).unwrap().price;
            assert_eq!(*prices.entry(family).or_insert(price), price, "{kind}");
        }
    }
}

/// Whatever the rules let somebody do with guns and their parts is the same after it was sent,
/// or it would be taken back though nothing was wrong.
#[test]
fn however_a_gun_is_put_together_it_can_be_sent() {
    let mut rng = Rng::new(7);
    let mut fitted = 0;
    let weapons: Vec<&str> = placeholders::weapons().collect();
    for round in 0..4 * weapons.len() {
        let mut locker = Locker::unsaved().unwrap();
        let catalogue = &locker.catalogue.clone();
        locker.stash = Stash::new(placeholders::STASH_SIZE);
        let own = &mut locker.stash;
        let gun = weapons[round % weapons.len()];
        let gun = own
            .add_anywhere(&catalogue.new_item(gun), Grid::Stash, catalogue)
            .unwrap();
        placeholders::fit_usual(own, gun, catalogue).unwrap();
        let mounts = &catalogue.kind(&own.get(gun).unwrap().item).unwrap().mounts;
        let parts: Vec<&String> = mounts.iter().flat_map(|mount| &mount.takes).collect();
        for _ in 0..12 {
            let part = parts[rng.below(parts.len() as u32) as usize];
            let _ = own.add_anywhere(&catalogue.new_item(part), Grid::Stash, catalogue);
        }
        for _ in 0..80 {
            let own = &mut locker.stash;
            let ids: Vec<Id> = own.things().map(|(id, _)| id).collect();
            let id = ids[rng.below(ids.len() as u32) as usize];
            let tiles = Place::Tiles {
                grid: Grid::Stash,
                x: rng.below(10) as u8,
                y: rng.below(12) as u8,
                turned: rng.below(4) == 0,
            };
            let done = match rng.below(8) {
                0 => own.put(gun, tiles, catalogue),
                1 => own.put(gun, Place::Worn(Slot::FirstWeapon), catalogue),
                2 => own.flip(gun, catalogue),
                3 => own.put(id, tiles, catalogue),
                _ => own.fit(id, gun, catalogue),
            };
            if done.is_err() {
                continue;
            }
            fitted += 1;
            let mut sent = things(&locker, |_| true);
            let there = stash(&sent, &locker.made, &locker.catalogue);
            let mut heard = locker.clone();
            heard.stash = there.unwrap_or_else(|why| panic!("{why:#}: {sent:#?}"));
            let mut heard = things(&heard, |_| true);
            sent.sort();
            heard.sort();
            assert_eq!(sent, heard);
        }
    }
    assert!(fitted > 500, "{fitted}");
}
