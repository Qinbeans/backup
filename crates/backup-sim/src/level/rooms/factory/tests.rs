use std::collections::BTreeSet;

use super::*;
use crate::level::Paths;
use crate::player::BODY;

const SEEDS: u64 = 120;

/// Every place on the floors that a body fits on, apart from the tops of pumps and crates.
fn floors(level: &Level) -> Vec<Vec3> {
    let corners = (1..SIZE[0]).flat_map(|x| (1..SIZE[2]).map(move |z| (x, z)));
    let places = corners.flat_map(|(x, z)| [CHANNEL, GROUND, UPPER].map(|y| place([x, y, z])));
    let is_place = |at: &Vec3| !BODY.is_stuck(level, *at) && BODY.is_held(level, *at);
    places.filter(is_place).collect()
}

/// The places that can be reached, to look things up in.
fn reached(level: &Level) -> BTreeSet<[u32; 3]> {
    let paths = Paths::new(level, BODY);
    paths.places().map(bits).collect()
}

fn bits(at: Vec3) -> [u32; 3] {
    [at.x, at.y, at.z].map(f32::to_bits)
}

#[test]
fn everywhere_can_be_reached_whatever_the_seed() {
    for seed in 0..SEEDS {
        let level = factory(seed);
        assert!(!BODY.is_stuck(&level, level.spawn), "seed {seed}");
        let reached = reached(&level);
        for at in floors(&level).iter().chain(&level.arrivals.places) {
            assert!(reached.contains(&bits(*at)), "seed {seed}: {at:?}");
        }
    }
}

/// So that nobody is trapped: whichever door is shut, and whichever other one somebody stands
/// in, there is another way to everywhere.
#[test]
fn there_always_is_another_way() {
    let mut shut = BTreeSet::new();
    for seed in 0..60 {
        let level = factory(seed);
        let doors: Vec<(Cell, Cell)> = doors::openings().collect();
        let is_shut = |low: Cell| level.block(low).is_solid();
        let Some(closed) = doors.iter().position(|(low, _)| is_shut(*low)) else {
            panic!("seed {seed}: nothing is shut");
        };
        if !shut.insert(closed) {
            continue;
        }
        for (low, high) in doors.into_iter().filter(|(low, _)| !is_shut(*low)) {
            let mut level = level.clone();
            level.fill(low, high, Block::Crate);
            let reached = reached(&level);
            for at in &level.arrivals.places {
                assert!(reached.contains(&bits(*at)), "seed {seed}, {low:?}: {at:?}");
            }
        }
    }
    assert!(shut.len() > 10, "{shut:?}");
}

#[test]
fn the_seed_changes_the_details_and_not_the_layout() {
    assert_eq!(factory(1), factory(1));
    let (one, other) = (factory(1), factory(2));
    let differ = one.blocks().zip(other.blocks()).filter(|(a, b)| a != b);
    let count = differ.count();
    assert!((50..1500).contains(&count), "{count} blocks");
    for block in [Block::DeadLamp, Block::DyingLamp, Block::Crate] {
        let has = |level: &Level| level.blocks().any(|(_, b)| b == block);
        assert!((0..8).any(|seed| has(&factory(seed))), "{block:?}");
    }
}
