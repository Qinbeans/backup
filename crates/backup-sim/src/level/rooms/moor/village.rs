//! Houses of boards that nobody ever lived in, to practise in, along one street. And the fold: a
//! ring of stones where there used to be sheep.

use super::lay::{FOLDS, VILLAGE};
use super::{Land, Spot, cell};
use crate::level::Block;

/// Each house from the middle of the village on, in blocks: along x and z, its size, and whether
/// there is a roof on it.
const HOUSES: [([i32; 2], [i32; 2], bool); 6] = [
    ([-27, -20], [13, 10], true),
    ([-9, -21], [11, 11], false),
    ([7, -19], [14, 9], true),
    ([-25, 9], [12, 10], false),
    ([-7, 9], [13, 9], true),
    ([11, 10], [11, 10], false),
];
const HIGH: i32 = 6;

pub fn build(land: &mut Land) {
    let [x, z] = cell(VILLAGE);
    let y = land.ground.high([x, z]);
    for ([dx, dz], size, has_roof) in HOUSES {
        house(land, [x + dx, y, z + dz], size, dz > 0, has_roof);
    }
    // What lies in the street.
    for (dx, dz, wide, deep, high) in [
        (-13, -3, 2, 2, 2),
        (-11, -3, 2, 2, 4),
        (4, 3, 3, 2, 2),
        (19, -4, 2, 3, 2),
    ] {
        let [x, z] = [x + dx, z + dz];
        land.level
            .fill([x, y, z], [x + wide, y + high, z + deep], Block::Crate);
        land.take([x, z], [wide, deep]);
    }
    land.keep(VILLAGE, 16.0);
    FOLDS.into_iter().for_each(|spot| fold(land, spot));
}

/// A front to the street with a door and windows, and a way out at the back.
fn house(
    land: &mut Land,
    [x, y, z]: [i32; 3],
    [wide, deep]: [i32; 2],
    is_south: bool,
    has_roof: bool,
) {
    let [to_x, to_z] = [x + wide, z + deep];
    let level = &mut land.level;
    level.fill([x, y - 1, z], [to_x, y, to_z], Block::Planks);
    level.fill([x, y, z], [to_x, y + HIGH, to_z], Block::Planks);
    level.fill(
        [x + 1, y, z + 1],
        [to_x - 1, y + HIGH, to_z - 1],
        Block::Air,
    );
    let (front, back) = if is_south {
        (z, to_z - 1)
    } else {
        (to_z - 1, z)
    };
    // The front is higher than the rest, as on a stage.
    level.fill(
        [x, y + HIGH, front],
        [to_x, y + HIGH + 2, front + 1],
        Block::Planks,
    );
    let door = x + wide / 2 - 1;
    level.fill([door, y, front], [door + 3, y + 4, front + 1], Block::Air);
    level.fill([x + 2, y, back], [x + 5, y + 4, back + 1], Block::Air);
    for x in [x + 2, to_x - 4] {
        level.fill([x, y + 2, front], [x + 2, y + 4, front + 1], Block::Air);
    }
    let aside = (z + to_z) / 2;
    level.fill(
        [to_x - 1, y + 2, aside],
        [to_x, y + 4, aside + 2],
        Block::Air,
    );
    if has_roof {
        level.fill([x, y + HIGH - 1, z], [to_x, y + HIGH, to_z], Block::Planks);
    }
    land.take([x - 1, z - 1], [wide + 2, deep + 2]);
}

fn fold(land: &mut Land, spot: Spot) {
    let size = 18;
    let [x, y, z] = land.corner(spot, [size; 2]);
    let [to_x, to_z] = [x + size, z + size];
    let level = &mut land.level;
    for (low, high) in [
        ([x, z], [to_x, z + 1]),
        ([x, to_z - 1], [to_x, to_z]),
        ([x, z], [x + 1, to_z]),
        ([to_x - 1, z], [to_x, to_z]),
    ] {
        level.fill([low[0], y, low[1]], [high[0], y + 3, high[1]], Block::Rock);
    }
    level.fill([x + 11, y, z], [x + 15, y + 3, z + 1], Block::Air);
    level.fill([to_x - 1, y, z + 9], [to_x, y + 3, z + 13], Block::Air);
    // A roof over one corner, that has mostly held.
    level.fill([x, y + 3, z + 10], [x + 9, y + 4, to_z], Block::Planks);
    level.fill([x + 1, y + 4, z + 10], [x + 7, y + 5, to_z], Block::Roof);
    level.fill([x + 8, y, z + 10], [x + 9, y + 3, z + 11], Block::Planks);
    level.fill([x, y, z + 5], [x + 1, y + 2, z + 8], Block::Air);
    land.take([x - 1, z - 1], [size + 2; 2]);
}
