use backup_sim::character::Stats;
use backup_sim::stash::{Grid, Stash};

use super::*;
use crate::content::placeholders;
use crate::menus::screens::terminal;

fn index(id: &str) -> usize {
    traders::all().iter().position(|t| t.id == id).unwrap()
}

fn open(screen: Screen, locker: &Locker) -> Counter {
    let mut counter = Counter::default();
    counter.look(screen, locker);
    counter
}

fn row(counter: &Counter, label: &str) -> usize {
    let found = counter
        .offers()
        .iter()
        .position(|o| o.label(999.0) == label);
    let all: Vec<_> = counter.offers().iter().map(|o| o.label(999.0)).collect();
    found.unwrap_or_else(|| panic!("no {label} in {all:?}"))
}

/// Lay new things of these kinds on the tiles.
fn stash(locker: &mut Locker, kinds: &[&str]) {
    locker.stash = Stash::new(placeholders::STASH_SIZE);
    for kind in kinds {
        let item = locker.catalogue.new_item(&format!("placeholder:{kind}"));
        let added = locker
            .stash
            .add_anywhere(&item, Grid::Stash, &locker.catalogue);
        added.unwrap();
    }
}

#[test]
fn buying_to_the_last_credit_and_then_no_more() {
    let mut locker = Locker::unsaved().unwrap();
    stash(&mut locker, &[]);
    locker.money = 80;
    let mut counter = open(Screen::Buy(index("night_nurse")), &locker);
    let bandage = row(&counter, "Bandage");
    for left in [40, 0] {
        assert_eq!(
            counter.choose(bandage, false, &mut locker),
            Some(Heard::Deal)
        );
        assert_eq!((locker.money, counter.said()), (left, "BOUGHT: Bandage"));
    }
    let before = locker.stash.clone();
    assert_eq!(
        counter.choose(bandage, false, &mut locker),
        Some(Heard::Refusal)
    );
    assert_eq!(counter.said(), "NOT ENOUGH CR");
    assert_eq!((locker.money, &locker.stash), (0, &before));
}

#[test]
fn what_has_no_room_is_not_paid_for() {
    let mut locker = Locker::with_everything().unwrap();
    locker.money = 1_000_000;
    let mut counter = open(Screen::Buy(index("foreman")), &locker);
    let smg9 = row(&counter, "SMG9");
    let refused = (0..20).find_map(|_| {
        let before = (locker.money, locker.stash.clone());
        let heard = counter.choose(smg9, false, &mut locker);
        (heard == Some(Heard::Refusal)).then_some(before)
    });
    let (money, stash) = refused.expect("it fills up");
    assert_eq!((locker.money, &locker.stash), (money, &stash));
    assert_eq!(counter.said(), "NO ROOM IN THE STASH");
}

#[test]
fn the_same_things_are_one_row_and_worn_ones_are_none() {
    let mut locker = Locker::unsaved().unwrap();
    stash(&mut locker, &["g9_magazine"; 4]);
    let item = locker.catalogue.new_item("placeholder:g9_magazine");
    let added = locker
        .stash
        .add_anywhere(&item, Grid::Stash, &locker.catalogue);
    let id = added.unwrap();
    locker.stash.set_rounds(id, "placeholder:g9_magazine", 7);
    let gun = locker.catalogue.new_item("placeholder:g9");
    let worn = Place::Worn(backup_sim::stash::Slot::FirstWeapon);
    locker.stash.add(gun, worn, &locker.catalogue).unwrap();

    let mut counter = open(Screen::Sell(index("foreman")), &locker);
    let labels: Vec<_> = counter.offers().iter().map(|o| o.label(999.0)).collect();
    assert_eq!(labels, ["G9 mag, ball x4", "G9 mag, ball 7/15"]);
    let prices: Vec<_> = counter.offers().iter().map(|o| o.price).collect();
    assert_eq!(prices, [31, 27], "of 78 and 68");
    locker.money = 0;
    assert_eq!(counter.choose(0, false, &mut locker), Some(Heard::Deal));
    assert_eq!(counter.offers()[0].label(999.0), "G9 mag, ball x3");
    assert_eq!((locker.money, counter.said()), (31, "SOLD: G9 mag, ball"));
    // The nurse has no use for them.
    let nurse = open(Screen::Sell(index("night_nurse")), &locker);
    assert!(nurse.offers().is_empty());
}

fn right() -> Input {
    Input {
        right: true,
        ..Input::default()
    }
}

#[test]
fn one_type_at_a_time() {
    let mut locker = Locker::unsaved().unwrap();
    stash(&mut locker, &["red_dot", "bandage", "eyeotek_holo", "g9"]);
    let right = right();
    let left = Input {
        left: true,
        ..Input::default()
    };
    let mut counter = open(Screen::Sell(index("magpie")), &locker);
    assert_eq!(counter.types(), (vec!["ALL", "GUNS", "SIGHTS", "MEDS"], 0));
    assert_eq!(counter.offers().len(), 4);
    assert_eq!(counter.turn(&right, None), Some(0));
    assert_eq!(counter.turn(&right, None), Some(0));
    let labels: Vec<_> = counter.offers().iter().map(|o| o.label(999.0)).collect();
    assert_eq!(labels, ["Eyeotek holo", "Red dot"]);
    counter.choose(1, false, &mut locker);
    assert_eq!((counter.types().1, counter.offers().len()), (2, 1));
    assert_eq!(counter.choose(0, false, &mut locker), None, "another thing");
    assert_eq!(counter.said(), "AGAIN TO SELL IT");
    assert_eq!(counter.choose(0, false, &mut locker), Some(Heard::Deal));
    // Sold out it stays open, and nothing else comes there.
    for _ in 0..2 {
        assert_eq!(counter.types(), (vec!["ALL", "GUNS", "SIGHTS", "MEDS"], 2));
        assert!(counter.offers().is_empty());
        assert_eq!(counter.choose(0, false, &mut locker), None);
        // Also when it is opened again.
        counter.look(Screen::Main, &locker);
        counter.look(Screen::Sell(index("magpie")), &locker);
        assert_eq!(counter.nothing(), Some("NOTHING LEFT OF THAT"));
    }
    // It is gone once another is chosen.
    counter.turn(&left, None);
    assert_eq!(counter.types(), (vec!["ALL", "GUNS", "MEDS"], 1));
    counter.turn(&left, None);
    // Around both ends.
    assert_eq!(counter.turn(&left, None), Some(0));
    assert_eq!(counter.types().1, 2);
    assert_eq!(counter.turn(&right, None), Some(0));
    assert_eq!(counter.types().1, 0);
    // A gun that waits to be chosen again does so no longer.
    let g9 = row(&counter, "G9");
    assert_eq!(counter.choose(g9, false, &mut locker), None);
    counter.turn(&right, None);
    assert_eq!(counter.said(), "");
    assert_eq!(counter.choose(0, false, &mut locker), None);

    // Every new list starts with everything.
    counter.look(Screen::Buy(index("night_nurse")), &locker);
    assert_eq!(counter.types(), (vec!["ALL", "MEDS"], 0));
    assert_eq!(counter.offers().len(), 2);
    // Where there is no list there is nothing to turn to.
    counter.look(Screen::Main, &locker);
    assert_eq!(counter.turn(&right, None), None);
}

#[test]
fn every_type_can_be_clicked() {
    let locker = Locker::unsaved().unwrap();
    for trader in 0..traders::all().len() {
        let mut counter = open(Screen::Buy(trader), &locker);
        let (names, _) = counter.types();
        let mut offered = 0;
        for wanted in 1..names.len() {
            assert_eq!(counter.turn(&Input::default(), Some(wanted)), Some(0));
            assert_eq!(counter.types().1, wanted);
            assert!(!counter.offers().is_empty());
            offered += counter.offers().len();
            assert_eq!(counter.turn(&Input::default(), Some(wanted)), None);
        }
        assert_eq!(offered, traders::all()[trader].sells.len());
    }
}

/// What is closed is on the list with what it takes, and nothing comes of choosing it.
#[test]
fn what_is_closed_stays_on_the_list() {
    let mut locker = Locker::unsaved().unwrap();
    locker.money = 100_000;
    let foreman = index("foreman");
    let mut counter = open(Screen::Buy(foreman), &locker);
    assert_eq!(counter.offers().len(), traders::all()[foreman].sells.len());
    let mk7 = row(&counter, "Mk7");
    let offer = counter.offers()[mk7].clone();
    assert_eq!((offer.closed, offer.cost().as_str()), (Some(9), "CHA 9"));
    assert!(offer.notes.contains(&("Price", offer.price.to_string())));
    let before = locker.stash.clone();
    assert_eq!(
        counter.choose(mk7, false, &mut locker),
        Some(Heard::Refusal)
    );
    assert_eq!(counter.said(), "TAKES CHARISMA 9");
    assert!(terminal::warns(counter.said()));
    assert_eq!((locker.money, &locker.stash), (100_000, &before));
    assert!(counter.dealt().is_none());

    locker.charisma = 9;
    let mut counter = open(Screen::Buy(foreman), &locker);
    let mk7 = row(&counter, "Mk7");
    assert_eq!(counter.offers()[mk7].closed, None);
    assert_eq!(counter.choose(mk7, false, &mut locker), Some(Heard::Deal));
}

/// Whoever starts wears a G9.
#[test]
fn only_what_goes_on_a_worn_gun() {
    let mut locker = Locker::unsaved().unwrap();
    locker.charisma = Stats::MOST;
    let foreman = Screen::Buy(index("foreman"));
    let own = Input {
        own: true,
        ..Input::default()
    };
    let mut counter = open(foreman, &locker);
    let all = counter.offers().len();
    let (g9, _) = worn(&locker)[0];
    assert!(counter.has_guns() && counter.gun().is_none());
    // The magazine stays chosen.
    let magazine = row(&counter, "G9 mag, ball");
    counter.at(magazine);
    let now = counter.turn(&own, None).unwrap();
    assert_eq!(counter.offers()[now].label(999.0), "G9 mag, ball");
    assert_eq!(counter.gun(), Some((g9, "G9")));
    let count = counter.offers().len();
    assert!((5..all).contains(&count), "{count}");
    for offer in counter.offers() {
        assert!(offer.takers.contains(&g9) && offer.on_worn && !offer.is_useless());
        let item = locker.catalogue.new_item(&offer.kind);
        assert!(fits::goes_on(&locker, &item, g9), "{}", offer.kind);
    }
    assert!(counter.types().0.contains(&"AMMO"), "it fires that");
    assert!(!counter.types().0.contains(&"GUNS"));
    let index = traders::all().iter().position(|one| one.id == "foreman");
    let says = [format!("{count} of these things go on your G9")];
    assert_eq!(counter.help(index.unwrap(), &locker), says);

    // It stays so with everybody who has something for it, and with every type that has some.
    counter.turn(&right(), None);
    counter.look(Screen::Buy(super::tests::index("night_nurse")), &locker);
    assert!(!counter.has_guns() && counter.gun().is_none());
    assert_eq!(counter.offers().len(), 2);
    assert!(!counter.look(foreman, &locker));
    assert_eq!((counter.gun(), counter.types().1), (Some((g9, "G9")), 1));
    // Back to everything, still at that type, and from a type with nothing for it to all.
    counter.turn(&own, None);
    assert_eq!((counter.gun(), counter.types().1), (None, 2), "after guns");
    let guns = counter.types().0.iter().position(|name| *name == "GUNS");
    counter.turn(&Input::default(), guns);
    counter.turn(&own, None);
    assert_eq!((counter.types().1, counter.offers().len()), (0, count));

    // Things to sell are not listed for a gun, and without one there is nothing to choose.
    counter.look(Screen::Sell(super::tests::index("foreman")), &locker);
    assert!(!counter.has_guns() && counter.turn(&own, None).is_none());
    stash(&mut locker, &[]);
    counter.look(foreman, &locker);
    assert!(!counter.has_guns());
    assert_eq!(counter.offers().len(), all);
}

/// A scope goes on a gun that has no mount yet, once one has been bought.
#[test]
fn what_needs_something_else_first_is_listed_for_a_gun() {
    let mut locker = Locker::unsaved().unwrap();
    stash(&mut locker, &[]);
    let all = &locker.catalogue;
    let mk4 = all.new_item(placeholders::kind("core:mk4").unwrap());
    let place = Place::Worn(Slot::FirstWeapon);
    let mk4 = locker.stash.add(mk4, place, all).unwrap();
    let mut counter = open(Screen::Buy(index("foreman")), &locker);
    let own = Input {
        own: true,
        ..Input::default()
    };
    counter.turn(&own, None);
    let scope = placeholders::kind("core:maelstrom_hit_eagle").unwrap();
    let offer = counter.offers().iter().find(|offer| offer.kind == scope);
    assert!(offer.unwrap().on_worn);
    let there = fits::there(&locker, &locker.catalogue.new_item(scope), mk4);
    assert!(matches!(there, Some(fits::There::Needs(..))), "{there:?}");
}

#[test]
fn all_that_is_the_same_is_sold_at_once() {
    let mut locker = Locker::unsaved().unwrap();
    stash(&mut locker, &["g9_magazine", "g9", "g9_magazine", "g9"]);
    locker.money = 0;
    let mut counter = open(Screen::Sell(index("foreman")), &locker);
    let magazines = row(&counter, "G9 mag, ball x2");
    assert_eq!(
        counter.choose(magazines, true, &mut locker),
        Some(Heard::Deal)
    );
    assert_eq!((locker.money, counter.said()), (62, "SOLD 2: G9 mag, ball"));
    // Guns are asked about, and one is not all.
    assert_eq!(counter.offers().len(), 1);
    counter.at(9);
    counter.at(0);
    assert_eq!(counter.choose(0, true, &mut locker), None);
    assert_eq!(counter.said(), "AGAIN TO SELL ALL 2");
    assert_eq!(counter.choose(0, false, &mut locker), None);
    assert_eq!(counter.said(), "AGAIN TO SELL IT");
    assert_eq!(counter.choose(0, true, &mut locker), None);
    assert_eq!(counter.choose(0, true, &mut locker), Some(Heard::Deal));
    assert!(counter.offers().is_empty() && locker.stash.things().count() == 0);
}

#[test]
fn as_many_are_the_same_as_the_list_says() {
    let mut locker = Locker::with_everything().unwrap();
    let item = locker.catalogue.new_item("placeholder:g9_magazine");
    for _ in 0..3 {
        let added = locker
            .stash
            .add_anywhere(&item, Grid::Stash, &locker.catalogue);
        locker
            .stash
            .set_rounds(added.unwrap(), "placeholder:g9_magazine", 0);
    }
    for (id, many) in locker.stash.alike(&locker.catalogue) {
        let ids = offers::alike(id, &locker);
        assert_eq!((ids[0], ids.len()), (id, many.into()));
    }
}

#[test]
fn a_gun_is_asked_about_once_more() {
    let mut locker = Locker::unsaved().unwrap();
    stash(&mut locker, &["g9", "bandage"]);
    let mut counter = open(Screen::Sell(index("magpie")), &locker);
    let (g9, bandage) = (row(&counter, "G9"), row(&counter, "Bandage"));
    assert_eq!(counter.choose(g9, false, &mut locker), None);
    assert_eq!(counter.said(), "AGAIN TO SELL IT");
    // Looking elsewhere takes it back.
    counter.at(bandage);
    counter.at(g9);
    assert_eq!(counter.choose(g9, false, &mut locker), None);
    assert_eq!(counter.choose(g9, false, &mut locker), Some(Heard::Deal));
    assert_eq!(locker.money, 500 + 63, "it has no parts on it");
    // Anything else goes at once, if it was chosen and did not just come there.
    counter.at(1);
    counter.at(0);
    assert_eq!(counter.choose(0, false, &mut locker), Some(Heard::Deal));
    assert!(counter.offers().is_empty());
    assert_eq!(counter.choose(0, false, &mut locker), None);
}

#[test]
fn whoever_goes_on_choosing_sells_only_more_of_the_same() {
    let mut locker = Locker::unsaved().unwrap();
    stash(
        &mut locker,
        &["bandage", "bandage", "medkit", "scrap", "wrench"],
    );
    let mut counter = open(Screen::Sell(index("magpie")), &locker);
    let mut choose = |counter: &mut Counter, row| {
        let heard = counter.choose(row, false, &mut locker);
        // As every frame does, with the row that stays chosen.
        counter.at(row.min(counter.offers().len().saturating_sub(1)));
        heard
    };
    for _ in 0..2 {
        assert_eq!(choose(&mut counter, 0), Some(Heard::Deal), "a bandage");
    }
    assert_eq!(counter.said(), "SOLD: Bandage");
    assert_eq!(choose(&mut counter, 0), None);
    assert_eq!(counter.said(), "AGAIN TO SELL IT");
    assert_eq!(choose(&mut counter, 0), Some(Heard::Deal), "the medkit");
    // A row that was gone to, or clicked, is meant.
    assert_eq!(counter.offers().len(), 2);
    assert_eq!(choose(&mut counter, 1), Some(Heard::Deal));
    assert_eq!(choose(&mut counter, 0), None, "it is the last row now");
    assert_eq!(choose(&mut counter, 0), Some(Heard::Deal));
    assert!(counter.offers().is_empty());
}

#[test]
fn every_list_keeps_its_type() {
    let mut locker = Locker::unsaved().unwrap();
    stash(&mut locker, &["red_dot", "bandage", "g9"]);
    let (sell, buy) = (index("magpie"), index("foreman"));
    let (sell, buy) = (Screen::Sell(sell), Screen::Buy(buy));
    let right = right();
    let mut counter = open(sell, &locker);
    counter.turn(&right, None);
    counter.turn(&right, None);
    assert!(!counter.look(buy, &locker));
    assert_eq!(counter.types().1, 0);
    counter.turn(&right, None);
    // By way of anything else.
    for _ in 0..2 {
        assert!(!counter.look(Screen::Main, &locker));
        assert!(!counter.look(sell, &locker));
        let (names, at) = counter.types();
        assert_eq!((names[at], counter.offers().len()), ("SIGHTS", 1));
        assert!(!counter.look(buy, &locker));
        assert_eq!(counter.types().1, 1);
    }
    stash(&mut locker, &["bandage", "g9"]);
    assert!(!counter.look(sell, &locker), "there is no sight any more");
    assert_eq!((counter.types().1, counter.offers().len()), (2, 0));
}
