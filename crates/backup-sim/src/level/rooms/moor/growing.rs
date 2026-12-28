//! What grows and lies around. There is not much of it, as the wind takes the rest.

use super::ground::is_inside;
use super::{Land, SIZE, Spot, between, middle};
use crate::level::rooms::terrain::noise;
use crate::level::{Block, Tree, TreeKind};
use crate::utils::rng::Rng;

/// Tries for each kind of thing.
const BOULDERS: usize = 420;
const BUSHES: usize = 1500;
const DEAD: usize = 90;
/// Where trees have held out, how far around, and how many are tried there.
const COPSES: [(Spot, f32, usize); 5] = [
    ([36.0, 116.0], 10.0, 60),
    ([98.0, 158.0], 8.0, 40),
    ([150.0, 176.0], 10.0, 50),
    ([216.0, 132.0], 8.0, 36),
    ([222.0, 48.0], 8.0, 34),
];

fn somewhere(rng: &mut Rng) -> [i32; 2] {
    [0, 2].map(|axis: usize| rng.below(SIZE[axis] as u32) as i32)
}

/// Rocks on the slopes, more of them high up. Two of them never close a way.
pub fn boulders(land: &mut Land, rng: &mut Rng) {
    for _ in 0..BOULDERS {
        let at = somewhere(rng);
        let size = [2, 2].map(|least| least + rng.below(4) as i32);
        let (high, chance) = (2 + rng.below(4) as i32, rng.below(100) as i32);
        if !is_inside(at) || !land.is_free(at, size, 2) {
            continue;
        }
        if chance > 14 + land.ground.high(at) {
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
    for (spot, wide, tries) in COPSES {
        for _ in 0..tries {
            let [x, z] =
                spot.map(|n| ((n - wide) * 2.0) as i32 + rng.below(wide as u32 * 4) as i32);
            let size = 11 + rng.below(6) as i32;
            let is_near = between(spot, middle([x, z])) < wide;
            if is_near && land.is_free([x, z], [1, 1], 3) {
                plant(land, TreeKind::Pine, [x, z], size);
            }
        }
    }
    for _ in 0..DEAD {
        let (at, size) = (somewhere(rng), 5 + rng.below(6) as i32);
        if land.is_free(at, [1, 1], 2) && noise(middle(at), 26.0, 31) > 0.5 {
            plant(land, TreeKind::Dead, at, size);
        }
    }
    // Low and dense, in patches.
    for _ in 0..BUSHES {
        let ([x, z], size) = (somewhere(rng), 2 + rng.below(3) as i32);
        let thick = noise(middle([x, z]), 12.0, 32);
        if thick > 0.62 && land.is_free([x, z], [3, 3], 2) && land.even([x, z], [3, 3]).is_some() {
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
