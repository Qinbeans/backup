//! The land around a level that goes on to all sides, up to where the fog hides it. It is made of
//! large squares, as nobody gets near it, and rises into hills, so that one sees no end of it.

use std::thread;

use backup_sim::level::{BLOCK_SIZE, Block, Level};
use backup_sim::utils::vec3::Vec3;

use super::super::meshes::Meshes;
use super::super::{Lights, Material};
use super::faces::{Faces, Lit};
use super::ground::is_top;

/// How wide its squares are, in blocks, how far it goes on, in squares, and how many of them are in
/// one group of meshes.
const WIDE: i32 = 16;
const OUT: i32 = 56;
const TOGETHER: i32 = 14;
/// How far it reaches below the edge of the level, in blocks, and how much lower it is there, in
/// metres. So no crack opens between the two.
const BELOW: i32 = 6;
const LOWER: f32 = 0.35;
/// How high the hills around it are, in metres, and how far out.
const HILLS: f32 = 15.0;
const HILLS_FROM: f32 = 14.0;
const HILLS_TO: f32 = 110.0;
/// How far a stream goes on, in metres.
const STREAM: f32 = 90.0;

/// How high a level is at its edge, wherever that is the nearest to a place, in blocks.
fn high(level: &Level, [x, z]: [i32; 2]) -> i32 {
    let [wide, tall, long] = level.size();
    let [x, z] = [x.clamp(0, wide - 1), z.clamp(0, long - 1)];
    let mut tops = (0..tall).rev().filter(|y| is_top(level, [x, *y, z]));
    tops.next().map_or(0, |y| y + 1)
}

fn hills(x: f32, z: f32) -> f32 {
    let one = (x * 0.043 + 1.3).sin() * (z * 0.037 + 0.4).sin();
    let two = (x * 0.091 - z * 0.063).sin() * 0.45;
    let small = (x * 0.21 + z * 0.17).sin() * (z * 0.24 - x * 0.11).sin() * 0.16;
    0.62 + one * 0.5 + two * 0.5 + small
}

/// A corner of the squares, so many blocks along x and z.
fn corner(level: &Level, [x, z]: [i32; 2]) -> Vec3 {
    let [wide, _, long] = level.size();
    let out = |n: i32, size: i32| (-n).max(n - size).max(0) as f32 * BLOCK_SIZE;
    let (dx, dz) = (out(x, wide), out(z, long));
    let away = dx.hypot(dz);
    // The lowest around it, so that it never looks out of the level.
    let around = [-WIDE, -WIDE / 2, 0, WIDE / 2, WIDE];
    let around = around
        .into_iter()
        .flat_map(|dz| around.map(|dx| [x + dx, z + dz]));
    let low = around.map(|at| high(level, at)).min().unwrap_or(0) as f32 * BLOCK_SIZE;
    let part = ((away - HILLS_FROM) / (HILLS_TO - HILLS_FROM)).clamp(0.0, 1.0);
    let part = part * part * (3.0 - 2.0 * part);
    let [x, z] = [x, z].map(|n| n as f32 * BLOCK_SIZE);
    // Further out, the edge matters less and less.
    let low = low + (8.0 - low) * part;
    let uneven = (x * 0.41 + z * 0.23).sin() * 0.5 * (away / 10.0).min(1.0);
    Vec3::new(
        x,
        low - LOWER + uneven.min(0.0) + part * HILLS * hills(x, z),
        z,
    )
}

fn cover(at: Vec3) -> Material {
    let patches = (at.x * 0.13).sin() + (at.z * 0.17 + at.x * 0.05).sin();
    match patches + (at.x * 0.61 + at.z * 0.53).sin() * 0.5 {
        n if n > 0.55 => Material::Earth,
        n if n < -1.55 => Material::Rock,
        _ => Material::Grass,
    }
}

pub fn around(level: &Level, lights: &Lights) -> Vec<Meshes> {
    if !level.goes_on {
        return Vec::new();
    }
    let [wide, _, long] = level.size();
    let from = -OUT * WIDE;
    let groups = |long: i32| (from..long - from).step_by((TOGETHER * WIDE) as usize);
    let groups: Vec<[i32; 2]> = groups(long)
        .flat_map(|z| groups(wide).map(move |x| [x, z]))
        .collect();
    let part = |[from_x, from_z]: [i32; 2]| {
        let mut meshes = Meshes::default();
        let faces = &mut Faces {
            lights,
            meshes: &mut meshes,
        };
        let steps = |from: i32| (0..TOGETHER).map(move |i| from + i * WIDE);
        for (x, z) in steps(from_z).flat_map(|z| steps(from_x).map(move |x| (x, z))) {
            let is_below = |n: i32, size: i32| n >= BELOW && n + WIDE <= size - BELOW;
            if is_below(x, wide) && is_below(z, long) {
                continue;
            }
            let ends = [[x, z], [x + WIDE, z], [x + WIDE, z + WIDE], [x, z + WIDE]];
            let [a, b, c, d] = ends.map(|at| corner(level, at));
            let cover = cover(a.lerp(c, 0.5));
            let up = Vec3::new(0.0, 1.0, 0.0);
            faces.quad(cover, [a, b, c, d], None, up, Lit::Part([1.0; 3]));
        }
        meshes.joined()
    };
    let each = groups.len().div_ceil(8).max(1);
    let mut all: Vec<Meshes> = thread::scope(|scope| {
        let work = groups
            .chunks(each)
            .map(|groups| scope.spawn(|| groups.iter().map(|at| part(*at)).collect::<Vec<_>>()));
        let working: Vec<_> = work.collect();
        let done = working.into_iter().map(|one| one.join());
        done.flat_map(|part| part.unwrap_or_else(|why| std::panic::resume_unwind(why)))
            .collect()
    });
    all.push(streams(level, lights));
    all.retain(|meshes| !meshes.0.is_empty());
    all
}

/// Where a stream leaves the level it goes on for a bit.
fn streams(level: &Level, lights: &Lights) -> Meshes {
    let [wide, _, long] = level.size();
    let mut meshes = Meshes::default();
    let mut faces = Faces {
        lights,
        meshes: &mut meshes,
    };
    for (x, way) in [(0, -1.0), (wide - 1, 1.0)] {
        for z in 0..long {
            let top = high(level, [x, z]);
            if level.block([x, top - 1, z]) != Block::Water {
                continue;
            }
            let y = top as f32 * BLOCK_SIZE + 0.1;
            let near = if way < 0.0 {
                0.0
            } else {
                wide as f32 * BLOCK_SIZE
            };
            let [from, to] = [z, z + 1].map(|z| z as f32 * BLOCK_SIZE);
            for i in 0..9 {
                let [near, far] = [i, i + 1].map(|i| near + way * STREAM * i as f32 / 9.0);
                let corners = [[near, from], [far, from], [far, to], [near, to]];
                let corners = corners.map(|[x, z]| Vec3::new(x, y, z));
                let up = Vec3::new(0.0, 1.0, 0.0);
                faces.quad(Material::Water, corners, None, up, Lit::Part([1.0; 3]));
            }
        }
    }
    meshes
}

#[cfg(test)]
mod tests {
    use backup_sim::level::rooms::{forest, moor};

    use super::*;
    use crate::content::pack::Air;

    #[test]
    fn it_begins_below_the_level_and_goes_far() {
        let level = moor(1);
        let [wide, ..] = level.size();
        for x in (0..wide).step_by(WIDE as usize) {
            let at = corner(&level, [x, 0]);
            assert!(at.y < high(&level, [x, 0]) as f32 * BLOCK_SIZE, "{at:?}");
        }
        let none = Lights::of(&Level::filled([1; 3], Block::Air), &Air::default());
        let all = around(&level, &none);
        let bounds = all.iter().map(Meshes::bounds);
        let low = bounds.map(|[low, _]| low[0]).fold(0.0, f32::min);
        assert!(low < -430.0, "{low}");
        assert!(around(&forest(1), &none).is_empty());
    }
}
