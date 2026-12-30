//! What grows and lies around: scrub and dry trees on the land around the pit, and stones everywhere.

use super::ground::is_inside;
use super::lay::RIM;
use super::pit::Part;
use super::{Land, SIZE, middle};
use crate::level::rooms::terrain::noise;
use crate::level::{Block, Tree, TreeKind};
use crate::utils::rng::Rng;

/// Tries for each kind of thing.
const BOULDERS: usize = 2600;
const TREES: usize = 1500;
const BUSHES: usize = 7000;
/// A tree that is smaller than this many blocks has no crown.
const SMALLEST: i32 = 9;

fn somewhere(rng: &mut Rng) -> [i32; 2] {
    [0, 2].map(|axis: usize| rng.below(SIZE[axis] as u32) as i32)
}

/// Whether the ground is nowhere much higher or lower around a column.
fn is_calm(land: &Land, [x, z]: [i32; 2], most: i32) -> bool {
    let here = land.ground.high([x, z]);
    let mut around = (-2..=2).flat_map(|dz| (-2..=2).map(move |dx| [x + dx, z + dz]));
    around.all(|at| is_inside(at) && (land.ground.high(at) - here).abs() <= most)
}

/// What came off the faces. There is always a way past it.
pub fn boulders(land: &mut Land, rng: &mut Rng) {
    for _ in 0..BOULDERS {
        let at = somewhere(rng);
        let size = [2, 2].map(|least| least + rng.below(4) as i32);
        let (high, chance) = (2 + rng.below(4) as i32, rng.below(100));
        if !is_inside(at) || !land.is_free(at, size, 3) || !is_calm(land, at, 1) {
            continue;
        }
        let share = match land.ground.part(at) {
            Part::Road => 34,
            Part::Bottom => 60,
            Part::Around => 16,
            _ => 0,
        };
        if chance >= share {
            continue;
        }
        for (dx, dz) in (0..size[1]).flat_map(|z| (0..size[0]).map(move |x| (x, z))) {
            let ends =
                u32::from(dx == 0 || dx == size[0] - 1) + u32::from(dz == 0 || dz == size[1] - 1);
            let less = rng.below(ends + 1) as i32;
            let [x, z] = [at[0] + dx, at[1] + dz];
            let y = land.ground.high([x, z]);
            let top = y + (high - less).max(1);
            land.level.fill([x, y, z], [x + 1, top, z + 1], Block::Rock);
        }
        land.take(at, size);
    }
}

pub fn build(land: &mut Land, rng: &mut Rng) {
    let is_around = |land: &Land, at| {
        is_inside(at) && land.ground.part(at) == Part::Around && land.ground.high(at) < RIM + 10
    };
    // Low trees with a flat crown, two or three together, and some that have dried up.
    for _ in 0..TREES {
        let (at, size) = (somewhere(rng), SMALLEST + rng.below(3) as i32);
        let is_dead = rng.below(4) == 0;
        let stands = noise(middle(at), 19.0, 33) > 0.55;
        if stands && is_around(land, at) && land.is_free(at, [1, 1], 4) {
            match is_dead {
                true => plant(land, TreeKind::Dead, at, size - 3),
                false => plant(land, TreeKind::Pine, at, size),
            }
        }
    }
    // Scrub, in patches.
    for _ in 0..BUSHES {
        let ([x, z], size) = (somewhere(rng), 2 + rng.below(2) as i32);
        let thick = noise(middle([x, z]), 15.0, 32);
        let free = is_around(land, [x, z]) && land.is_free([x, z], [3, 3], 3);
        if thick > 0.46 && free && is_calm(land, [x, z], 2) {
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
