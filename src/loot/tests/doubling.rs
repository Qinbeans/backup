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
    assert_eq!(
        world.find(1, "medkit", true),
        None,
        "nobody has looked through the backpack"
    );
    assert!(
        !unknown.contains(&medkit),
        "and nobody says that there is something"
    );
    let gun = world.sees(1, "bernard");
    assert!(!unknown.contains(&gun), "one sees that");
    world.ask(1, [Ask::Do(Deed::Across(medkit))]);
    assert_eq!(world.find(1, "medkit", false), None, "it is not found yet");
    world.wait(48 * 6);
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
    let home = home.unwrap().stash;
    assert_eq!(home.things().count(), 0, "nothing of theirs was secured");
}

/// Four rifles and their magazines are on the body of whoever carried them, on as many rows as that takes, and somebody
/// without a pack can put on theirs and take all of it.
#[test]
fn the_largest_pack_is_found_on_a_body_with_all_that_was_in_it() {
    let heavy = crate::storage::packed::four_rifles(Stash::new(ROOM));
    let mut world = World::new(vec![heavy, pack("g9", &[])]);
    let small = world.has(1, "backpack");
    world.ask(
        1,
        [Ask::Open(None), Ask::Do(Deed::ThrowAway(small)), Ask::Close],
    );
    let before = world.whole();
    world.kill_the_first();
    world.wait(1);
    assert_eq!(world.whole(), before);
    world.ask(1, [Ask::Open(Some(Where::Friend(0)))]);
    world.wait(48 * 13);
    let big = world.sees(1, "expedition_pack");
    // One can look into it where it lies, and it goes with all that is in it.
    let first = world.sees(1, "mk4");
    let (_, there, _) = world.seen[1].clone().unwrap();
    assert_eq!(there.outermost(first).unwrap().0, big);
    world.ask(1, [Ask::Do(Deed::Across(big))]);
    assert_eq!(world.has(1, "expedition_pack"), big);
    for gun in ["mk4", "giselle", "hyna", "mk7"] {
        world.has(1, gun);
    }
    assert_eq!(world.find(1, "stanag_magazine", true), None);
    assert_eq!(world.whole(), before);
}

/// What is told of a bag that nobody has looked through is the same whether it is full or empty.
#[test]
fn nobody_is_told_what_is_in_a_bag_before_it_was_searched() {
    let mut world = World::new(vec![
        pack("g9", &["medkit", "bandage"]),
        pack("g9", &[]),
        pack("g9", &[]),
    ]);
    let bag = world.has(0, "backpack");
    let held = [world.has(0, "medkit"), world.has(0, "bandage")];
    world.kill_the_first();
    world.wait(1);
    let there = Where::Friend(0);
    world.ask(1, [Ask::Open(Some(there))]);
    let before = world.told.len();
    let seen = |world: &World, who: usize| {
        let (_, stash, unknown) = world.seen[who].clone().unwrap();
        let found = held.map(|id| stash.get(id).is_some() && !unknown.contains(&id));
        let says = held.iter().any(|id| unknown.contains(id));
        (
            stash.is_closed(bag),
            found.iter().filter(|is| **is).count(),
            says,
        )
    };
    assert_eq!(seen(&world, 1), (true, 0, false));
    let bytes = |answers: &[(Option<u8>, Answer)]| -> String {
        let all = answers.iter().map(|(_, answer)| write(answer));
        all.map(|bytes| String::from_utf8(bytes).unwrap()).collect()
    };
    assert!(
        !bytes(&world.told).contains("medkit"),
        "not even the kind is sent"
    );
    // It cannot be packed, which would tell whether it is empty, and nothing goes into it.
    let own = world.has(1, "backpack");
    let into = Place::Tiles {
        grid: Grid::Inside(bag),
        x: 3,
        y: 3,
        turned: false,
    };
    let gun = world.has(1, "g9");
    world.ask(
        1,
        [
            Ask::Do(Deed::Pack(bag)),
            Ask::Do(Deed::Put {
                id: gun,
                place: into,
            }),
        ],
    );
    assert_eq!((world.has(1, "g9"), world.has(1, "backpack")), (gun, own));
    // One after the other, and then the bag itself. Whoever comes sees what others have found.
    let mut steps = Vec::new();
    for _ in 0..48 * 12 {
        world.wait(1);
        world.compare();
        if steps.last() != Some(&seen(&world, 1)) {
            steps.push(seen(&world, 1));
        }
    }
    let wanted = [
        (true, 0, false),
        (true, 1, false),
        (true, 2, false),
        (false, 2, false),
    ];
    assert_eq!(steps, wanted);
    let found = world.told[before..].iter();
    let found =
        found.filter(|(_, answer)| matches!(answer, Answer::Found(id) if held.contains(id)));
    assert_eq!(found.count(), 2, "each is said once");
    world.ask(2, [Ask::Open(Some(there))]);
    assert_eq!(seen(&world, 2), (false, 2, false));
}

/// An empty one has to be searched too, and whoever puts it on or has packed it knows it.
#[test]
fn an_empty_bag_is_searched_too_and_ones_own_never() {
    let mut world = World::new(vec![
        pack("g9", &[]),
        pack("g9", &["medkit"]),
        pack("g9", &[]),
    ]);
    let (bag, own) = (world.has(0, "backpack"), world.has(1, "backpack"));
    let is_closed = |world: &World, who: usize, bag| {
        let (_, stash, _) = world.seen[who].as_ref().unwrap();
        stash.is_closed(bag)
    };
    world.kill_the_first();
    world.wait(1);
    world.ask(1, [Ask::Open(Some(Where::Friend(0)))]);
    assert!(is_closed(&world, 1, bag));
    // They change it for their own, unseen, and what they had packed is known to all.
    let on = Deed::Put {
        id: bag,
        place: worn_bag(),
    };
    world.wait(48 * 4);
    assert!(!is_closed(&world, 1, bag), "after a while it was searched");
    world.ask(1, [Ask::Do(on)]);
    world.ask(2, [Ask::Open(Some(Where::Friend(0)))]);
    for who in [1, 2] {
        assert!(!is_closed(&world, who, own) && !is_closed(&world, who, bag));
        world.sees(who as u8, "medkit");
    }
    world.compare();
}

/// Taken without a look, all of it is there at once, and it is no secret when it is put down again.
#[test]
fn a_bag_that_was_taken_unsearched_is_known() {
    let mut world = World::new(vec![pack("g9", &["medkit"]), pack("g9", &[])]);
    let before = world.whole();
    let (bag, medkit) = (world.has(0, "backpack"), world.has(0, "medkit"));
    world.kill_the_first();
    world.wait(1);
    world.ask(1, [Ask::Open(Some(Where::Friend(0)))]);
    world.wait(48 * 3);
    let Some((_, stash, unknown)) = &world.seen[1] else {
        panic!("it is not open");
    };
    if stash.is_closed(bag) && !unknown.contains(&bag) {
        assert_eq!(stash.get(medkit), None);
    }
    let on = Deed::Put {
        id: bag,
        place: worn_bag(),
    };
    world.ask(1, [Ask::Do(on)]);
    assert_eq!(world.has(1, "medkit"), medkit);
    world.compare();
    world.ask(1, [Ask::Close, Ask::Open(None), Ask::Do(Deed::Across(bag))]);
    world.compare();
    let (_, stash, unknown) = world.seen[1].as_ref().unwrap();
    assert!(!stash.is_closed(bag) && unknown.is_empty());
    assert_eq!(stash.held_in(bag).count(), 1);
    assert_eq!(world.whole(), before);
}

/// Mixed rounds and one ready to fire stay as they are in a bag that is dropped, taken by a friend, brought
/// home, saved, and sent.
#[test]
fn a_mixed_magazine_and_a_loaded_gun_come_home_in_a_bag() {
    use crate::online::things::{stash as stash_of, things};

    let mut full = pack("g9", &["bandage"]);
    let Locker {
        stash, catalogue, ..
    } = &mut full;
    let mix = vec![
        (kind("9mm"), 3),
        (kind("9mm_subsonic"), 2),
        (kind("9mm"), 4),
    ];
    let magazine = |mix| {
        let magazine = catalogue.new_item(&kind("g9_magazine"));
        catalogue.filled(&magazine, mix).unwrap()
    };
    let mixed = magazine(mix.clone());
    stash
        .add_anywhere(&mixed, Grid::Backpack, catalogue)
        .unwrap();
    let mut gun = catalogue.new_item(&kind("g9"));
    gun.chamber = Some(kind("9mm_subsonic"));
    let gun = stash.add_anywhere(&gun, Grid::Backpack, catalogue).unwrap();
    placeholders::fit_usual(stash, gun, catalogue).unwrap();
    assert!(stash.set_magazine(gun, Some(mixed.clone()), catalogue));

    let mut world = World::new(vec![full, pack("g9", &[])]);
    let before = world.whole();
    let bag = world.has(0, "backpack");
    let inside = |stash: &Stash| {
        let mut all = Vec::new();
        let bag = stash
            .things()
            .find(|(_, p)| p.item.kind == kind("backpack"));
        for (id, held) in stash.held_in(bag.unwrap().0) {
            all.push(held.item.clone());
            all.extend(stash.fitted(id).map(|(.., on)| on.item.clone()));
        }
        all.sort_by_key(|item| format!("{item:?}"));
        all
    };
    let had = inside(&world.store.pack(0).unwrap().stash);
    let loaded = |all: &[Item]| {
        all.iter()
            .filter(|item| item.layers == mixed.layers)
            .count()
    };
    assert_eq!(loaded(&had), 2);
    assert!(
        had.iter()
            .any(|item| item.chamber == Some(kind("9mm_subsonic")))
    );

    world.ask(0, [Ask::Open(None), Ask::Do(Deed::Across(bag)), Ask::Close]);
    let on = Deed::Put {
        id: bag,
        place: worn_bag(),
    };
    world.ask(1, [Ask::Open(None), Ask::Do(on), Ask::Close]);
    world.compare();
    assert_eq!(world.whole(), before);
    let pack = world.store.pack(1).unwrap().clone();
    assert_eq!(inside(&pack.stash), had);

    let folder = std::env::temp_dir().join(format!("backup-mixed-{}", uuid::Uuid::new_v4()));
    let mut home = Locker::of(&folder).unwrap();
    home.stash = Stash::new(placeholders::STASH_SIZE);
    home.bring_home(&pack).unwrap();
    assert_eq!(inside(&home.stash), had);
    // Taken off at home, and the bag lies there with all of it.
    let worn = home.stash.things().find(|(_, p)| p.place == worn_bag());
    let worn = worn.unwrap().0;
    home.stash.quick_move(worn, &home.catalogue).unwrap();
    home.save();
    let again = Locker::of(&folder).unwrap();
    assert_eq!(inside(&again.stash), had, "saved");
    let sent = serde_json::to_string(&things(&again, |_| true)).unwrap();
    let sent: Vec<crate::online::things::Thing> = serde_json::from_str(&sent).unwrap();
    let there = stash_of(&sent, &again.made, &again.catalogue).unwrap();
    assert_eq!(inside(&there), had, "sent");
    std::fs::remove_dir_all(folder).unwrap();
}

fn worn_bag() -> Place {
    Place::Worn(Slot::Backpack)
}

/// Where a thing that this player has or sees is.
fn place(world: &World, who: u8, id: Id) -> Option<Place> {
    let seen = world.seen[usize::from(who)].as_ref();
    let own = || Some(world.store.pack(who)?.stash.get(id)?.place);
    match seen {
        Some((_, stash, _)) => stash.get(id).map(|packed| packed.place),
        None => own(),
    }
}

#[test]
fn a_bag_is_put_down_and_whoever_takes_it_has_what_is_in_it() {
    let mut world = World::new(vec![
        pack("g9", &["medkit", "g9_magazine"]),
        pack("g9", &[]),
    ]);
    let before = (world.whole(), world.rounds());
    let (bag, medkit) = (world.has(0, "backpack"), world.has(0, "medkit"));
    let packed = place(&world, 0, medkit).unwrap();
    let all = world.store.pack(0).unwrap().grams();
    world.ask(0, [Ask::Open(None), Ask::Do(Deed::Across(bag)), Ask::Close]);
    world.wait(3);
    assert!(
        world.store.pack(0).unwrap().grams() < all,
        "that is off their back"
    );
    // The others see the bag, and are not told what is in it.
    let floor = world
        .told
        .iter()
        .rev()
        .find_map(|(_, answer)| match answer {
            Answer::Floor(floor) => Some(floor.stash()),
            _ => None,
        });
    let floor = floor.unwrap();
    assert!(floor.get(bag).is_some() && floor.get(medkit).is_none());
    // Instead of their own, which they leave there.
    let own = world.has(1, "backpack");
    let on = Deed::Put {
        id: bag,
        place: worn_bag(),
    };
    world.ask(1, [Ask::Open(None), Ask::Do(on), Ask::Close]);
    world.compare();
    assert_eq!(place(&world, 1, medkit), Some(packed), "on the same tiles");
    assert_eq!(world.store.pack(1).unwrap().stash.get(own), None);
    assert_eq!((world.whole(), world.rounds()), before);
    let magazines = world.store.pack(1).unwrap().stock().unwrap().magazines;
    assert_eq!(magazines.len(), 1, "their gun can be loaded with it");
}

#[test]
fn two_who_take_the_same_bag_at_once_have_it_once() {
    let mut world = World::new(vec![
        pack("g9", &["medkit"]),
        pack("g9", &["bandage"]),
        pack("g9", &[]),
    ]);
    let bag = world.has(0, "backpack");
    let medkit = world.has(0, "medkit");
    world.ask(0, [Ask::Open(None), Ask::Do(Deed::Across(bag)), Ask::Close]);
    world.ask(1, [Ask::Open(None)]);
    world.ask(2, [Ask::Open(None)]);
    let before = world.whole();
    // One takes something out of it, and both put it on.
    let on = || {
        let place = worn_bag();
        Ask::Do(Deed::Put { id: bag, place })
    };
    let into = Deed::Pack(medkit);
    world.ask(2, [Ask::Do(into), on(), Ask::Do(Deed::Across(medkit))]);
    world.ask(1, [on(), Ask::Do(Deed::Across(medkit)), on()]);
    world.compare();
    assert_eq!(world.whole(), before);
    let have = (1..3).filter(|who| place(&world, *who, bag) == Some(worn_bag()));
    assert_eq!(have.collect::<Vec<_>>(), [2]);
    // The same again, as after a connection that dropped, does nothing.
    let last = world.last[2];
    let asked = [(last - 2, Ask::Do(Deed::Pack(medkit))), (last - 1, on())];
    let answers = world.store.hear(2, &asked, &mut world.raid).unwrap();
    world.hears(answers);
    world.compare();
    assert_eq!(world.whole(), before);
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
fn whoever_gives_up_has_only_what_is_secured_and_what_they_put_down_stays() {
    let mut world = two();
    let bandage = world.has(0, "bandage");
    world.ask(0, [Ask::Open(None), Ask::Do(Deed::Across(bandage))]);
    world.raid.give_up(0);
    world.seen[0] = None;
    world.wait(1);
    let left = world.store.pack(0).unwrap();
    assert!(left.stash.things().all(|(_, p)| p.place.is_kept()));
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

/// What is secured stays with whoever dies, is on nobody else's screen, and comes home once.
#[test]
fn whoever_dies_keeps_what_is_secured_and_nobody_else_gets_it() {
    let mut victim = pack("g9", &["bandage"]);
    let Locker {
        stash, catalogue, ..
    } = &mut victim;
    let own = catalogue.new_item(&kind("tin"));
    let own = stash.add(own, Place::Worn(Slot::Container), catalogue);
    let inside = catalogue.new_item(&kind("medkit"));
    let refused = stash.add_anywhere(&inside, Grid::Container, catalogue);
    assert!(refused.is_err(), "it is larger than a tin");
    let hush = catalogue.new_item(&kind("bandage"));
    let kept = stash.add_anywhere(&hush, Grid::Container, catalogue);
    let secured = [own.unwrap(), kept.unwrap()];

    let mut world = World::new(vec![victim, pack("g9", &[])]);
    let before = world.whole();
    world.kill_the_first();
    world.ask(1, [Ask::Open(Some(Where::Friend(0)))]);
    world.wait(48 * 8);
    assert_eq!(world.whole(), before);
    let (seen, _) = world.store.sees(1).unwrap();
    assert!(secured.iter().all(|id| seen.get(*id).is_none()));
    let home = world.store.leave(0, &mut world.raid).unwrap().unwrap();
    let left: Vec<Id> = home.stash.things().map(|(id, _)| id).collect();
    assert_eq!(left, secured);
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
        "sling_bag",
        "tin",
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
                grid: match any(6) {
                    0 | 1 => Grid::Stash,
                    4 => Grid::Container,
                    2 => Grid::Backpack,
                    3 => Grid::Vest,
                    _ => Grid::Inside(other),
                },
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
        if turn % 5 == 0 {
            // The answer was lost, so they ask again.
            let again = [(world.last[usize::from(who)], ask.clone())];
            let answers = world.store.hear(who, &again, &mut world.raid).unwrap();
            world.hears(answers);
        }
        if turn % 97 == 0 {
            let answers = world.store.again(who, &mut world.raid).unwrap();
            world.hears(answers);
        }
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

/// As the list of a gun does it, and with everything asked for twice.
#[test]
fn a_gun_that_is_unloaded_loses_and_doubles_no_round() {
    let mut world = two();
    world.wait(60);
    let before = world.rounds();
    let (gun, magazine) = (world.has(0, "g9"), world.has(0, "g9_magazine"));
    let asks = [
        Ask::Open(None),
        Ask::Do(Deed::Across(magazine)),
        Ask::Do(Deed::Clear(gun)),
        Ask::Do(Deed::Clear(gun)),
        Ask::Close,
    ];
    let last = world.last[0];
    let asks: Vec<_> = (last + 1..).zip(asks).collect();
    world.last[0] += asks.len() as u32;
    for many in [3, asks.len(), asks.len()] {
        let answers = world.store.hear(0, &asks[..many], &mut world.raid);
        world.hears(answers.unwrap());
        assert_eq!(world.rounds(), before);
    }
    world.wait(60);
    assert_eq!(world.weapon(0, 0), Some(0), "nothing is left in it");
    assert_eq!(world.rounds(), before);
}

/// A grenade is one of those in the backpack until it leaves the hand. So the last of them cannot go
/// anywhere else before: it would fly, and still be there.
#[test]
fn what_is_about_to_be_thrown_cannot_be_put_away() {
    let mut own = pack("g9", &["g5", "bandage"]);
    let Locker {
        stash, catalogue, ..
    } = &mut own;
    let tin = catalogue.new_item(&kind("tin"));
    let _ = stash.add(tin, Place::Worn(Slot::Container), catalogue);
    let mut world = World::new(vec![own, pack("g9", &[])]);
    world.does(throws(), 60);
    assert_eq!(world.raid.state().players[0].grenades.held(), Some(0));

    let before = world.whole();
    let [grenade, bandage, bag] = ["g5", "bandage", "backpack"].map(|name| world.has(0, name));
    world.ask(0, [Ask::Open(None)]);
    world.does(throws(), 48 * 4);
    let into = |grid| Deed::Put {
        id: grenade,
        place: Place::Tiles {
            grid,
            x: 0,
            y: 0,
            turned: false,
        },
    };
    let ways = [
        into(Grid::Container),
        into(Grid::Stash),
        Deed::Across(grenade),
        Deed::ThrowAway(grenade),
        Deed::Across(bag),
    ];
    for way in ways {
        world.ask(0, [Ask::Do(way.clone())]);
        assert_eq!(world.has(0, "g5"), grenade, "{way:?}");
        assert_eq!(world.whole(), before, "{way:?}");
    }
    // Anything else goes where it is put, as ever.
    world.ask(0, [Ask::Do(Deed::Across(bandage))]);
    assert_eq!(world.sees(0, "bandage"), bandage);

    world.wait(60);
    world.ask(0, [Ask::Close]);
    assert_eq!(world.find(0, "g5", false), None, "it is thrown, and gone");
    world.wait(1);
    let there = world.store.everything();
    assert!(there.iter().all(|(_, item)| item.kind != kind("g5")));
}

/// Hold a grenade ready.
fn throws() -> Command {
    Command {
        throw: true,
        ..ahead()
    }
}
