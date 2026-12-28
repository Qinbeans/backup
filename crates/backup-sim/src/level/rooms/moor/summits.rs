//! What stands on the tops, to be seen from all around.

use super::lay::{CAIRNS, MAST, TORS};
use super::{Land, Spot, cell};
use crate::level::Block;

/// How high the mast is, in blocks.
const MAST_HIGH: i32 = 26;

pub fn build(land: &mut Land) {
    CAIRNS.into_iter().for_each(|spot| cairn(land, spot));
    mast(land);
    TORS.into_iter().for_each(|spot| tor(land, spot));
}

/// Stones that somebody has piled up, and a low wall against the wind.
fn cairn(land: &mut Land, spot: Spot) {
    let [x, y, z] = land.corner(spot, [5, 5]);
    for (inset, high) in [(0, 2), (1, 4), (2, 6)] {
        let to = [x + 5 - inset, y + high, z + 5 - inset];
        land.level.fill([x + inset, y, z + inset], to, Block::Rock);
    }
    let low = [([x - 6, z + 9], [9, 1]), ([x - 6, z + 5], [1, 4])];
    for ([x, z], [wide, deep]) in low {
        land.level
            .fill([x, y, z], [x + wide, y + 2, z + deep], Block::Rock);
        land.take([x, z], [wide, deep]);
    }
    land.take([x, z], [5, 5]);
    land.keep(spot, 6.0);
}

/// A mast with a lamp that still comes on now and then, and the hut that belongs to it.
fn mast(land: &mut Land) {
    let [x, y, z] = land.corner(MAST, [3, 3]);
    let level = &mut land.level;
    let top = y + MAST_HIGH;
    level.fill([x, y, z], [x + 3, top - 6, z + 3], Block::Rail);
    level.fill([x + 1, y, z + 1], [x + 2, top, z + 2], Block::Pipe);
    level.fill([x, y, z], [x + 3, y + 1, z + 3], Block::Concrete);
    level.fill(
        [x + 1, top, z + 1],
        [x + 2, top + 1, z + 2],
        Block::DyingLamp,
    );
    for (x, z) in [(x, z), (x + 2, z), (x, z + 2), (x + 2, z + 2)] {
        level.fill([x, y, z], [x + 1, top - 6, z + 1], Block::Rust);
    }
    land.take([x, z], [3, 3]);
    let [x, z] = [x - 11, z - 3];
    let [to_x, to_z] = [x + 9, z + 8];
    let level = &mut land.level;
    level.fill([x, y - 1, z], [to_x, y, to_z], Block::Planks);
    level.fill([x, y, z], [to_x, y + 5, to_z], Block::Planks);
    level.fill([x + 1, y, z + 1], [to_x - 1, y + 5, to_z - 1], Block::Air);
    level.fill([x, y + 5, z], [to_x, y + 6, to_z], Block::Rust);
    level.fill([x + 3, y, to_z - 1], [x + 6, y + 4, to_z], Block::Air);
    level.fill([x, y + 2, z + 3], [x + 1, y + 4, z + 5], Block::Air);
    level.fill([x + 1, y, z + 1], [x + 5, y + 3, z + 2], Block::Machine);
    level.fill(
        [x + 6, y + 4, z + 1],
        [x + 7, y + 5, z + 2],
        Block::GreenLamp,
    );
    land.take([x - 1, z - 1], [11, 10]);
    land.keep(MAST, 8.0);
}

/// Rocks that stand close together.
fn tor(land: &mut Land, spot: Spot) {
    let [x, z] = cell(spot);
    let y = land.ground.high([x, z]);
    for (dx, dz, wide, deep, high) in [
        (-7, -5, 5, 4, 6),
        (1, -7, 6, 3, 4),
        (5, 1, 3, 6, 7),
        (-6, 4, 6, 3, 5),
    ] {
        let [x, z] = [x + dx, z + dz];
        land.level
            .fill([x, y, z], [x + wide, y + high - 1, z + deep], Block::Rock);
        land.level.fill(
            [x + 1, y + high - 1, z + 1],
            [x + wide - 1, y + high, z + deep - 1],
            Block::Rock,
        );
        land.take([x, z], [wide, deep]);
    }
    land.keep(spot, 6.0);
}
