use std::collections::BTreeSet;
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
    ONE.get_or_init(|| carpathia(1))
}

fn land() -> &'static Ground {
    static LAND: OnceLock<Ground> = OnceLock::new();
    LAND.get_or_init(Ground::new)
}

fn stand(spot: Spot) -> Vec3 {
    land().stand(cell(spot))
}

fn high(spot: Spot) -> f32 {
    land().high(cell(spot)) as f32 * BLOCK_SIZE
}

#[test]
fn it_is_the_same_for_a_seed_and_different_for_others() {
    // Never written out: they are too long for that.
    let (one, other) = (one(), carpathia(2));
    assert!(*one == carpathia(1));
    assert!(*one != other);
    assert_eq!(one.cars, other.cars, "the cars never move");
    assert_ne!(one.spawn, other.spawn, "one starts at another gate");
    assert_ne!(one.clouds, other.clouds);
}

/// What the clouds cover, and what they never do.
#[test]
fn it_is_high_enough_for_the_clouds() {
    for foot in GATES.into_iter().chain([VALLEY, YARD]) {
        assert!(
            (5.0..19.0).contains(&high(foot)),
            "{foot:?}: {}",
            high(foot)
        );
    }
    for within in [HUT, MIDDLE] {
        assert!((27.0..42.0).contains(&high(within)), "{}", high(within));
    }
    for above in [TOP, HORN] {
        assert!(high(above) > 62.0, "{above:?}: {}", high(above));
    }
    let tunnel = (TUNNEL + 6) as f32 * BLOCK_SIZE;
    let clouds = one().clouds.unwrap();
    for step in (0..60 * 60 * 20).step_by(300) {
        let [bottom, top] = clouds.at(step, 0.0).ends(stand(TOP));
        assert!(bottom >= tunnel && top < 56.0, "{bottom} to {top}");
    }
}

/// Everything on the ground inside the fence, and every place where something is.
#[test]
fn all_of_it_can_be_reached_and_nobody_gets_out() {
    for seed in [1, 2] {
        let level = if seed == 1 { one() } else { &carpathia(seed) };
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
        assert!(places.len() > 430_000, "seed {seed}: {}", places.len());
        let ways = PATHS.iter().chain(&ROADS[1..]).flat_map(|way| way.iter());
        let spots = GATES.into_iter().chain([VALLEY, MIDDLE, YARD, CAMP]);
        for spot in spots.chain(ways.copied()) {
            let at = paths.stands(stand(spot), 4.0);
            assert!(at.is_some(), "seed {seed}: {spot:?}");
        }
        let halls = [(HALL[0], WEST), (HALL[1], EAST)];
        for ([x, _], z) in halls {
            let at = Vec3::new(x, TUNNEL as f32 * BLOCK_SIZE, z);
            assert!(paths.stands(at, 1.5).is_some(), "seed {seed}: {at:?}");
        }
        for at in &level.arrivals.places {
            assert!(!BODY.is_stuck(level, *at), "seed {seed}: {at:?}");
        }
        assert!(level.arrivals.places.len() > 300, "seed {seed}");
        for at in &level.lookouts {
            assert!(paths.stands(*at, 0.8).is_some(), "seed {seed}: {at:?}");
        }
        assert!(
            (5..16).contains(&level.lookouts.len()),
            "seed {seed}: {}",
            level.lookouts.len()
        );
        for one in &level.containers {
            let mut places = places.iter();
            let is_near = places.any(|at| one.away(*at).is_some_and(|away| away < 1.2));
            assert!(is_near, "seed {seed}: {} at {:?}", one.kind, one.at());
        }
        let count = |kind| {
            let all = level.containers.iter();
            all.filter(|one| one.kind == kind).count()
        };
        assert_eq!((count("chest"), count("gun_case")), (19, 7), "seed {seed}");
    }
}

/// Whoever follows the ways gets everywhere without going much further than they do.
#[test]
fn the_ways_lead_through() {
    let level = one();
    let mut paths = Paths::new(level, BODY);
    for way in PATHS {
        let mut far = 0.0;
        for two in way.windows(2) {
            let ends = [two[0], two[1]].map(|spot| {
                let at = stand(spot);
                paths.stands(at, 4.0).unwrap_or(at)
            });
            let straight = (ends[0] - ends[1]).length();
            let long = paths.far(level, ends[0], ends[1]);
            assert!(
                long.is_some_and(|far| far < straight * 1.5 + 8.0),
                "{two:?}: {long:?} for {straight}"
            );
            far += long.unwrap_or(0.0);
        }
        assert!(far < 500.0, "{way:?}: {far}");
    }
}

/// From one mouth of the tunnel to the other, without going up on the mountain.
#[test]
fn the_tunnel_leads_through_the_mountain() {
    let level = one();
    let mut paths = Paths::new(level, BODY);
    let y = TUNNEL as f32 * BLOCK_SIZE;
    let ends = [Vec3::new(42.0, y, WEST), Vec3::new(322.0, y, EAST)];
    let ends = ends.map(|at| paths.stands(at, 6.0).unwrap_or(at));
    let far = paths.far(level, ends[0], ends[1]);
    assert!(far.is_some_and(|far| far < 330.0), "{far:?}");
}

/// Rick is very large. He has room in the middle of the camp, and gets out of it on every side.
#[test]
fn the_camp_has_room_and_three_ways_in() {
    let level = one();
    let large = crate::level::collision::Body {
        half_width: 0.49,
        height: 3.45,
    };
    let mut paths = Paths::new(level, large);
    let middle = stand(CAMP);
    assert!(level.is_guarded(middle) && !level.is_guarded(stand(TOP)));
    assert!(!level.lookouts.is_empty());
    for (dx, dz) in [(-16.0, 1.0), (18.0, -1.0), (2.0, -17.0)] {
        let out = stand([CAMP[0] + dx, CAMP[1] + dz]);
        let ends = [middle, out].map(|at| paths.stands(at, 4.0).unwrap_or(at));
        let far = paths.far(level, ends[0], ends[1]);
        assert!(far.is_some_and(|far| far < 34.0), "{dx} {dz}: {far:?}");
    }
    for at in &level.arrivals.places {
        assert!(!level.is_guarded(*at), "{at:?}");
    }
}

/// Pushing on wherever one happens to look, and jumping, over every edge there is: nobody gets
/// stuck, falls through the ground or over the fence, or into something that they cannot leave.
#[test]
fn whoever_falls_gets_away_again() {
    let level = one();
    let paths = Paths::new(level, BODY);
    let known: BTreeSet<[i32; 3]> = (paths.places())
        .map(|at| [at.x, at.y, at.z].map(|n| (n * 2.0).round() as i32))
        .collect();
    let is_known = |at: Vec3| {
        let [x, y, z] = [at.x, at.y, at.z].map(|n| (n * 2.0).round() as i32);
        let mut near = (-1..=1).flat_map(|dx| (-1..=1).map(move |dz| [x + dx, z + dz]));
        near.any(|[x, z]| (-1..=1).any(|dy| known.contains(&[x, y + dy, z])))
    };
    let mut rng = Rng::new(5);
    let mut fell = 0;
    for start in level.arrivals.places.iter().copied() {
        let mut at = start;
        for _ in 0..16 {
            let (sin, cos) = Turn(rng.below(65536) as u16).sin_cos();
            let jumps = rng.below(3) == 0;
            let before = at.y;
            for step in 0..60 {
                for (axis, way) in [(0, sin), (2, cos)] {
                    (at, _) = BODY.stride(level, at, axis, way * 0.09);
                }
                if jumps && step % 20 < 8 {
                    (at, _) = BODY.slide(level, at, 1, 0.1);
                } else if !BODY.is_held(level, at) {
                    (at, _) = BODY.slide(level, at, 1, -0.16);
                }
                assert!(!BODY.is_stuck(level, at), "stuck at {at:?}");
                let column = [at.x, at.z].map(|n| (n / BLOCK_SIZE) as i32);
                assert!(is_within(column), "got out to {at:?}");
            }
            fell += i32::from(at.y < before - 4.0);
        }
        // Down to where one can walk, however often one falls.
        let mut tries = 0;
        while !(BODY.is_held(level, at) && is_known(at)) {
            tries += 1;
            assert!(tries < 400, "no way on from {at:?}");
            let (sin, cos) = Turn(rng.below(65536) as u16).sin_cos();
            for _ in 0..40 {
                for (axis, way) in [(0, sin), (2, cos)] {
                    (at, _) = BODY.stride(level, at, axis, way * 0.09);
                }
                if !BODY.is_held(level, at) {
                    (at, _) = BODY.slide(level, at, 1, -0.16);
                }
            }
        }
    }
    assert!(fell > 40, "there are hardly any edges: {fell}");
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

/// From the top one sees the horn, and an enemy who stands in the clouds sees nobody on either.
#[test]
fn one_sees_far_above_the_clouds_and_not_within() {
    let level = one();
    let eye = |spot: Spot| stand(spot) + Vec3::new(0.0, EYE_HEIGHT, 0.0);
    let seen = level.lookouts.iter().filter(|at| {
        let from = **at + Vec3::new(0.0, EYE_HEIGHT, 0.0);
        let far = |to: &&Vec3| {
            let to = **to + Vec3::new(0.0, EYE_HEIGHT, 0.0);
            (from - to).length() > 60.0 && level.is_seen_by_enemies(from, to)
        };
        level.lookouts.iter().any(|to| far(&to))
    });
    assert!(seen.count() >= 2, "{:?}", level.lookouts);
    let mut within = one().clone();
    let mut clouds = within.clouds.unwrap();
    // While they are where the station in the middle is.
    let up = eye(MIDDLE);
    let step = (0..200_000).step_by(60).find(|step| {
        let [bottom, top] = clouds.at(*step, 0.0).ends(up);
        bottom < up.y - 3.0 && top > up.y + 3.0
    });
    clouds.go_to(step.unwrap());
    within.clouds = Some(clouds);
    let along = |far: f32| up + Vec3::new(-far, 0.0, 0.0);
    assert!(within.clouds_between(up, along(20.0)) > 19.0);
    assert!(!within.is_seen_by_enemies(up, along(12.0)));
}
