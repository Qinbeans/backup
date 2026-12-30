//! Looks for holes: whoever looks at something solid has to see something drawn there.

use backup_sim::level::collision::Body;
use backup_sim::level::rooms::{carpathia, dam, forest, quarry};
use backup_sim::level::{BLOCK_SIZE, Block, Cell, Level};
use backup_sim::player::{BODY, EYE_HEIGHT};
use backup_sim::utils::rng::Rng;
use backup_sim::utils::vec3::Vec3;

use super::faces::cross;
use super::{land, lift};
use crate::content::pack::Air;
use crate::render::level::{Lights, Material, each, is_large};

/// Whoever looks through a slit sees stone at most so far behind it, in metres.
const DEEP: f32 = 0.8;

/// Triangles by the square metres that they lie over.
struct Drawn {
    wide: usize,
    /// Each with whether it belongs to the ground.
    over: Vec<Vec<([Vec3; 3], bool)>>,
}

impl Drawn {
    fn of(level: &Level) -> Self {
        let [wide, _, long] = level
            .size()
            .map(|n| (n as f32 * BLOCK_SIZE).ceil() as usize + 2);
        let mut over = vec![Vec::new(); wide * long];
        // How they are lit does not matter.
        let lights = Lights::of(&Level::filled([1; 3], Block::Air), &Air::default());
        let all = crate::render::level::all(level, &lights).into_iter();
        let mut all: Vec<_> = all.map(|meshes| (meshes, false)).collect();
        if is_large(level) {
            let near = |square| (land::near::square(level, &lights, square), true);
            all.extend(each(&land::squares(level), near));
        }
        for (meshes, is_ground) in all {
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
                                over.push((three, is_ground));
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
        self.hits(from, to).any(|(_, is_front)| is_front)
    }

    /// Whether the back of something comes before all fronts, which means that one looks in below the
    /// ground there, as backs are not drawn.
    fn is_behind(&self, from: Vec3, to: Vec3) -> bool {
        let mut nearest = [f32::INFINITY; 2];
        for (far, is_front) in self.hits(from, to) {
            let nearest = &mut nearest[usize::from(is_front)];
            *nearest = nearest.min(far);
        }
        let [behind, front] = nearest;
        behind < f32::INFINITY && front - behind > DEEP / (to - from).length()
    }

    /// How far each triangle is on that way, as a part of it, and whether it is seen from its front.
    fn hits(&self, from: Vec3, to: Vec3) -> impl Iterator<Item = (f32, bool)> {
        let steps = ((to - from).length() * 5.0).ceil();
        let mut last = usize::MAX;
        (0..=steps as i32).flat_map(move |i| {
            let at = from.lerp(to, i as f32 / steps);
            let over = (at.z + 1.0) as usize * self.wide + (at.x + 1.0) as usize;
            let here = self.over.get(over).filter(|_| over != last);
            last = over;
            here.into_iter()
                .flatten()
                .filter_map(move |(three, is_ground)| {
                    hit(three, from, to).filter(|(_, is_front)| *is_ground || *is_front)
                })
        })
    }
}

fn hit([a, b, c]: &[Vec3; 3], from: Vec3, to: Vec3) -> Option<(f32, bool)> {
    let way = to - from;
    let normal = cross(*b - *a, *c - *a);
    let towards = way.dot(normal);
    if towards == 0.0 {
        return None;
    }
    let far = (*a - from).dot(normal) / towards;
    if !(0.0..=1.0).contains(&far) {
        return None;
    }
    let at = from + way * far;
    // Where two of them meet, both are hit. A millimetre is more than what is lost by rounding.
    let inside = |a: Vec3, b: Vec3| {
        let (edge, n) = (b - a, normal);
        let off = cross(edge, at - a).dot(n);
        off >= 0.0 || off * off < 1e-6 * edge.dot(edge) * n.dot(n)
    };
    let is_hit = inside(*a, *b) && inside(*b, *c) && inside(*c, *a);
    is_hit.then_some((far, towards < 0.0))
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

/// What was seen of the ground of a level.
#[derive(Default)]
struct Seen {
    looks: usize,
    /// Those that went through it: at which block, and from where.
    through: Vec<(Cell, Vec3)>,
    /// Those that came upon the back of it first.
    behind: Vec<(Cell, Vec3)>,
}

/// How much of the rock of a mountain is looked at, as there is very much of it.
const SHARE: f32 = 0.2;

/// Look at the ground from many places, wherever it meets something else or has a step of its own. On
/// a mountain that is done from below, too, and from where somebody stands.
fn look(level: &Level, seed: u64, is_mountain: bool) -> Seen {
    let mut seen = Seen::default();
    let drawn = Drawn::of(level);
    let mut rng = Rng::new(seed);
    let mut any = |low: f32, high: f32| low + (high - low) * (rng.below(1000) as f32 / 1000.0);
    let [wide, high, long] = level.size();
    for (x, z) in (4..wide - 4).flat_map(|x| (4..long - 4).map(move |z| (x, z))) {
        for y in 0..high - 1 {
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
            if is_mountain && !is_thing && any(0.0, 1.0) > SHARE {
                continue;
            }
            for _ in 0..if is_thing { 40 } else { 1 } {
                let target = Vec3::new(
                    (x as f32 + any(-0.2, 1.2)) * BLOCK_SIZE,
                    (y as f32 + 1.0) * BLOCK_SIZE - 0.05,
                    (z as f32 + any(-0.2, 1.2)) * BLOCK_SIZE,
                );
                let below = if is_mountain { -2.0 } else { 0.4 };
                let from = target + Vec3::new(any(-3.0, 3.0), any(below, 2.0), any(-3.0, 3.0));
                let direction = (target - from).normalized();
                if is_mountain {
                    let eyes = [0.35, 1.1, EYE_HEIGHT][(any(0.0, 2.99)) as usize];
                    let stands = stands(level, from, eyes);
                    for eye in stands
                        .into_iter()
                        .chain(is_open(level, from).then_some(from))
                    {
                        seen.looks += 1;
                        let further = target + (target - eye).normalized() * 3.0;
                        if drawn.is_behind(eye, further) {
                            seen.behind.push(([x, y, z], eye));
                        }
                    }
                }
                let Some(deep) = deep(level, from, direction) else {
                    continue;
                };
                seen.looks += 1;
                if !drawn.is_seen(from, deep) {
                    seen.through.push(([x, y, z], from));
                }
            }
        }
    }
    seen
}

/// Whether nothing is near a place in the air.
fn is_open(level: &Level, at: Vec3) -> bool {
    let side = |i: i32| (i % 3 - 1) as f32 * 0.4;
    let mut around = (0..27).map(|i| at + Vec3::new(side(i), side(i / 3), side(i / 9)));
    around.all(|at| !level.block_at(at).is_solid())
}

/// The eyes of somebody who stands or lies on the ground below or above a place, if there is room.
fn stands(level: &Level, near: Vec3, eyes: f32) -> Option<Vec3> {
    let body = Body {
        height: eyes + BODY.height - EYE_HEIGHT,
        ..BODY
    };
    let row = (near.y / BLOCK_SIZE).round();
    let mut rows = (-6..=6).map(|up| Vec3::new(near.x, (row + up as f32) * BLOCK_SIZE, near.z));
    let feet = rows.find(|at| !body.is_stuck(level, *at) && body.is_held(level, *at))?;
    Some(feet + Vec3::new(0.0, eyes + lift(level, feet).max(0.0), 0.0))
}

#[test]
fn the_sky_is_not_seen_through_the_ground() {
    for (seed, level) in [forest(1), forest(3), dam(1)].iter().enumerate() {
        let Seen { looks, through, .. } = look(level, seed as u64, false);
        let first = &through[..through.len().min(12)];
        assert!(looks > 1_000, "{seed}: {looks}");
        assert!(
            through.is_empty(),
            "{seed}: {} of {looks}: {first:?}",
            through.len()
        );
    }
}

/// Its rock faces, what is built on its slopes, and the roofs there. The first is the seed of a raid in
/// which holes were seen.
#[test]
fn nor_through_the_mountain() {
    for seed in [10287017554493883304, 2] {
        is_whole(&carpathia(seed), seed);
    }
}

/// Its rock faces and screes, and the mines from inside.
#[test]
fn nor_through_the_quarry() {
    is_whole(&quarry(2), 2);
}

fn is_whole(level: &Level, seed: u64) {
    let seen = look(level, seed, true);
    let (through, behind) = (seen.through.len(), seen.behind.len());
    println!("{seed}: {through} and {behind} of {}", seen.looks);
    let first = &seen.behind[..behind.min(12)];
    assert!(seen.looks > 100_000, "{}", seen.looks);
    assert!(through == 0, "{seed}: {through}: {:?}", seen.through);
    // A look along an edge can go wrong by less than a millimetre.
    assert!(behind * 20_000 < seen.looks, "{seed}: {behind}: {first:?}");
}
