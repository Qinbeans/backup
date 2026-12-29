//! What grows and lies around: a wood at the foot, single trees further up, and only stones at the top.

use super::ground::is_inside;
use super::{BLOCK_SIZE, Land, SIZE, middle};
use crate::level::rooms::terrain::{noise, rise};
use crate::level::{Block, Tree, TreeKind};
use crate::utils::rng::Rng;

/// Tries for each kind of thing.
const BOULDERS: usize = 1700;
const TREES: usize = 5200;
const DEAD: usize = 500;
const BUSHES: usize = 2600;
/// No tree stands higher than this, in metres, and from here on there are fewer.
const HIGHEST: f32 = 50.0;
const FEWER: f32 = 20.0;

/// A pine that is smaller than this many blocks has no shape.
const SMALLEST: i32 = 9;

fn somewhere(rng: &mut Rng) -> [i32; 2] {
    [0, 2].map(|axis: usize| rng.below(SIZE[axis] as u32) as i32)
}

/// Whether the ground is nowhere much higher or lower around a column.
fn is_calm(land: &Land, [x, z]: [i32; 2]) -> bool {
    let here = land.ground.high([x, z]);
    let mut around = (-2..=2).flat_map(|dz| (-2..=2).map(move |dx| [x + dx, z + dz]));
    around.all(|at| (land.ground.high(at) - here).abs() <= 2)
}

/// Rocks that have come down, more of them high up. Two of them never close a way.
pub fn boulders(land: &mut Land, rng: &mut Rng) {
    for _ in 0..BOULDERS {
        let at = somewhere(rng);
        let size = [2, 2].map(|least| least + rng.below(4) as i32);
        let (high, chance) = (2 + rng.below(4) as i32, rng.below(100) as i32);
        if !is_inside(at) || !land.is_free(at, size, 2) || !is_calm(land, at) {
            continue;
        }
        if chance > 14 + land.ground.high(at) / 2 {
            continue;
        }
        for dz in 0..size[1] {
            for dx in 0..size[0] {
                let ends = i32::from(dx == 0 || dx == size[0] - 1)
                    + i32::from(dz == 0 || dz == size[1] - 1);
                let less = if ends == 0 {
                    0
                } else {
                    rng.below(ends as u32 + 1) as i32
                };
                let [x, z] = [at[0] + dx, at[1] + dz];
                let y = land.ground.high([x, z]);
                land.level.fill(
                    [x, y, z],
                    [x + 1, y + (high - less).max(1), z + 1],
                    Block::Rock,
                );
            }
        }
        land.take(at, size);
    }
}

pub fn build(land: &mut Land, rng: &mut Rng) {
    for _ in 0..TREES {
        let (at, size) = (somewhere(rng), 10 + rng.below(9) as i32);
        let chance = rng.below(1000) as f32 / 1000.0;
        if !is_inside(at) {
            continue;
        }
        let up = land.ground.high(at) as f32 * BLOCK_SIZE;
        // They stand together, with open ground between.
        let wood = rise(0.38, 0.62, noise(middle(at), 38.0, 33));
        let grows = wood * (1.0 - rise(FEWER, HIGHEST, up));
        if chance < grows && land.is_free(at, [1, 1], 3) && is_calm(land, at) {
            // The wind keeps those further up small.
            let size = (size - (rise(FEWER, HIGHEST, up) * 6.0) as i32).max(SMALLEST);
            plant(land, TreeKind::Pine, at, size);
        }
    }
    for _ in 0..DEAD {
        let (at, size) = (somewhere(rng), 5 + rng.below(6) as i32);
        let up = land.ground.high(at) as f32 * BLOCK_SIZE;
        if (28.0..62.0).contains(&up) && land.is_free(at, [1, 1], 2) && is_calm(land, at) {
            plant(land, TreeKind::Dead, at, size);
        }
    }
    // Low and dense, in patches, up to where nothing grows any more.
    for _ in 0..BUSHES {
        let ([x, z], size) = (somewhere(rng), 2 + rng.below(3) as i32);
        let up = land.ground.high([x, z]) as f32 * BLOCK_SIZE;
        let thick = noise(middle([x, z]), 12.0, 32);
        if thick > 0.58 && up < 60.0 && land.is_free([x, z], [3, 3], 2) && is_calm(land, [x, z]) {
            plant(land, TreeKind::Spruce, [x + 1, z + 1], size);
            land.take([x, z], [3, 3]);
        }
    }
}

fn plant(land: &mut Land, kind: TreeKind, [x, z]: [i32; 2], size: i32) {
    let foot = [x, land.ground.high([x, z]), z];
    land.level.plant(Tree { kind, foot, size });
    land.take([x, z], [1, 1]);
}
