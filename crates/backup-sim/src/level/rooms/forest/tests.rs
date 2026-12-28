use super::*;
use crate::level::Paths;
use crate::level::collision::Body;
use crate::player::BODY;
use crate::utils::vec3::Vec3;

#[test]
fn it_is_the_same_for_a_seed_and_different_for_others() {
    assert_eq!(forest(4), forest(4));
    let (one, other) = (forest(1), forest(2));
    assert_eq!(one.spawn, other.spawn);
    let same = one.trees.iter().filter(|tree| other.trees.contains(tree));
    let same = same.count();
    assert!(same > 150 && same * 5 < one.trees.len() * 4, "{same}");
}

/// Somebody can stand on every bit of ground that is free, and gets there on foot.
#[test]
fn all_the_ground_can_be_reached() {
    let ground = Ground::new();
    // Right beside a tree there is no way past.
    let roomy = Body {
        half_width: 0.45,
        ..BODY
    };
    for seed in 0..8 {
        let level = forest(seed);
        assert!(!BODY.is_stuck(&level, level.spawn), "seed {seed}");
        assert!(BODY.is_held(&level, level.spawn), "seed {seed}");
        let paths = Paths::new(&level, BODY);
        let mut reached = vec![false; (SIZE[0] * SIZE[2]) as usize];
        for place in paths.places() {
            let [x, z] = cell([place.x, place.z]);
            let on_ground = place.y == corner_high(&ground, [x, z]) as f32 * BLOCK_SIZE;
            assert!(
                ground::from_edge([x, z]) > -1.5,
                "seed {seed}: up at {place:?}"
            );
            reached[(z * SIZE[0] + x) as usize] |= on_ground;
        }
        let mut open = 0;
        for z in 1..SIZE[2] {
            for x in 1..SIZE[0] {
                let around = [[x - 1, z - 1], [x, z - 1], [x - 1, z], [x, z]];
                let high = corner_high(&ground, [x, z]);
                let is_open = around.iter().all(|&[x, z]| {
                    ground::from_edge([x, z]) >= 0.0
                        && (high..high + 4).all(|y| level.block([x, y, z]) == Block::Air)
                });
                let at = [x, high, z].map(|n| n as f32 * BLOCK_SIZE);
                let place = Vec3::new(at[0], at[1], at[2]);
                if is_open && !roomy.is_stuck(&level, place) {
                    open += 1;
                    assert!(reached[(z * SIZE[0] + x) as usize], "seed {seed}: {at:?}");
                }
            }
        }
        // There is much more to walk on than what stands in the way.
        assert!(open > 14_000, "seed {seed}: {open}");
    }
}

fn corner_high(ground: &Ground, [x, z]: [i32; 2]) -> i32 {
    let around = [[x - 1, z - 1], [x, z - 1], [x - 1, z], [x, z]];
    let inside = around.into_iter().filter(|at| Ground::is_inside(*at));
    inside.map(|at| ground.high(at)).max().unwrap_or(0)
}

#[test]
fn one_gets_onto_the_tower_and_into_the_houses() {
    for seed in 0..6 {
        let level = forest(seed);
        let mut paths = Paths::new(&level, BODY);
        for (spot, up) in [(TOWER, buildings::TOWER_HIGH), (CABIN, 0), (RUIN, 0)] {
            let high = Ground::new().high(cell(spot)) + up;
            let to = Vec3::new(spot[0], high as f32 * BLOCK_SIZE, spot[1]);
            assert!(
                paths.places().any(|at| (at - to).length() < 1.0),
                "seed {seed}: {spot:?}"
            );
            let far = paths.far(&level, level.spawn, to).unwrap();
            assert!((20.0..140.0).contains(&far), "{spot:?}: {far}");
        }
    }
}

/// Pushing on wherever one happens to look, all through the forest.
#[test]
fn nobody_ever_gets_stuck_in_a_tree() {
    use crate::utils::angle::Turn;
    use crate::utils::rng::Rng;
    let level = forest(3);
    let mut rng = Rng::new(9);
    let mut touched = 0;
    for _ in 0..30 {
        let mut at = level.spawn;
        for _ in 0..60 {
            let (sin, cos) = Turn(rng.below(65536) as u16).sin_cos();
            for _ in 0..40 {
                for (axis, way) in [(0, sin), (2, cos)] {
                    let before = at;
                    let hit;
                    (at, hit) = BODY.stride(&level, at, axis, way * 0.09);
                    touched += u32::from(hit || (at - before)[2 - axis] != 0.0);
                    assert!(!BODY.is_stuck(&level, at), "stuck at {at:?}");
                }
                at = BODY.ground(&level, at).unwrap_or(at);
                while !BODY.is_held(&level, at) {
                    (at, _) = BODY.slide(&level, at, 1, -0.05);
                }
                assert!(!BODY.is_stuck(&level, at), "stuck at {at:?}");
            }
        }
    }
    assert!(touched > 1000, "{touched}");
}
