use std::sync::OnceLock;

use super::ground::{FENCE, is_within};
use super::lay::*;
use super::*;
use crate::level::Paths;
use crate::player::{BODY, EYE_HEIGHT};
use crate::utils::angle::Turn;

/// One of them, as each takes a while.
fn one() -> &'static Level {
    static ONE: OnceLock<Level> = OnceLock::new();
    ONE.get_or_init(|| moor(1))
}

fn land() -> &'static Ground {
    static LAND: OnceLock<Ground> = OnceLock::new();
    LAND.get_or_init(Ground::new)
}

fn stand(spot: Spot) -> Vec3 {
    land().stand(cell(spot))
}

fn eye(at: Vec3) -> Vec3 {
    at + Vec3::new(0.0, EYE_HEIGHT, 0.0)
}

fn high(spot: Spot) -> f32 {
    land().high(cell(spot)) as f32 * BLOCK_SIZE
}

#[test]
fn it_is_the_same_for_a_seed_and_different_for_others() {
    // Never written out: they are too long for that.
    let (one, other) = (one(), moor(2));
    assert!(*one == moor(1));
    assert!(*one != other);
    assert_eq!(one.cars, other.cars, "the cars never move");
    assert_ne!(one.spawn, other.spawn, "one starts at another gate");
    let chests = |level: &Level| {
        let all = level.containers.iter().map(|one| one.at());
        all.collect::<Vec<_>>()
    };
    assert_ne!(chests(one), chests(&other));
}

#[test]
fn it_is_vast_and_not_flat() {
    for top in CAIRNS.into_iter().chain([MAST]).chain(TORS) {
        assert!(high(top) > 16.0, "{top:?}: {}", high(top));
    }
    assert!(high(MAST) > 40.0, "the mast: {}", high(MAST));
    assert!(high(TOWN) < 14.0, "the town: {}", high(TOWN));
}

/// Everything on the ground inside the fence, and every place where something is.
#[test]
fn all_of_it_can_be_reached_and_nobody_gets_out() {
    for seed in [1, 2] {
        let level = if seed == 1 { one() } else { &moor(seed) };
        assert!(!BODY.is_stuck(level, level.spawn), "seed {seed}");
        assert!(BODY.is_held(level, level.spawn), "seed {seed}");
        let paths = Paths::new(level, BODY);
        let edge = FENCE as f32 * BLOCK_SIZE;
        let [wide, _, long] = SIZE.map(|n| n as f32 * BLOCK_SIZE);
        let places: Vec<Vec3> = paths.places().collect();
        for at in &places {
            let is_in = (edge..wide - edge).contains(&at.x) && (edge..long - edge).contains(&at.z);
            assert!(is_in, "seed {seed}: got out to {at:?}");
        }
        assert!(places.len() > 1_500_000, "seed {seed}: {}", places.len());
        let spots = GATES.into_iter().chain([TOWN, VILLAGE, SHELTER, BUTTS]);
        let spots = spots.chain(CAIRNS).chain([MAST]).chain(TORS).chain(FOLDS);
        for spot in spots.chain(BUNKERS.map(|(spot, _)| spot)) {
            let at = paths.stands(stand(spot), 4.0);
            assert!(at.is_some(), "seed {seed}: {spot:?}");
        }
        for at in &level.arrivals.places {
            assert!(!BODY.is_stuck(level, *at), "seed {seed}: {at:?}");
            assert!(paths.stands(*at, 0.6).is_some(), "seed {seed}: {at:?}");
        }
        assert!(level.arrivals.places.len() > 600, "seed {seed}");
        for at in &level.lookouts {
            let stands = paths.stands(*at, 0.8);
            assert!(
                stands.is_some_and(|to| (to.y - at.y).abs() < 0.6),
                "seed {seed}: {at:?}"
            );
        }
        assert!(
            level.lookouts.len() > 60,
            "seed {seed}: {}",
            level.lookouts.len()
        );
        for one in &level.containers {
            let is_near = places
                .iter()
                .any(|at| one.away(*at).is_some_and(|away| away < 1.2));
            assert!(is_near, "seed {seed}: {} at {:?}", one.kind, one.at());
        }
        let count = |kind| {
            let all = level.containers.iter();
            all.filter(|one| one.kind == kind).count()
        };
        assert_eq!((count("chest"), count("gun_case")), (28, 10), "seed {seed}");
        assert!(count("locker") >= 5 && count("shelf") >= 6, "seed {seed}");
    }
}

/// Whoever goes from one gate to the next, or into the town, finds a way that is not much longer
/// than the road.
#[test]
fn one_gets_from_everywhere_to_everywhere() {
    let level = one();
    let mut paths = Paths::new(level, BODY);
    let ends = [
        GATES[0], GATES[1], GATES[2], GATES[3], TOWN, MAST, CAIRNS[1],
    ];
    for from in ends {
        for to in ends {
            let (from, to) = (stand(from), stand(to));
            let [from, to] = [from, to].map(|at| paths.stands(at, 4.0).unwrap_or(at));
            let far = paths.far(level, from, to);
            let straight = (from - to).length();
            assert!(
                far.is_some_and(|far| far < straight * 1.7 + 12.0),
                "{from:?} to {to:?}: {far:?} for {straight}"
            );
        }
    }
}

#[test]
fn one_gets_into_the_rooms_of_the_town_and_onto_its_roofs() {
    let level = one();
    let paths = Paths::new(level, BODY);
    let [x, z] = TOWN;
    let y = high(TOWN);
    // In the hall of the station, on its upper floor, on its roof, in the grocery and its store.
    for (dx, dz, up) in [
        (-18.0, -9.0, 0.0),
        (-26.0, -9.0, 3.5),
        (-24.0, -14.0, 7.0),
        (16.0, -9.5, 0.0),
        (11.0, -18.0, 0.0),
        (16.0, -14.0, 4.0),
        (9.0, 13.5, 3.0),
    ] {
        let at = Vec3::new(x + dx, y + up, z + dz);
        let stands = paths.stands(at, 1.6);
        assert!(
            stands.is_some_and(|stands| (stands.y - at.y).abs() < 0.3),
            "{at:?}: {stands:?}"
        );
    }
}

/// Whoever is in a dug way gets along it from end to end.
#[test]
fn the_dug_ways_lead_through() {
    let level = one();
    let mut paths = Paths::new(level, BODY);
    for cut in CUTS {
        for two in cut.windows(2) {
            let ends = [two[0], two[1]].map(stand);
            let straight = (ends[0] - ends[1]).length();
            let far = paths.far(level, ends[0], ends[1]);
            assert!(
                far.is_some_and(|far| far < straight * 1.4),
                "{two:?}: {far:?}"
            );
        }
    }
}

/// From no place one can see most of the others, not even from the tops, and yet there are long
/// lines of sight, and tops that face each other.
#[test]
fn one_sees_far_and_never_all_of_it() {
    let level = one();
    let paths = Paths::new(level, BODY);
    let all: Vec<Vec3> = paths.places().step_by(1933).collect();
    let tops = CAIRNS.into_iter().chain([MAST]).chain(TORS);
    let tops: Vec<Vec3> = tops
        .filter_map(|spot| paths.stands(stand(spot), 5.0))
        .collect();
    let mut furthest = 0.0f32;
    for from in tops.iter().chain(all.iter().step_by(23)) {
        let seen = all.iter().filter(|to| level.is_seen(eye(*from), eye(**to)));
        let far: Vec<f32> = seen.map(|to| (*to - *from).length()).collect();
        let share = far.len() as f32 / all.len() as f32;
        assert!(share < 0.5, "{share} from {from:?}");
        furthest = far.into_iter().fold(furthest, f32::max);
    }
    assert!(furthest > 350.0, "{furthest}");
}

/// Whoever watches from a height sees some of the others over the open land, far off, and none sees
/// them all.
#[test]
fn heights_face_each_other() {
    let level = one();
    let all = &level.lookouts;
    let mut most = 0;
    for from in all {
        // Beyond that there is only haze.
        let far = |to: &&Vec3| (100.0..350.0).contains(&(**to - *from).length());
        let seen = all.iter().filter(far);
        let seen = seen
            .filter(|to| level.is_seen(eye(*from), eye(**to)))
            .count();
        most = most.max(seen);
        assert!(seen > 0, "{from:?} faces nobody");
    }
    assert!(
        most * 3 < all.len() * 2,
        "one of them sees {most} of {}",
        all.len()
    );
}

/// Pushing on wherever one happens to look, and jumping: nobody gets stuck, falls through the
/// ground or gets over the fence.
#[test]
fn nobody_gets_stuck_or_falls_through() {
    let level = one();
    let mut rng = Rng::new(5);
    let town = stand(TOWN);
    let from = level.arrivals.places.iter().copied();
    for start in from.chain(std::iter::repeat_n(town, 60)) {
        let mut at = start;
        for _ in 0..24 {
            let (sin, cos) = Turn(rng.below(65536) as u16).sin_cos();
            let jumps = rng.below(3) == 0;
            for step in 0..50 {
                for (axis, way) in [(0, sin), (2, cos)] {
                    (at, _) = BODY.stride(level, at, axis, way * 0.09);
                }
                if jumps && step % 20 < 8 {
                    (at, _) = BODY.slide(level, at, 1, 0.1);
                } else if !BODY.is_held(level, at) {
                    (at, _) = BODY.slide(level, at, 1, -0.08);
                }
                assert!(!BODY.is_stuck(level, at), "stuck at {at:?}");
                assert!(at.y >= STREAM as f32 * BLOCK_SIZE - 0.01, "fell to {at:?}");
                let column = [at.x, at.z].map(|n| (n / BLOCK_SIZE) as i32);
                assert!(is_within(column), "got out to {at:?}");
            }
        }
    }
}

#[test]
fn the_cars_stand_on_the_ground() {
    let level = one();
    for car in &level.cars {
        for part in car.uprights() {
            for (x, z) in [(0.0, 0.0), (0.4, 0.4), (-0.4, -0.4)] {
                let at = Vec3::new(part.foot.x + x, car.at.y + 0.1, part.foot.z + z);
                assert_eq!(level.block_at(at), Block::Air, "{:?} at {at:?}", car.kind);
                let under = level.block_at(at - Vec3::new(0.0, 0.2, 0.0));
                assert!(under.is_solid(), "{:?} over nothing at {at:?}", car.kind);
            }
        }
    }
}

/// A shot that leaves the moor does not leave a mark in the air.
#[test]
fn a_shot_over_the_fence_hits_nothing() {
    let from = eye(stand([64.0, 24.0]));
    let hit = one().first_hit(from, Vec3::new(0.02, 0.09, -1.0).normalized());
    assert!(!hit.block.is_solid(), "{hit:?}");
}
