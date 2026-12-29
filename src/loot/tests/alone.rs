//! What somebody does alone with what they find and have. Nothing gets lost or comes from nowhere.

use super::*;

fn done(deed: Deed) -> Ask {
    Ask::Do(deed)
}

/// What lies in front of the first player, by its numbers.
fn there(world: &World) -> Vec<(Id, String, u16)> {
    let (_, stash, _) = world.seen[0].as_ref().unwrap();
    let there = stash
        .things()
        .filter(|(_, packed)| backup_sim::stash::lies_there(packed.place));
    let there = there.map(|(id, packed)| (id, packed.item.kind.clone(), packed.item.count));
    there.collect()
}

/// The loose rounds of a kind that the first player has or sees.
fn loose(world: &World, name: &str) -> u16 {
    let stash = match &world.seen[0] {
        Some((_, stash, _)) => stash,
        None => &world.store.pack(0).unwrap().stash,
    };
    let all = stash.things().filter(|(_, p)| p.item.kind == kind(name));
    all.map(|(_, packed)| packed.item.count).sum()
}

fn loaded(world: &World, place: u8) -> backup_sim::player::Loaded {
    let hands = &world.raid.state().players[0].hands;
    hands.loaded(place).unwrap()
}

/// It stays there until somebody takes it, and nobody has to look for it again.
#[test]
fn what_was_found_is_found_when_somebody_comes_back() {
    let mut world = two().with_a_body();
    for at in [Where::Body(0, 0), Where::Container(0)] {
        world.ask(0, [Ask::Open(Some(at))]);
        let first = there(&world);
        let unknown = |world: &World| world.seen[0].as_ref().unwrap().2.len();
        assert_eq!(unknown(&world), first.len());
        world.wait(48);
        world.ask(0, [Ask::Close, Ask::Open(Some(at))]);
        assert_eq!(
            unknown(&world),
            first.len().saturating_sub(1),
            "one is known"
        );
        world.wait(48 * first.len());
        world.ask(0, [Ask::Close, Ask::Open(Some(at))]);
        assert_eq!((there(&world), unknown(&world)), (first.clone(), 0));
        let all = first.into_iter().map(|(id, ..)| done(Deed::ThrowAway(id)));
        world.ask(0, all);
        world.ask(0, [Ask::Close, Ask::Open(Some(at))]);
        assert!(there(&world).is_empty(), "it was emptied");
        world.ask(0, [Ask::Close]);
    }
}

#[test]
fn a_gun_that_is_found_can_be_used_and_remembers_what_is_in_it() {
    let mut world = two().with_a_body();
    world.ask(0, [Ask::Open(Some(Where::Body(0, 0)))]);
    world.wait(48 * 20);
    let gun = world.sees(0, "smg9");
    let place = Place::Worn(WEAPONS[1]);
    let rounds = world.rounds();
    world.ask(0, [done(Deed::Put { id: gun, place }), Ask::Close]);
    let left = loaded(&world, 1);
    assert!(left.chambered && (8..30).contains(&left.magazine.unwrap().rounds));
    // It is another gun without this, with the same rounds in it.
    let (part, _) = {
        let stash = &world.store.pack(0).unwrap().stash;
        let mut parts = stash.fitted(gun);
        let part = parts.find(|(.., p)| p.item.kind == kind("eyeotek_holo"));
        let (_, id, packed) = part.unwrap();
        (id, packed.item.kind.clone())
    };
    let asks = [Ask::Open(None), done(Deed::Across(part)), Ask::Close];
    world.ask(0, asks);
    assert_eq!(loaded(&world, 1), left);
    assert_eq!(world.rounds(), rounds);
}

#[test]
fn a_new_barrel_gives_back_the_round_that_does_not_fit_it() {
    let mut world = World::new(vec![pack("hyna", &["dna_300_barrel"]), pack("g9", &[])]);
    world.wait(60);
    assert!(loaded(&world, 0).chambered);
    let (barrel, gun) = (world.has(0, "dna_300_barrel"), world.has(0, "hyna"));
    let (before, rounds) = (loose(&world, "5_56"), world.rounds());
    let new = Deed::Fit {
        id: barrel,
        on: gun,
    };
    // The magazine has to go first, as it would not fit either.
    let stash = &world.store.pack(0).unwrap().stash;
    let (magazine, _) = stash.magazine_in(gun, &world.catalogue).unwrap();
    // So does what is on the muzzle, which is too narrow.
    let hider = world.has(0, "silentco_hider");
    let asks = [
        Ask::Open(None),
        done(Deed::Across(magazine)),
        done(Deed::Across(hider)),
        done(new),
        Ask::Close,
    ];
    world.ask(0, asks);
    assert!(!loaded(&world, 0).chambered);
    assert_eq!(loose(&world, "5_56"), before + 1);
    assert_eq!(world.rounds(), rounds);
}

/// Somebody with a Bernard that has a tube for eight.
fn with_a_long_tube() -> World {
    let mut pack = pack("bernard", &[]);
    let gun = pack.worn(WEAPONS[0]).unwrap();
    let (stash, tube) = (&mut pack.stash, kind("tony_tube"));
    placeholders::fit(stash, gun, "tube", &tube, &pack.catalogue).unwrap();
    let item = &stash.get(gun).unwrap().item;
    let full = pack.catalogue.filled(item, vec![(kind("00_buck"), 8)]);
    stash.set_loaded(gun, full.unwrap());
    World::new(vec![pack, super::pack("g9", &[])])
}

#[test]
fn a_full_tube_that_comes_off_gives_its_shells_back() {
    let mut world = with_a_long_tube();
    world.wait(60);
    let tube = world.has(0, "tony_tube");
    let gun = world.has(0, "bernard");
    let rounds = world.rounds();
    let holds = |world: &World| {
        let magazine = loaded(world, 0).magazine.unwrap();
        (magazine.holds, magazine.rounds)
    };
    let full = holds(&world);
    assert_eq!(full.0, 8);
    let before = loose(&world, "00_buck");
    world.ask(0, [Ask::Open(None), done(Deed::Across(tube)), Ask::Close]);
    assert_eq!(holds(&world), (5, 5));
    assert_eq!(loose(&world, "00_buck") - before, u16::from(full.1) - 5);
    assert_eq!(world.rounds(), rounds);
    // On again there is room in it, and nothing new.
    let on = Deed::Fit { id: tube, on: gun };
    world.ask(0, [Ask::Open(None), done(on), Ask::Close]);
    assert_eq!(holds(&world), (8, 5));
    assert_eq!(world.rounds(), rounds);
}

/// What nobody holds is settled before anybody can put a tube on it.
#[test]
fn a_longer_tube_on_a_gun_that_lies_there_fills_nothing() {
    let mut world = with_a_long_tube();
    world.wait(60);
    let (tube, gun) = (world.has(0, "tony_tube"), world.has(0, "bernard"));
    let rounds = world.rounds();
    let asks = [
        Ask::Open(None),
        done(Deed::Across(tube)),
        done(Deed::Across(gun)),
        Ask::Close,
        Ask::Open(None),
        done(Deed::Fit { id: tube, on: gun }),
        Ask::Close,
        Ask::Open(None),
        done(Deed::Across(gun)),
        Ask::Close,
    ];
    world.ask(0, asks);
    let magazine = loaded(&world, 0).magazine.unwrap();
    assert_eq!((magazine.holds, magazine.rounds), (8, 5));
    assert_eq!(world.rounds(), rounds);
}

#[test]
fn a_magazine_that_is_used_goes_back_with_what_is_left_in_it() {
    let mut world = World::new(vec![pack("g9", &["g9_magazine"]), pack("g9", &[])]);
    let (fire, reload) = (
        Command {
            fire: true,
            ..ahead()
        },
        Command {
            reload: true,
            ..ahead()
        },
    );
    world.wait(120);
    let rounds = world.rounds();
    for _ in 0..3 {
        world.does(fire, 2);
        world.wait(40);
    }
    // Written down before something is asked for.
    world.ask(0, [Ask::Close]);
    assert_eq!(world.rounds(), rounds - 3);
    world.does(reload, 3);
    world.wait(300);
    world.ask(0, [Ask::Open(None)]);
    let (_, stash, _) = world.seen[0].as_ref().unwrap();
    let mut things = stash.things();
    let is_it = |p: &&backup_sim::stash::Packed| {
        p.item.kind == kind("g9_magazine") && matches!(p.place, Place::Tiles { .. })
    };
    let (_, packed) = things.find(|(_, p)| is_it(p)).unwrap();
    assert_eq!(packed.item.count, 11, "one of them was in the gun already");
    assert_eq!(world.weapon(0, 0), Some(16));
    assert_eq!(world.rounds(), rounds - 3);
}

/// However far they are with it when they open the inventory.
#[test]
fn a_change_of_magazines_that_is_broken_off_makes_none() {
    for steps in (0..200).step_by(23) {
        let mut world = World::new(vec![pack("g9", &["g9_magazine"]), pack("g9", &[])]);
        world.wait(120);
        let (rounds, before) = (world.rounds(), world.whole());
        let reload = Command {
            reload: true,
            ..ahead()
        };
        world.does(reload, 3);
        world.wait(steps);
        for _ in 0..2 {
            world.ask(0, [Ask::Open(None)]);
            world.wait(5);
            world.ask(0, [Ask::Close]);
            world.wait(200);
        }
        world.ask(0, [Ask::Open(None)]);
        let magazine = kind("g9_magazine");
        let more = world.whole().beyond(&before);
        assert_eq!(more.get(&magazine), None, "{steps}: {more:?}");
        assert_eq!(world.rounds(), rounds, "{steps}");
    }
}

#[test]
fn what_is_done_by_hand_with_the_magazine_in_a_gun_counts_at_once() {
    let mut world = two();
    world.wait(60);
    let (full, rounds) = (world.weapon(0, 0).unwrap(), world.rounds());
    let magazine = world.has(0, "g9_magazine");
    world.ask(0, [Ask::Open(None), done(Deed::Across(magazine))]);
    assert_eq!(world.weapon(0, 0), Some(1), "only what is ready to fire");
    // It does not come back by itself, and not once it is left there.
    world.wait(60);
    world.ask(0, [Ask::Close]);
    world.wait(60);
    assert_eq!(world.weapon(0, 0), Some(1));
    let gun = world.has(0, "g9");
    let back = Deed::Fit {
        id: magazine,
        on: gun,
    };
    world.ask(0, [Ask::Open(None), done(back)]);
    assert_eq!(world.weapon(0, 0), Some(full));
    assert_eq!(world.rounds(), rounds);
}

/// A larger one that comes out needs other tiles than the one that went in had. It is never two, and
/// comes home even if there is no room for it.
#[test]
fn a_drum_that_comes_out_for_a_small_magazine_is_not_lost() {
    for is_full in [false, true] {
        let mut mine = pack("g9", &["g9_magazine"]);
        let gun = mine.worn(WEAPONS[0]).unwrap();
        let Locker {
            stash, catalogue, ..
        } = &mut mine;
        let drum = Item {
            count: 9,
            ..catalogue.new_item(&kind("g9_drum_magazine"))
        };
        stash.set_magazine(gun, Some(drum), catalogue);
        while is_full
            && let one = catalogue.new_item(&kind("bandage"))
            && stash.add_along(&one, catalogue).is_ok()
        {}
        let mut world = World::new(vec![mine, pack("g9", &[])]);
        world.wait(120);
        let (rounds, before) = (world.rounds(), world.whole());
        let reload = Command {
            reload: true,
            ..ahead()
        };
        world.does(reload, 3);
        world.wait(400);
        world.ask(0, [Ask::Open(None), Ask::Close]);
        assert_eq!(loaded(&world, 0).magazine.unwrap().holds, 15);
        let missing = world.whole().beyond(&before);
        let drum = missing.get("core:g9_drum_magazine").copied();
        assert_eq!(drum, is_full.then_some(-1), "{missing:?}");
        if !is_full {
            assert_eq!(world.rounds(), rounds);
        }
        world.raid.put_player(0, stands(0));
        let carrier = world.store.take_home(0, &world.raid);
        let home = carrier.stash.things();
        let home: Vec<_> = home.map(|(_, p)| p.item.kind.clone()).collect();
        for name in ["g9_drum_magazine", "g9_magazine"] {
            let many = home.iter().filter(|own| **own == kind(name)).count();
            assert_eq!(many, 1, "{is_full}: {name} in {home:?}");
        }
    }
}

/// With the gun in the hands, which has to know at once what is in it.
#[test]
fn a_tube_and_a_chamber_are_emptied_and_filled_by_hand() {
    let mut world = World::new(vec![pack("bernard", &["slug"]), pack("g9", &[])]);
    world.wait(60);
    let gun = world.has(0, "bernard");
    let before = world.whole();
    let inside = |world: &World| {
        let loaded = loaded(world, 0);
        (loaded.magazine.unwrap().rounds, loaded.ready())
    };
    let (full, ready) = inside(&world);
    assert!(full > 2 && ready.is_some());
    let shells = loose(&world, "00_buck");

    world.ask(0, [Ask::Open(None), done(Deed::Clear(gun))]);
    assert_eq!(inside(&world), (full, None));
    assert_eq!(loose(&world, "00_buck"), shells + 1);
    // It is empty because somebody wanted that, and the tube does not fill it again.
    world.ask(0, [Ask::Close]);
    world.wait(120);
    assert_eq!(inside(&world), (full, None));
    assert_eq!(world.whole(), before);

    let most = u16::MAX;
    let slug = |gun| Deed::Chamber {
        kind: kind("slug"),
        gun,
    };
    let asks = [
        Ask::Open(None),
        done(Deed::Unload { id: gun, most }),
        done(slug(gun)),
        // There is one in it already.
        done(slug(gun)),
        Ask::Close,
    ];
    let slugs = loose(&world, "slug");
    world.ask(0, asks);
    let (none, ready) = inside(&world);
    assert_eq!(none, 0);
    assert_eq!(ready, Some(placeholders::round(&kind("slug")).unwrap()));
    assert_eq!(loose(&world, "slug"), slugs - 1);
    assert_eq!(world.whole(), before);

    let load = |name: &str, most| {
        done(Deed::Load {
            kind: kind(name),
            to: gun,
            most,
        })
    };
    world.ask(
        0,
        [
            Ask::Open(None),
            load("00_buck", 2),
            load("slug", 1),
            Ask::Close,
        ],
    );
    let magazine = loaded(&world, 0).magazine.unwrap();
    assert_eq!(magazine.rounds, 3);
    assert_eq!(magazine.top(), ready, "the last in is the first out");
    assert_eq!(world.whole(), before);
}

/// A full magazine and one more.
#[test]
fn one_more_goes_into_the_chamber_of_a_full_gun() {
    let mut world = World::new(vec![pack("g9", &["9mm_hollow_point"]), pack("g9", &[])]);
    world.wait(60);
    let gun = world.has(0, "g9");
    let magazine = world.has(0, "g9_magazine");
    let before = world.whole();
    let rounds = |world: &World| world.weapon(0, 0).unwrap();
    let first = rounds(&world);
    let load = |kind: &str| Deed::Load {
        kind: super::kind(kind),
        to: magazine,
        most: u16::MAX,
    };
    world.ask(
        0,
        [Ask::Open(None), done(load("9mm_hollow_point")), Ask::Close],
    );
    let holds = u16::from(loaded(&world, 0).magazine.unwrap().holds);
    assert_eq!(rounds(&world), holds + 1);
    assert!(rounds(&world) > first);
    let other = Deed::Chamber {
        kind: kind("9mm_hollow_point"),
        gun,
    };
    world.ask(
        0,
        [
            Ask::Open(None),
            done(Deed::Clear(gun)),
            done(other),
            Ask::Close,
        ],
    );
    assert_eq!(rounds(&world), holds + 1);
    assert_eq!(world.whole(), before);
}

/// Shells that go in by hand one after another, and an inventory that is opened meanwhile.
#[test]
fn a_reload_that_is_broken_off_by_unloading_loses_no_shell() {
    for steps in (0..160).step_by(13) {
        let mut world = World::new(vec![pack("bernard", &["00_buck", "slug"]), pack("g9", &[])]);
        world.wait(60);
        let gun = world.has(0, "bernard");
        let before = world.whole();
        let take = |most| done(Deed::Unload { id: gun, most });
        world.ask(0, [Ask::Open(None), take(3), Ask::Close]);
        let reload = Command {
            reload: true,
            ..ahead()
        };
        world.does(reload, 3);
        world.wait(steps);
        world.ask(0, [Ask::Open(None), take(2), done(Deed::Clear(gun))]);
        world.wait(9);
        world.ask(0, [Ask::Close]);
        world.wait(200);
        world.ask(0, [Ask::Open(None), Ask::Close]);
        assert_eq!(world.whole(), before, "{steps}");
    }
}

#[test]
fn without_room_a_round_stays_where_it_is() {
    let mut mine = pack("bernard", &[]);
    let Locker {
        stash, catalogue, ..
    } = &mut mine;
    let one = catalogue.new_item(&kind("bandage"));
    while stash.add_along(&one, catalogue).is_ok() {}
    // In front of one there is room as well, unless that is full.
    while stash.add_anywhere(&one, Grid::Stash, catalogue).is_ok() {}
    let gun = mine.worn(WEAPONS[0]).unwrap();
    let before = mine.clone();
    let Locker {
        stash, catalogue, ..
    } = &mut mine;
    let unload = Deed::Unload { id: gun, most: 9 };
    let refused = unload.carry_out(&BTreeSet::new(), stash, catalogue);
    assert_eq!(refused, Err(backup_sim::stash::Refusal::NoRoom));
    stash.make_ready(gun, catalogue);
    let ready = stash.get(gun).unwrap().item.clone();
    assert!(ready.chamber.is_some());
    let clear = Deed::Clear(gun).carry_out(&BTreeSet::new(), stash, catalogue);
    assert_eq!(clear, Err(backup_sim::stash::Refusal::NoRoom));
    assert_eq!(stash.get(gun).unwrap().item, ready);
    let shells = |item: &Item| item.count + u16::from(item.chamber.is_some());
    assert_eq!(shells(&ready), shells(&before.stash.get(gun).unwrap().item));
}
