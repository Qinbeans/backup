use super::*;
use crate::level::{CarKind, Paths};
use crate::player::BODY;
use crate::utils::angle::Turn;

const SEEDS: u64 = 6;

#[test]
fn it_is_the_same_for_a_seed_and_different_for_others() {
    // Never written out: they are too long for that.
    assert!(dam(4) == dam(4));
    let (one, other) = (dam(1), dam(2));
    assert!(one != other);
    let places = |level: &Level| level.cars.iter().map(|car| car.at).collect::<Vec<_>>();
    assert_eq!(places(&one), places(&other), "the cars never move");
    let begins: Vec<_> = (0..12).map(|seed| dam(seed).spawn.x).collect();
    assert!(begins.iter().any(|x| *x < 64.0) && begins.iter().any(|x| *x > 64.0));
}

/// One place in every room, and one between the cars all along the road.
#[test]
fn every_room_and_the_whole_road_can_be_reached() {
    let rooms = [
        [28, LAKE, 14],
        [228, LAKE, 14],
        [47, ROAD, 48],
        [209, ROAD, 48],
        [66, ROAD, 63],
        [190, ROAD, 63],
        [135, ROAD, 23],
        [126, GALLERY, 23],
        [63, GALLERY, 45],
        [193, GALLERY, 45],
        [67, GALLERY, 54],
        [189, GALLERY, 54],
        [128, TUNNEL, 52],
        [127, DECK, 72],
        [101, DECK, 79],
        [156, DECK, 80],
        [100, HALL, 80],
        [120, HALL, 80],
        [165, HALL, 80],
        [130, HALL, 88],
    ];
    for seed in 0..SEEDS {
        let level = dam(seed);
        assert!(!BODY.is_stuck(&level, level.spawn), "seed {seed}");
        assert!(BODY.is_held(&level, level.spawn), "seed {seed}");
        let mut paths = Paths::new(&level, BODY);
        let all: Vec<_> = paths.places().collect();
        for room in rooms {
            let to = place(room);
            assert!(
                all.iter().any(|at| (*at - to).length() < 1.6),
                "seed {seed}: {room:?}"
            );
        }
        for x in 18..238 {
            let is_here = |at: &&Vec3| at.x == x as f32 / 2.0 && at.y == 24.0 && at.z >= 18.0;
            assert!(
                all.iter().any(|at| is_here(&at)),
                "seed {seed}: road at {x}"
            );
        }
        for &at in &level.arrivals.places {
            assert!(!BODY.is_stuck(&level, at), "seed {seed}: {at:?}");
            assert!(BODY.is_held(&level, at), "seed {seed}: {at:?}");
            let far = paths.far(&level, at, level.spawn);
            assert!(
                far.is_some_and(|far| far < 190.0),
                "seed {seed}: {at:?} {far:?}"
            );
        }
    }
}

/// Nobody walks into the deep water, onto the rocks or into the valley.
#[test]
fn what_one_reaches_ends_at_the_parapets_and_the_deep_water() {
    for seed in 0..SEEDS {
        let level = dam(seed);
        for at in Paths::new(&level, BODY).places() {
            assert!(at.y >= HALL as f32 / 2.0, "seed {seed}: {at:?}");
            assert!(at.y <= ROAD as f32 / 2.0 + 2.0, "seed {seed}: {at:?}");
            let under = level.block_at(at - Vec3::new(0.0, 0.1, 0.0));
            assert_ne!(under, Block::Lake, "seed {seed}: {at:?}");
            // South of the dam there are only the towers, the hall and the terrace.
            let is_hall = at.y < ROAD as f32 / 2.0 - 5.5 && (45.0..85.0).contains(&at.x);
            let is_tower = at.z < 35.0;
            assert!(at.z <= 30.0 || is_hall || is_tower, "seed {seed}: {at:?}");
        }
    }
}

/// From the road and back up by another way: with any one of the five closed, all is still reached.
#[test]
fn there_is_always_another_way() {
    let ways = [
        [[72, 40, 61], [77, 53, 69]],
        [[179, 40, 61], [184, 53, 69]],
        [[120, 40, 24], [123, 53, 34]],
        [[99, 40, 37], [107, 53, 40]],
        [[149, 40, 56], [157, 53, 59]],
    ];
    let open = Paths::new(&dam(1), BODY).places().count();
    for [low, high] in ways {
        let mut level = dam(1);
        level.fill(low, high, Block::Concrete);
        let places = Paths::new(&level, BODY).places().count();
        // Only the stairs themselves are lost, and the ends of them.
        assert!(
            open > places && open - places < 90,
            "{low:?}: {places} of {open}"
        );
    }
}

/// Pushing on wherever one happens to look, and jumping onto whatever is there: nobody gets stuck,
/// and nobody gets away over the parapets, into the water or up onto the rocks.
#[test]
fn nobody_gets_stuck_or_falls_off() {
    let level = dam(3);
    let mut rng = Rng::new(5);
    let mut on_cars = 0;
    let roofs = level.cars.iter().map(|car| {
        let high = car.uprights().map(|part| part.top).fold(0.0, f32::max);
        Vec3::new(car.at.x, high, car.at.z)
    });
    let starts: Vec<_> = roofs
        .chain(level.arrivals.places.iter().copied())
        .chain([level.spawn])
        .collect();
    for start in starts {
        for _ in 0..4 {
            let mut at = start;
            for _ in 0..25 {
                let (sin, cos) = Turn(rng.below(65536) as u16).sin_cos();
                let jumps = rng.below(3) == 0;
                for step in 0..40 {
                    for (axis, way) in [(0, sin), (2, cos)] {
                        (at, _) = BODY.stride(&level, at, axis, way * 0.09);
                    }
                    if jumps && step % 20 < 8 {
                        (at, _) = BODY.slide(&level, at, 1, 0.1);
                    } else if !BODY.is_held(&level, at) {
                        (at, _) = BODY.slide(&level, at, 1, -0.08);
                    }
                    assert!(!BODY.is_stuck(&level, at), "stuck at {at:?}");
                    let is_down =
                        at.y < GALLERY as f32 / 2.0 - 0.1 && !(40.0..90.0).contains(&at.x);
                    assert!(at.y > 3.4 && !is_down, "fell to {at:?} from {start:?}");
                    let is_below = at.y < (LAKE - 2) as f32 / 2.0;
                    let is_out = at.z > 35.5 && !is_below;
                    assert!(!is_out, "got away to {at:?} from {start:?}");
                }
                on_cars += u32::from(level.surface(at) == crate::level::Surface::Metal);
            }
        }
    }
    assert!(on_cars > 50, "{on_cars}");
}

/// They stand apart, so that enemies get past them, and there is one of every kind.
#[test]
fn the_cars_stand_apart_and_on_the_ground() {
    let level = dam(0);
    for kind in CarKind::ALL {
        assert!(level.cars.iter().any(|car| car.kind == kind), "{kind:?}");
    }
    for (i, car) in level.cars.iter().enumerate() {
        for other in &level.cars[i + 1..] {
            for part in car.uprights() {
                for theirs in other.uprights() {
                    let away = theirs.nearest(part.nearest(theirs.foot));
                    let gap = part.nearest(away) - away;
                    let gap = Vec3::new(gap.x, 0.0, gap.z).length();
                    assert!(gap > 0.4, "{:?} and {:?}: {gap}", car.at, other.at);
                }
            }
        }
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
