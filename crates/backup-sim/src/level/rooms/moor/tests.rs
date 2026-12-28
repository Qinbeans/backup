use super::ground::{FENCE, cuts};
use super::*;
use crate::level::Paths;
use crate::player::{BODY, EYE_HEIGHT};
use crate::utils::angle::Turn;

const SEEDS: u64 = 3;

fn eye(at: Vec3) -> Vec3 {
    at + Vec3::new(0.0, EYE_HEIGHT, 0.0)
}

#[test]
fn it_is_the_same_for_a_seed_and_different_for_others() {
    // Never written out: they are too long for that.
    let (one, other) = (moor(1), moor(2));
    assert!(one == moor(1));
    assert!(one != other);
    assert_eq!(one.cars, other.cars, "the cars never move");
    assert_eq!(one.spawn, other.spawn);
    let chests = |level: &Level| {
        let all = level.containers.iter().map(|one| one.at());
        all.collect::<Vec<_>>()
    };
    assert_ne!(chests(&one), chests(&other));
}

/// It is larger than any other, and goes up and down.
#[test]
fn it_is_vast_and_not_flat() {
    let ground = Ground::new();
    let within = |spot: Spot| ground.high(cell(spot)) as f32 * BLOCK_SIZE;
    for top in [CAIRN, MAST, TOR] {
        assert!(within(top) > 16.0, "{top:?}: {}", within(top));
    }
    assert!(within([121.0, 78.0]) < 13.0, "the lane");
    assert!(within([60.0, 137.0]) < 7.0, "the valley");
}

/// Everything on the ground inside the fence, and every place where something is.
#[test]
fn all_of_it_can_be_reached_and_nobody_gets_out() {
    for seed in 0..SEEDS {
        let level = moor(seed);
        assert!(!BODY.is_stuck(&level, level.spawn), "seed {seed}");
        assert!(BODY.is_held(&level, level.spawn), "seed {seed}");
        let mut paths = Paths::new(&level, BODY);
        let edge = FENCE as f32 * BLOCK_SIZE;
        let [wide, _, long] = SIZE.map(|n| n as f32 * BLOCK_SIZE);
        for at in paths.places() {
            let is_in = (edge..wide - edge).contains(&at.x) && (edge..long - edge).contains(&at.z);
            assert!(is_in, "seed {seed}: got out to {at:?}");
        }
        let places = paths.places().count();
        assert!(places > 120_000, "seed {seed}: {places}");
        for spot in [
            GATE, SHELTER, BUTTS, CAIRN, MAST, VILLAGE, FOLD, TOR, BUNKERS[0], BUNKERS[1],
            BUNKERS[2],
        ] {
            let ground = Ground::new();
            let at = ground.stand(cell(spot));
            assert!(paths.stands(at, 3.0).is_some(), "seed {seed}: {spot:?}");
        }
        for at in &level.arrivals.places {
            assert!(!BODY.is_stuck(&level, *at), "seed {seed}: {at:?}");
            let far = paths.far(&level, *at, level.spawn);
            assert!(far.is_some(), "seed {seed}: {at:?}");
        }
        assert!(level.arrivals.places.len() > 40, "seed {seed}");
        for one in &level.containers {
            let mut all = paths.places();
            let is_near = all.any(|at| one.away(at).is_some_and(|away| away < 1.2));
            assert!(is_near, "seed {seed}: {} at {:?}", one.kind, one.at());
        }
        let count = |kind| {
            let all = level.containers.iter();
            all.filter(|one| one.kind == kind).count()
        };
        assert_eq!((count("chest"), count("gun_case")), (13, 5), "seed {seed}");
    }
}

/// Whoever is in a dug way is not seen from beside it, and gets along it from end to end.
#[test]
fn the_dug_ways_are_deep_and_lead_through() {
    let level = moor(1);
    let ground = Ground::new();
    let mut paths = Paths::new(&level, BODY);
    for cut in cuts() {
        let ends = [cut[0], cut[cut.len() - 1]].map(|spot| ground.stand(cell(spot)));
        let straight = (ends[0] - ends[1]).length();
        let far = paths.far(&level, ends[0], ends[1]);
        assert!(
            far.is_some_and(|far| far < straight * 1.4),
            "{cut:?}: {far:?}"
        );
    }
}

/// From no place one can see most of the others, not even from the tops.
#[test]
fn nobody_sees_all_of_it() {
    let level = moor(1);
    let paths = Paths::new(&level, BODY);
    let all: Vec<Vec3> = paths.places().step_by(331).collect();
    let mut most: (f32, Vec3) = (0.0, Vec3::ZERO);
    let mut shares = Vec::new();
    let tops = [CAIRN, MAST, TOR, BUNKERS[2], [166.0, 102.0], [92.0, 114.0]];
    let tops = tops.map(|spot| paths.stands(Ground::new().stand(cell(spot)), 4.0));
    for from in tops
        .into_iter()
        .flatten()
        .chain(all.iter().copied().step_by(7))
    {
        let seen = all
            .iter()
            .filter(|to| level.is_seen(eye(from), eye(**to)))
            .count();
        let share = seen as f32 / all.len() as f32;
        shares.push(share);
        if share > most.0 {
            most = (share, from);
        }
    }
    shares.sort_by(f32::total_cmp);
    println!("in the middle {:.0}%", shares[shares.len() / 2] * 100.0);
    println!("at most {:.0}% from {:?}", most.0 * 100.0, most.1);
    assert!(most.0 < 0.55, "{most:?}");
    // And yet there are long lines of sight.
    let ground = Ground::new();
    let ends = |z: f32| [[38.0, z], [200.0, z]].map(|spot| eye(ground.stand(cell(spot))));
    let lines = (67..90).filter(|z| {
        let [from, to] = ends(*z as f32);
        level.is_open(from, to)
    });
    let lines: Vec<i32> = lines.collect();
    println!("along the lane at {lines:?}");
    assert!(lines.len() >= 4, "along the lane at {lines:?}");
}

/// Pushing on wherever one happens to look, and jumping: nobody gets stuck, falls through the
/// ground or gets over the fence.
#[test]
fn nobody_gets_stuck_or_falls_through() {
    let level = moor(3);
    let mut rng = Rng::new(5);
    for &start in &level.arrivals.places {
        let mut at = start;
        for _ in 0..40 {
            let (sin, cos) = Turn(rng.below(65536) as u16).sin_cos();
            let jumps = rng.below(3) == 0;
            for step in 0..50 {
                for (axis, way) in [(0, sin), (2, cos)] {
                    (at, _) = BODY.stride(&level, at, axis, way * 0.09);
                }
                if jumps && step % 20 < 8 {
                    (at, _) = BODY.slide(&level, at, 1, 0.1);
                } else if !BODY.is_held(&level, at) {
                    (at, _) = BODY.slide(&level, at, 1, -0.08);
                }
                assert!(!BODY.is_stuck(&level, at), "stuck at {at:?}");
                assert!(at.y >= STREAM as f32 * BLOCK_SIZE - 0.01, "fell to {at:?}");
                let column = [at.x, at.z].map(|n| (n / BLOCK_SIZE) as i32);
                assert!(ground::is_within(column), "got out to {at:?}");
            }
        }
    }
}

#[test]
fn the_cars_stand_on_the_ground() {
    let level = moor(0);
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
    let level = moor(1);
    let from = eye(Ground::new().stand(cell([64.0, 24.0])));
    let hit = level.first_hit(from, Vec3::new(0.02, 0.05, -1.0).normalized());
    assert!(!hit.block.is_solid(), "{hit:?}");
}
