//! What lies on the floor of a map before anybody comes.

use backup_sim::player::BODY;

use super::*;
use crate::content::pack::Lies;
use crate::content::{maps, papers};

/// What a new store tells of the floor: the number of the place, where that is, and what is there.
fn floors(store: &mut Store) -> Vec<Floor> {
    let mut raid = Raid::new(
        test_room(1),
        1,
        &book::loadout(&pack("g9", &[]), Stats::default()).unwrap(),
    );
    // As it is told once, to everybody.
    let told = store.step(&mut raid).unwrap();
    let floors = told.into_iter().filter_map(|(who, answer)| match answer {
        Answer::Floor(floor) if who.is_none() => Some(floor),
        _ => None,
    });
    floors.collect()
}

#[test]
fn a_paper_lies_now_and_then_on_its_own_map_and_nowhere_else() {
    const RAIDS: u64 = 25;
    for map in maps::all().iter().filter(|map| map.is_open()) {
        let level = map.build(3).unwrap();
        // How often each of them was there.
        let mut found = vec![0; map.lies.len()];
        for chance in 0..RAIDS {
            let store = Store::new(chance, None, &level).unwrap();
            let all = floors(&mut store.on(map, &level).unwrap());
            for floor in &all {
                let [thing] = &floor.things[..] else {
                    panic!("{}: {:?}", map.id, floor.things);
                };
                let kind = serde_json::to_value(thing).unwrap()["kind"].clone();
                let lies = map.lies.iter().position(|lies| {
                    lies.at.contains(&floor.at) && kind == placeholders::kind(&lies.item).unwrap()
                });
                found[lies.expect("it lies in one of its places")] += 1;
                let is_it = |paper: &papers::Paper| {
                    paper.item.starts_with(&format!("core:{}_", map.id))
                        && kind == placeholders::kind(&paper.item).unwrap()
                };
                assert!(
                    papers::all().unwrap().iter().any(is_it),
                    "{}: {kind}",
                    map.id
                );
            }
        }
        assert!(!found.is_empty(), "{}", map.id);
        for (lies, found) in map.lies.iter().zip(found) {
            assert!((1..=RAIDS / 2).contains(&found), "{}: {found}", lies.item);
        }
    }
}

#[test]
fn whoever_goes_there_finds_ground_below_them() {
    for map in maps::all().iter().filter(|map| map.is_open()) {
        for seed in 0..4 {
            let level = map.build(seed).unwrap();
            for [x, y, z] in map.lies.iter().flat_map(|lies| &lies.at) {
                let at = Vec3::new(*x, *y, *z);
                let is_free = !BODY.is_stuck(&level, at) && BODY.is_held(&level, at);
                assert!(is_free, "{}, {seed}: {at:?}", map.id);
            }
        }
    }
}

#[test]
fn whoever_finds_it_sees_what_it_is() {
    let mut world = World::new(vec![pack("g9", &[])]);
    let mut map = maps::all()[maps::Id::FIRST.number()].clone();
    map.lies = vec![Lies {
        item: "core:dam_blueprint".into(),
        loot: 100,
        // Beside the pillar that they stand in.
        at: vec![[FLOOR.x - 1.0, FLOOR.y, FLOOR.z]],
    }];
    world.store = world.store.on(&map, world.raid.level()).unwrap();
    world.ask(0, [Ask::Open(Some(Where::Floor(0)))]);
    world.wait(1);
    let (_, there, unknown) = world.seen[0].as_ref().unwrap();
    assert!(unknown.is_empty(), "nobody has to search the floor");
    let blueprint = placeholders::kind("core:dam_blueprint").unwrap();
    // Beside what they have with them.
    let mut kinds = there.things().map(|(_, one)| &*one.item.kind);
    assert!(kinds.any(|kind| kind == blueprint));
}
