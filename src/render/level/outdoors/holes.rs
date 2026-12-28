//! Looks for holes: whoever looks at something solid has to see something drawn there.

use backup_sim::level::rooms::{dam, forest};
use backup_sim::level::{BLOCK_SIZE, Block, Level};
use backup_sim::utils::rng::Rng;
use backup_sim::utils::vec3::Vec3;

use super::faces::cross;
use crate::content::pack::Air;
use crate::render::level::{Lights, Material};

/// Triangles by the square metres that they lie over.
struct Drawn {
    wide: usize,
    over: Vec<Vec<[Vec3; 3]>>,
}

impl Drawn {
    fn of(level: &Level) -> Self {
        let [wide, _, long] = level
            .size()
            .map(|n| (n as f32 * BLOCK_SIZE).ceil() as usize + 2);
        let mut over = vec![Vec::new(); wide * long];
        // How they are lit does not matter.
        let lights = Lights::of(&Level::filled([1; 3], Block::Air), &Air::default());
        for (_, meshes) in crate::render::level::all(level, &lights) {
            for (_, arrays) in &meshes.0 {
                let at = |i: &u16| {
                    let at = &arrays.vertices[usize::from(*i) * 3..][..3];
                    Vec3::new(at[0], at[1], at[2])
                };
                for three in arrays.indices.chunks_exact(3) {
                    let three = [at(&three[0]), at(&three[1]), at(&three[2])];
                    let reach = |axis: usize| {
                        let all = three.map(|at| at[axis] + 1.0);
                        let low = all.iter().copied().fold(f32::INFINITY, f32::min);
                        let high = all.iter().copied().fold(0.0, f32::max);
                        // A bit more, as looks are followed in steps.
                        (low - 0.2).max(0.0) as usize..=(high + 0.2) as usize
                    };
                    for x in reach(0) {
                        for z in reach(2) {
                            if let Some(over) = over.get_mut(z * wide + x) {
                                over.push(three);
                            }
                        }
                    }
                }
            }
        }
        Self { wide, over }
    }

    /// Whether anything is drawn between `from` and `to`, seen from its front.
    fn is_seen(&self, from: Vec3, to: Vec3) -> bool {
        let steps = ((to - from).length() * 5.0).ceil();
        let mut last = usize::MAX;
        (0..=steps as i32).any(|i| {
            let at = from.lerp(to, i as f32 / steps);
            let over = (at.z + 1.0) as usize * self.wide + (at.x + 1.0) as usize;
            let is_new = over != last;
            last = over;
            let mut here = self.over.get(over).into_iter().flatten();
            is_new && here.any(|three| is_hit(three, from, to))
        })
    }
}

fn is_hit([a, b, c]: &[Vec3; 3], from: Vec3, to: Vec3) -> bool {
    let way = to - from;
    let normal = cross(*b - *a, *c - *a);
    let towards = way.dot(normal);
    if towards >= 0.0 {
        return false;
    }
    let far = (*a - from).dot(normal) / towards;
    let at = from + way * far;
    let inside = |a: Vec3, b: Vec3| cross(b - a, at - a).dot(normal) >= -1e-5;
    (0.0..=1.0).contains(&far) && inside(*a, *b) && inside(*b, *c) && inside(*c, *a)
}

/// Where a look from the open has got so deep into something solid that there is nothing but
/// that around it, if it ever does. What is drawn is within about a third of a metre of the
/// blocks, so a look may well pass through the corner of one.
fn deep(level: &Level, from: Vec3, direction: Vec3) -> Option<Vec3> {
    const STEP: f32 = 0.05;
    const NEAR: f32 = 0.4;
    let is_solid = |at| {
        let block = level.block_at(at);
        let is_seen_through = matches!(block, Block::Fence | Block::Brink);
        block.is_solid() && !block.is_tree() && !is_seen_through
    };
    let around = |at: Vec3| {
        let side = |i: i32| (i % 3 - 1) as f32 * NEAR;
        (0..27).map(move |i| at + Vec3::new(side(i), side(i / 3), side(i / 9)))
    };
    if around(from).any(is_solid) {
        return None;
    }
    // What is outside of the level counts as solid, and is not drawn.
    let [wide, _, long] = level.size().map(|n| n as f32 * BLOCK_SIZE - NEAR);
    let is_inside = |at: &Vec3| (NEAR..wide).contains(&at.x) && (NEAR..long).contains(&at.z);
    let mut along = (0..600)
        .map(|i| from + direction * (i as f32 * STEP))
        .take_while(is_inside);
    along.find(|at| around(*at).all(is_solid))
}

#[test]
fn the_sky_is_not_seen_through_the_ground() {
    let mut holes = Vec::new();
    let mut looked = 0;
    let levels = [forest(1), forest(3), dam(1)];
    for (seed, level) in levels.iter().enumerate() {
        let drawn = Drawn::of(level);
        let mut rng = Rng::new(seed as u64);
        let mut any = |low: f32, high: f32| low + (high - low) * (rng.below(1000) as f32 / 1000.0);
        let [wide, high, long] = level.size();
        for (x, z) in (4..wide - 4).flat_map(|x| (4..long - 4).map(move |z| (x, z))) {
            for y in 0..high - 1 {
                // Where the ground meets something else, or a step of its own.
                let is_ground = |x, y, z| level.block([x, y, z]).is_sloped();
                if !is_ground(x, y, z) || is_ground(x, y + 1, z) {
                    continue;
                }
                let around = [[1, 0], [-1, 0], [0, 1], [0, -1]];
                let is_same = |[dx, dz]: [i32; 2]| {
                    let (x, z) = (x + dx, z + dz);
                    is_ground(x, y, z) && level.block([x, y + 1, z]) == Block::Air
                };
                if around.into_iter().all(is_same) && level.block([x, y + 1, z]) == Block::Air {
                    continue;
                }
                // Only a few things stand there, so they are looked at from many sides.
                let is_thing = |[dx, dz]: [i32; 2]| {
                    [y, y + 1]
                        .into_iter()
                        .any(|y| Material::of(level.block([x + dx, y, z + dz])).is_some())
                };
                let is_thing = around.into_iter().chain([[0, 0]]).any(is_thing);
                for _ in 0..if is_thing { 40 } else { 1 } {
                    let target = Vec3::new(
                        (x as f32 + any(-0.2, 1.2)) * BLOCK_SIZE,
                        (y as f32 + 1.0) * BLOCK_SIZE - 0.05,
                        (z as f32 + any(-0.2, 1.2)) * BLOCK_SIZE,
                    );
                    let from = target + Vec3::new(any(-3.0, 3.0), any(0.4, 2.0), any(-3.0, 3.0));
                    let direction = (target - from).normalized();
                    let Some(deep) = deep(level, from, direction) else {
                        continue;
                    };
                    looked += 1;
                    if !drawn.is_seen(from, deep) {
                        holes.push((seed, [x, y, z], from));
                    }
                }
            }
        }
    }
    let first = &holes[..holes.len().min(12)];
    assert!(looked > 5_000, "{looked}");
    assert!(holes.is_empty(), "{} of {looked}: {first:?}", holes.len());
}
