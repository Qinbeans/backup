//! Nothing is ever there twice, whoever does what and whenever.

use super::*;

#[test]
fn the_first_to_take_something_has_it_and_the_other_sees_it_go() {
    let mut world = two();
    let before = world.whole();
    let bandage = world.has(0, "bandage");
    world.ask(0, [Ask::Open(None), Ask::Do(Deed::Across(bandage))]);
    world.ask(1, [Ask::Open(None)]);
    assert_eq!(world.sees(1, "bandage"), bandage, "it is the same place");
    // In the same step, and neither knows of the other.
    world.ask(1, [Ask::Do(Deed::Across(bandage))]);
    assert_eq!(world.find(0, "bandage", true), None, "the first is told");
    world.ask(0, [Ask::Do(Deed::Across(bandage))]);
    assert_eq!(world.has(1, "bandage"), bandage);
    assert_eq!(world.find(0, "bandage", false), None);
    assert_eq!(world.whole(), before);
}

#[test]
fn what_is_asked_for_twice_is_done_once() {
    let mut world = two();
    let bandage = world.has(0, "bandage");
    let asks = [
        (11, Ask::Open(None)),
        (12, Ask::Do(Deed::Across(bandage))),
        (13, Ask::Do(Deed::Across(bandage))),
    ];
    for many in [2, 3, 3, 2] {
        let answers = world.store.hear(0, &asks[..many], &mut world.raid);
        world.hears(answers.unwrap());
    }
    let (stash, _) = world.store.sees(0).unwrap();
    let place = stash.get(bandage).unwrap().place;
    assert!(!backup_sim::stash::lies_there(place), "there and back");
    assert_eq!(world.told.last(), Some(&(Some(0), Answer::Done(13))));
}

/// Whoever drops their gun and goes on standing there has it in their hands no longer than until
/// somebody else gets at it.
#[test]
fn a_gun_that_another_takes_is_in_one_pair_of_hands() {
    let mut world = two();
    world.wait(60);
    let gun = world.has(0, "g9");
    let rounds = world.weapon(0, 0).unwrap();
    world.ask(0, [Ask::Open(None), Ask::Do(Deed::Across(gun))]);
    assert!(
        world.weapon(0, 0).is_some(),
        "as in a raid alone, until they are done"
    );
    world.ask(1, [Ask::Open(None)]);
    assert_eq!(world.weapon(0, 0), None);
    assert!(world.told.contains(&(
        Some(0),
        Answer::Carries {
            place: 0,
            gun: None
        }
    )));
    let place = Place::Worn(WEAPONS[1]);
    world.ask(1, [Ask::Do(Deed::Put { id: gun, place }), Ask::Close]);
    assert_eq!(world.weapon(1, 1), Some(rounds), "with what was in it");
    world.ask(0, [Ask::Close]);
    assert_eq!(world.weapon(0, 0), None);
    let looks = world
        .told
        .iter()
        .rev()
        .find_map(|(_, answer)| match answer {
            Answer::Looks { who: 1, looks } => Some(looks.guns.clone()),
            _ => None,
        });
    assert!(looks.unwrap().iter().all(Option::is_some), "all see both");
}

#[test]
fn a_vest_protects_only_whoever_wears_it() {
    let mut world = two();
    let own = world.has(1, "vest");
    world.ask(1, [Ask::Open(None), Ask::Do(Deed::ThrowAway(own))]);
    // What gives pockets has to be empty, and is.
    assert_eq!(world.find(1, "vest", false), None);
    let vest = world.has(0, "vest");
    let torso = |world: &World, who: u8| {
        let health = &world.raid.state().players[who].health;
        health.armour[backup_sim::health::Region::Torso as usize].holds
    };
    assert!(torso(&world, 0) > 0);
    world.ask(0, [Ask::Open(None), Ask::Do(Deed::Across(vest))]);
    world.ask(1, [Ask::Do(Deed::Across(vest)), Ask::Close]);
    assert_eq!(world.has(1, "vest"), vest);
    assert_eq!(torso(&world, 0), 0);
    assert!(torso(&world, 1) > 0);
}

#[test]
fn whoever_dies_while_taking_leaves_everything_there_once() {
    let mut world = World::new(vec![pack("bernard", &["bandage"]), pack("g9", &["medkit"])]);
    world.ask(1, [Ask::Open(None)]);
    let medkit = world.has(1, "medkit");
    world.ask(1, [Ask::Do(Deed::Across(medkit))]);
    world.ask(0, [Ask::Open(None)]);
    let before = world.whole();
    world.wait(1);
    let shells = world.weapon(0, 0).unwrap();
    // They have it for a moment, and what they asked for after that comes too late.
    let bandage = world.has(0, "bandage");
    world.ask(0, [Ask::Do(Deed::Across(medkit))]);
    world.kill_the_first();
    world.ask(0, [Ask::Do(Deed::Across(bandage)), Ask::Open(None)]);
    assert_eq!(world.seen[0], None);
    assert!(world.store.pack(0).unwrap().stash.things().next().is_none());
    assert_eq!(world.whole(), before);

    world.ask(1, [Ask::Open(Some(Where::Friend(0)))]);
    let (at, _, unknown) = world.seen[1].clone().unwrap();
    assert_eq!(at, Where::Friend(0));
    assert!(unknown.contains(&medkit), "it was in the backpack");
    let gun = world.sees(1, "bernard");
    assert!(!unknown.contains(&gun), "one sees that");
    world.ask(1, [Ask::Do(Deed::Across(medkit))]);
    assert_eq!(world.find(1, "medkit", false), None, "it is not found yet");
    world.wait(48 * 2);
    let place = Place::Worn(WEAPONS[1]);
    world.ask(
        1,
        [
            Ask::Do(Deed::Across(medkit)),
            Ask::Do(Deed::Across(bandage)),
            Ask::Do(Deed::Put { id: gun, place }),
            Ask::Close,
        ],
    );
    assert_eq!(
        (world.has(1, "medkit"), world.has(1, "bandage")),
        (medkit, bandage)
    );
    assert_eq!(world.weapon(1, 1), Some(shells));
    assert_eq!(world.whole(), before);
    // The others see what is left on the body.
    let looks = world
        .told
        .iter()
        .rev()
        .find_map(|(_, answer)| match answer {
            Answer::Looks { who: 0, looks } => Some(looks.clone()),
            _ => None,
        });
    let looks = looks.unwrap();
    assert_eq!((looks.guns, looks.worn.gear.len()), ([None, None], 2));
    let home = world.store.leave(0, &mut world.raid).unwrap();
    assert!(home.is_none(), "nobody who is dead takes anything home");
}

#[test]
fn whoever_leaves_while_taking_takes_what_they_have_and_no_more() {
    let mut world = two().with_a_body();
    let bandage = world.has(0, "bandage");
    world.ask(0, [Ask::Open(None)]);
    let steps = (0..STEP_RATE * 20).find(|_| {
        world.wait(1);
        world.raid.state().portals[0].is_some()
    });
    assert!(steps.is_some(), "there is no way out");
    world.ask(0, [Ask::Do(Deed::Across(bandage))]);
    let before = world.whole();
    let out = world.raid.state().portals[0].unwrap().position;
    world.raid.put_player(0, out);
    while world.raid.state().players.get(0).unwrap().is_there() {
        world.raid.step_all(&Commands::default());
    }
    // What they ask for on their way out is not heard any more.
    world.ask(0, [Ask::Do(Deed::Across(bandage))]);
    world.ask(1, [Ask::Open(None), Ask::Do(Deed::Across(bandage))]);
    let home = world.store.leave(0, &mut world.raid).unwrap().unwrap();
    assert!(home.stash.things().all(|(id, _)| id != bandage));
    assert_eq!(world.has(1, "bandage"), bandage);
    let mut both = world.whole();
    for (_, packed) in home.stash.things() {
        both.add_item(&packed.item);
    }
    assert_eq!(both, before);
    assert!(
        world.store.leave(0, &mut world.raid).unwrap().is_none(),
        "once"
    );
}

#[test]
fn whoever_gives_up_has_nothing_and_what_they_put_down_stays() {
    let mut world = two();
    let bandage = world.has(0, "bandage");
    world.ask(0, [Ask::Open(None), Ask::Do(Deed::Across(bandage))]);
    world.raid.give_up(0);
    world.seen[0] = None;
    world.wait(1);
    assert!(world.store.pack(0).is_none());
    world.ask(1, [Ask::Open(Some(Where::Friend(0)))]);
    assert_eq!(world.seen[1], None);
    world.ask(1, [Ask::Open(None)]);
    assert_eq!(world.sees(1, "bandage"), bandage);
}

#[test]
fn nobody_gets_at_what_is_far_away_or_belongs_to_another() {
    let mut world = two().with_a_body();
    let bandage = world.has(0, "bandage");
    let far = FLOOR + Vec3::new(6.0, 0.0, 0.0);
    world.raid.put_player(1, far);
    let body = Where::Body(0, 0);
    for at in [
        body,
        Where::Container(0),
        Where::Container(9),
        Where::Body(9, 0),
    ] {
        world.ask(1, [Ask::Open(Some(at))]);
        assert_eq!(world.seen[1], None, "{at:?}");
    }
    world.raid.put_player(1, stands(1));
    for at in [Where::Body(0, 1), Where::Friend(0), Where::Floor(3)] {
        world.ask(1, [Ask::Open(Some(at))]);
        assert_eq!(world.seen[1], None, "{at:?}");
    }
    world.ask(1, [Ask::Open(Some(body)), Ask::Do(Deed::Across(bandage))]);
    assert_eq!(world.store.open(1), Some(body));
    assert_eq!(world.has(0, "bandage"), bandage);
    // Whoever goes away has it no longer in front of them.
    world.wait(49);
    world.raid.put_player(1, far);
    let (_, first, _) = world.seen[1].clone().unwrap();
    let (first, _) = first.things().find(|(id, _)| *id >= 1 << 30).unwrap();
    world.ask(1, [Ask::Do(Deed::Across(first))]);
    assert_eq!(world.seen[1], None);
}

#[test]
fn a_new_game_is_told_everything_that_is_different() {
    let mut world = two();
    let bandage = world.has(0, "bandage");
    world.ask(
        0,
        [Ask::Open(None), Ask::Do(Deed::Across(bandage)), Ask::Close],
    );
    world.ask(0, [Ask::Open(Some(Where::Container(0)))]);
    let answers = world.store.again(0, &mut world.raid).unwrap();
    assert_eq!(world.store.open(0), None);
    let told = |is: &dyn Fn(&Answer) -> bool| answers.iter().any(|(_, answer)| is(answer));
    assert!(told(&|a| *a == Answer::Closed(5)), "it goes on from there");
    assert!(told(&|a| *a == Answer::Opened(0)));
    assert!(told(
        &|a| matches!(a, Answer::Floor(floor) if floor.things[0].id == bandage)
    ));
    assert!(told(&|a| matches!(a, Answer::Looks { who: 1, .. })));
    // With the numbers after that.
    world.ask(0, [Ask::Open(None)]);
    assert_eq!(world.sees(0, "bandage"), bandage);
}

/// What needs a part on a gun comes off with it, for whoever does it and whoever looks on.
#[test]
fn a_silencer_comes_off_with_what_it_sits_on() {
    let more = ["shurfire_prong", "shurfire_hush"];
    let mut world = World::new(vec![pack("mk4", &more), pack("g9", &[])]);
    let [gun, prong, hush] = ["mk4", more[0], more[1]].map(|kind| world.has(0, kind));
    let before = world.whole();
    world.ask(1, [Ask::Open(None)]);
    world.ask(
        0,
        [Ask::Open(None), Ask::Do(Deed::Fit { id: hush, on: gun })],
    );
    let is_on = |world: &World, id| {
        let stash = &world.store.pack(0).unwrap().stash;
        stash.fitted(gun).any(|(_, on, _)| on == id)
    };
    assert!(!is_on(&world, hush), "it needs the prong");
    let fit = |id| Ask::Do(Deed::Fit { id, on: gun });
    world.ask(0, [fit(prong), fit(hush)]);
    assert!(is_on(&world, prong) && is_on(&world, hush));
    world.compare();
    world.ask(0, [Ask::Do(Deed::Across(prong))]);
    world.compare();
    assert_eq!(world.sees(1, "shurfire_prong"), prong);
    assert_eq!(world.sees(1, "shurfire_hush"), hush);
    assert_eq!(world.whole(), before);
}

/// Four who do anything at all with anything, whether it is theirs or not.
#[test]
fn nothing_is_there_twice_whatever_is_asked() {
    let mut rng = Rng::new(11);
    let kinds = [
        "9mm",
        "9mm_hollow_point",
        "g9_magazine",
        "bandage",
        "medkit",
        "00_buck",
        "slug",
        "shurfire_prong",
        "shurfire_hush",
    ];
    let guns = ["g9", "bernard", "smg9", "mk16"];
    let packs = guns.map(|gun| pack(gun, &kinds));
    let mut world = World::new(packs.into()).with_a_body();
    // Somebody has to have seen all of it once.
    world.ask(
        0,
        [
            Ask::Open(Some(Where::Container(0))),
            Ask::Open(Some(Where::Body(0, 0))),
        ],
    );
    let mut done = BTreeMap::new();
    let before = world.whole();
    let mut did = [0; 5];
    for turn in 0..6000 {
        let who = rng.below(4) as u8;
        let ids: Vec<Id> = world
            .store
            .everything()
            .into_iter()
            .map(|(id, _)| id)
            .collect();
        let mut id = || ids[rng.below(ids.len() as u32) as usize];
        let (mut one, other) = (id(), id());
        // Every third time it is a gun or a magazine that they carry or see, or there would seldom be one.
        if turn % 3 == 0 {
            let name = ["bernard", "g9_magazine", "g9", "smg9"][rng.below(4) as usize];
            let near = world.find(who, name, false);
            one = near.or(world.find(who, name, true)).unwrap_or(one);
        }
        let mut any = |most: u32| rng.below(most) as u8;
        let place = match any(4) {
            0 => Place::Worn(Slot::ALL[usize::from(any(Slot::ALL.len() as u32))]),
            1 => Place::Fitted {
                to: other,
                at: any(15),
            },
            _ => Place::Tiles {
                grid: [Grid::Stash, Grid::Backpack, Grid::Vest][usize::from(any(3))],
                x: any(8),
                y: any(10),
                turned: any(2) > 0,
            },
        };
        let most = u16::from(any(20)) + 1;
        let round = ["9mm", "9mm_hollow_point", "00_buck", "slug"][usize::from(any(4))];
        let loads = if turn % 3 == 0 { 7 + any(6) } else { any(16) };
        let deed = match loads {
            0..=2 => Deed::Across(one),
            3 => Deed::Pack(one),
            4 => Deed::Flip(one),
            5 => Deed::Fit { id: one, on: other },
            6 => Deed::FitAt { id: one, place },
            7 => Deed::Fill {
                from: world.find(who, round, false).unwrap_or(other),
                to: one,
                most,
            },
            8 => Deed::Unload { id: one, most },
            9 => Deed::Load {
                kind: kind(round),
                to: one,
                most,
            },
            10 | 11 => Deed::Chamber {
                kind: kind(round),
                gun: one,
            },
            12 => Deed::Clear(one),
            _ => Deed::Put { id: one, place },
        };
        let ask = match any(24) {
            0 => Ask::Open(None),
            1 => Ask::Open(Some(Where::Container(0))),
            2 => Ask::Open(Some(Where::Body(0, 0))),
            3 => Ask::Open(Some(Where::Friend(any(4)))),
            4 => Ask::Close,
            _ => Ask::Do(deed.clone()),
        };
        let shown = format!("{turn}: {who} {ask:?}");
        let was = [who].map(|who| world.store.pack(who).map(|pack| pack.stash.clone()));
        world.ask(who, [ask.clone()]);
        world.compare();
        let is = [who].map(|who| world.store.pack(who).map(|pack| pack.stash.clone()));
        if let (Ask::Do(deed), true) = (&ask, was != is) {
            let which = match deed {
                Deed::Chamber { .. } => Some(0),
                Deed::Clear(_) => Some(1),
                Deed::Load { .. } => Some(2),
                Deed::Unload { .. } => Some(3),
                Deed::Fill { .. } => Some(4),
                _ => None,
            };
            did[which.unwrap_or(0)] += i32::from(which.is_some());
        }
        if turn % 7 == 0 {
            world.wait(1);
        }
        if turn == 4500 {
            world.kill_the_first();
            world.wait(1);
        }
        // Of every kind there is as much as ever, in guns, in magazines and beside them.
        let other = world.whole().beyond(&before);
        assert!(other.is_empty(), "{shown}: {other:?}");
        world.has_only_real_guns();
        *done.entry(world.seen.iter().flatten().count()).or_insert(0) += 1;
    }
    assert!(did.iter().all(|many| *many > 3), "{did:?}");
    assert!(done.len() > 3, "{done:?}");
}

#[test]
fn everything_comes_as_it_was_said_and_nonsense_does_no_harm() {
    let mut world = two();
    let gun = world.has(0, "g9");
    let place = Place::Fitted { to: gun, at: 2 };
    let asks = [
        Ask::Open(Some(Where::Body(3, 700))),
        Ask::Do(Deed::FitAt { id: 7, place }),
        Ask::Do(Deed::Load {
            kind: kind("9mm"),
            to: 1,
            most: 1,
        }),
        Ask::Use(9),
        Ask::Close,
    ];
    for ask in asks {
        let bytes = write(&ask);
        assert_eq!(read_ask(&bytes), Some(ask));
        for end in 0..bytes.len() {
            assert_eq!(read_ask(&bytes[..end]), None);
        }
    }
    assert_eq!(read_ask(&[b' '; MOST_ASKED + 1]), None);
    world.ask(0, [Ask::Open(None), Ask::Do(Deed::Across(gun)), Ask::Close]);
    world.ask(1, [Ask::Open(Some(Where::Container(0)))]);
    world.wait(100);
    assert!(world.told.len() > 5);
    for (_, answer) in &world.told {
        let bytes = write(answer);
        assert!(bytes.len() < 8000, "{}", bytes.len());
        assert_eq!(read_answer(&bytes).as_ref(), Some(answer));
    }
}

/// Two at one gun: whoever is first has its rounds, and the other is told so.
#[test]
fn two_who_unload_one_gun_have_its_shells_once() {
    let mut world = World::new(vec![pack("bernard", &["slug"]), pack("g9", &[])]);
    let gun = world.has(0, "bernard");
    let before = world.whole();
    world.ask(0, [Ask::Open(None), Ask::Do(Deed::Across(gun))]);
    world.ask(1, [Ask::Open(None)]);
    let unload = |most| Ask::Do(Deed::Unload { id: gun, most });
    for _ in 0..3 {
        world.ask(0, [unload(1)]);
        world.ask(1, [unload(1)]);
        world.compare();
        assert_eq!(world.whole(), before);
    }
    world.ask(1, [unload(u16::MAX), Ask::Do(Deed::Clear(gun))]);
    world.ask(0, [unload(u16::MAX), Ask::Do(Deed::Clear(gun))]);
    let item = |world: &World| {
        let all = world.store.everything().into_iter();
        let mut guns = all.filter(|(id, _)| *id == gun);
        guns.next().unwrap().1
    };
    assert_eq!((item(&world).count, item(&world).chamber), (0, None));
    assert_eq!(world.whole(), before);
    // Both want to have a round ready in it.
    let chamber = Ask::Do(Deed::Chamber {
        kind: kind("slug"),
        gun,
    });
    world.ask(0, [chamber.clone()]);
    world.ask(1, [chamber]);
    assert_eq!(item(&world).chamber, Some(kind("slug")));
    world.compare();
    assert_eq!(world.whole(), before);
}

/// Asked again after the line was cut, a deed is not done again.
#[test]
fn a_round_that_is_asked_for_twice_comes_out_once() {
    let mut world = World::new(vec![pack("bernard", &["slug"]), pack("g9", &[])]);
    let gun = world.has(0, "bernard");
    let before = world.whole();
    let asks = [
        (11, Ask::Open(None)),
        (12, Ask::Do(Deed::Clear(gun))),
        (13, Ask::Do(Deed::Unload { id: gun, most: 1 })),
        (
            14,
            Ask::Do(Deed::Chamber {
                kind: kind("slug"),
                gun,
            }),
        ),
    ];
    let shells = |world: &World| {
        world
            .store
            .pack(0)
            .unwrap()
            .stash
            .get(gun)
            .unwrap()
            .item
            .count
    };
    let first = shells(&world);
    for many in [2, 3, 3, 4, 4] {
        let answers = world.store.hear(0, &asks[..many], &mut world.raid);
        world.hears(answers.unwrap());
    }
    assert_eq!(shells(&world), first - 1);
    assert_eq!(world.whole(), before);
}
