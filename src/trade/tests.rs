use std::collections::BTreeMap;

use backup_sim::character::Character;
use backup_sim::stash::{Id, Place};

use super::*;
use crate::content::placeholders::{self, Loads};
use crate::content::traders;
use crate::online::things::{At, things};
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
