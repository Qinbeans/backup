//! What people have built there, a long time ago.

use super::{CABIN, LOW, Planter, RUIN, Spot, TOWER, cell};
use crate::level::{Block, Cell, Level, Tree, TreeKind};

/// The bridge, from its first block along x and z.
const BRIDGE: ([f32; 2], [i32; 2]) = ([40.5, 50.0], [14, 8]);
/// From the floor to the platform of the watchtower, in blocks.
pub const TOWER_HIGH: i32 = 7;
/// The old fence, piece by piece. One gets through between them.
const FENCE: [(Spot, Spot); 7] = [
    ([55.0, 48.0], [60.0, 48.0]),
    ([62.0, 48.0], [69.0, 48.0]),
    ([71.0, 48.0], [75.0, 48.0]),
    ([75.0, 50.0], [75.0, 55.0]),
    ([54.5, 50.5], [54.5, 56.0]),
    ([54.5, 58.5], [54.5, 63.0]),
    ([57.0, 65.5], [64.0, 65.5]),
];

/// Air where somebody goes in: 1 m wide or more, and 2 m high.
fn opening(level: &mut Level, [x, y, z]: Cell, [wide, deep]: [i32; 2]) {
    level.fill([x, y, z], [x + wide, y + 4, z + deep], Block::Air);
}

fn walls(level: &mut Level, [x, y, z]: Cell, [wide, high, deep]: Cell) {
    let to = [x + wide, y + high, z + deep];
    level.fill([x, y, z], to, Block::Planks);
    level.fill([x + 1, y, z + 1], [to[0] - 1, to[1], to[2] - 1], Block::Air);
}

/// The first block of something so wide and deep around a spot, on the ground there.
fn corner(planter: &Planter, spot: Spot, [wide, deep]: [i32; 2]) -> Cell {
    let [x, z] = cell(spot);
    [x - wide / 2, planter.ground.high([x, z]), z - deep / 2]
}

pub fn bridge(level: &mut Level, planter: &mut Planter) {
    let (spot, [long, wide]) = BRIDGE;
    let [x, z] = cell(spot);
    level.fill([x, LOW - 1, z], [x + long, LOW, z + wide], Block::Planks);
    for z in [z, z + wide - 1] {
        level.fill(
            [x + 2, LOW, z],
            [x + long - 2, LOW + 2, z + 1],
            Block::Fence,
        );
    }
    planter.take([x - 3, z - 1], [long + 6, wide + 2]);
}

/// Two rooms, two doors, a lamp in it and one at its door.
pub fn cabin(level: &mut Level, planter: &mut Planter) {
    let size = [15, 12];
    let [x, y, z] = corner(planter, CABIN, size);
    let [wide, deep] = size;
    level.fill([x, y - 1, z], [x + wide, y, z + deep], Block::Planks);
    walls(level, [x, y, z], [wide, 5, deep]);
    // Between the rooms.
    level.fill(
        [x + 9, y, z + 1],
        [x + 10, y + 5, z + deep - 1],
        Block::Planks,
    );
    opening(level, [x + 9, y, z + 7], [1, 3]);
    opening(level, [x + 3, y, z + deep - 1], [3, 1]);
    opening(level, [x + wide - 1, y, z + 2], [1, 3]);
    for (at, [wide, deep]) in [
        ([x + 7, y + 2, z + deep - 1], [1, 1]),
        ([x + 11, y + 2, z + deep - 1], [2, 1]),
        ([x + 3, y + 2, z], [3, 1]),
        ([x, y + 2, z + 5], [1, 2]),
    ] {
        let [x, y, z] = at;
        level.fill(at, [x + wide, y + 2, z + deep], Block::Air);
    }
    roof(level, [x - 1, y + 5, z - 1], [wide + 2, deep + 2]);
    level.fill(
        [x + 4, y + 5, z + 5],
        [x + 6, y + 6, z + 6],
        Block::SodiumLamp,
    );
    // Above the door, outside.
    level.set([x + 4, y + 4, z + deep], Block::SodiumLamp);
    level.fill([x + 1, y, z + 1], [x + 3, y + 2, z + 3], Block::Crate);
    level.fill([x + 12, y, z + 8], [x + 14, y + 1, z + 11], Block::Planks);
    // Firewood.
    for up in 0..2 {
        level.plant(Tree {
            kind: TreeKind::Log {
                along_x: false,
                thick: 1,
            },
            foot: [x - 1, y + up, z + 8],
            size: 3,
        });
    }
    planter.take([x - 1, z - 1], [wide + 2, deep + 2]);
    planter.keep(CABIN, 6.5);
}

/// A ceiling, and a roof on it that slopes to the front and the back.
fn roof(level: &mut Level, [x, y, z]: Cell, [wide, deep]: [i32; 2]) {
    level.fill([x, y, z], [x + wide, y + 1, z + deep], Block::Planks);
    for up in 0..deep / 2 {
        let (front, back) = (z + up, z + deep - up);
        let y = y + up;
        level.fill(
            [x + 1, y, front],
            [x + wide - 1, y + 1, back],
            Block::Planks,
        );
        for z in [front, back - 1] {
            level.fill([x, y, z], [x + wide, y + 1, z + 1], Block::Roof);
        }
    }
}

/// Four walls that nobody mends, and no roof.
pub fn ruin(level: &mut Level, planter: &mut Planter) {
    let size = [14, 11];
    let [x, y, z] = corner(planter, RUIN, size);
    let [wide, deep] = size;
    level.fill(
        [x + 1, y - 1, z + 1],
        [x + 9, y, z + deep - 1],
        Block::Planks,
    );
    walls(level, [x, y, z], [wide, 5, deep]);
    // Fallen in from the east, a bit more with every block.
    for (from, high) in [(5, 4), (8, 3), (10, 2), (12, 1)] {
        level.fill(
            [x + from, y + high, z],
            [x + wide, y + 5, z + deep],
            Block::Air,
        );
    }
    level.fill(
        [x + wide - 1, y, z + 3],
        [x + wide, y + 5, z + 8],
        Block::Air,
    );
    opening(level, [x + 3, y, z + deep - 1], [3, 1]);
    opening(level, [x, y, z + 2], [1, 3]);
    level.fill([x + 6, y + 2, z], [x + 8, y + 3, z + 1], Block::Air);
    level.fill([x + 7, y, z + 5], [x + 8, y + 2, z + 7], Block::Crate);
    planter.take([x, z], size);
    planter.keep(RUIN, 4.5);
}

/// A platform on posts, with stairs up to it.
pub fn tower(level: &mut Level, planter: &mut Planter) {
    let wide = 8;
    let [x, y, z] = corner(planter, TOWER, [wide, wide]);
    let floor = y + TOWER_HIGH;
    let end = [x + wide, z + wide];
    level.fill([x, floor - 1, z], [end[0], floor, end[1]], Block::Planks);
    for (px, pz) in [
        (x, z),
        (end[0] - 1, z),
        (x, end[1] - 1),
        (end[0] - 1, end[1] - 1),
    ] {
        level.fill([px, floor - 1, pz], [px + 1, floor, pz + 1], Block::Air);
        level.plant(Tree {
            kind: TreeKind::Post,
            foot: [px, y, pz],
            size: TOWER_HIGH + 5,
        });
    }
    level.fill(
        [x + 1, floor, z],
        [end[0] - 1, floor + 2, z + 1],
        Block::Fence,
    );
    level.fill(
        [x + 1, floor, end[1] - 1],
        [end[0] - 1, floor + 2, end[1]],
        Block::Fence,
    );
    level.fill(
        [x, floor, z + 1],
        [x + 1, floor + 2, end[1] - 1],
        Block::Planks,
    );
    level.fill(
        [end[0] - 1, floor, z + 4],
        [end[0], floor + 2, end[1] - 1],
        Block::Fence,
    );
    for up in 0..3 {
        let (low, high) = (
            [x - 1 + up * 2, z - 1 + up * 2],
            [end[0] + 1 - up * 2, end[1] + 1 - up * 2],
        );
        let y = floor + 5 + up;
        level.fill([low[0], y, low[1]], [high[0], y + 1, high[1]], Block::Roof);
    }
    // Up to the east side of it, three blocks wide.
    for up in 0..TOWER_HIGH {
        let along = end[0] + (TOWER_HIGH - 1 - up);
        let from = y + (up - 1).max(0);
        level.fill(
            [along, from, z + 1],
            [along + 1, y + up + 1, z + 4],
            Block::Planks,
        );
    }
    level.fill(
        [x + 2, y, end[1] - 4],
        [x + 4, y + 2, end[1] - 2],
        Block::Crate,
    );
    planter.take([x - 1, z - 1], [wide + TOWER_HIGH + 4, wide + 2]);
    planter.keep(TOWER, 5.0);
}

pub fn fence(level: &mut Level, planter: &mut Planter) {
    for (from, to) in FENCE {
        let ([ax, az], [bx, bz]) = (cell(from), cell(to));
        for z in az..=bz {
            for x in ax..=bx {
                if !planter.is_free([x, z], [1, 1], 0) {
                    continue;
                }
                let y = planter.ground.high([x, z]);
                level.fill([x, y, z], [x + 1, y + 2, z + 1], Block::Fence);
            }
        }
        planter.take([ax, az], [bx - ax + 1, bz - az + 1]);
    }
}
