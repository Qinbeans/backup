//! What stands on the tops, to be seen from all around: the weather station with its mast, and heaps
//! of stones on the two others.

use super::Land;
use super::lay::{HORN, SHOULDER, TOP};
use crate::level::Block;
use crate::level::rooms::site::Site;

/// How high the mast is, in blocks.
const MAST: i32 = 24;

pub fn build(land: &mut Land) {
    station(land);
    mast(land);
    for top in [HORN, SHOULDER] {
        let spot = [top[0] - 3.0, top[1] - 3.0];
        let [x, y, z] = land.corner(spot, [5, 5]);
        for (inset, high) in [(0, 2), (1, 4), (2, 6)] {
            let to = [x + 5 - inset, y + high, z + 5 - inset];
            land.level.fill([x + inset, y, z + inset], to, Block::Rock);
        }
        land.take([x, z], [5, 5]);
        land.keep(spot, 4.0);
    }
    // Two sheets of steel on the horn, for whoever had to stay there over night.
    let [x, y, z] = land.corner([HORN[0] + 3.0, HORN[1] - 3.5], [6, 4]);
    let mut site = Site {
        level: &mut land.level,
        at: [x, y, z],
    };
    site.walls([0, 0, 0], [6, 4, 4], Block::Rust);
    site.fill([0, 4, 0], [6, 1, 4], Block::Rust);
    site.fill([0, 0, 1], [1, 4, 2], Block::Air);
    site.window([2, 0, 0], [2, 1]);
    land.take([x - 1, z], [7, 4]);
}

/// Two rooms, and a roof with a wall around it that one gets up to from outside.
fn station(land: &mut Land) {
    let size = [20, 14];
    let [x, y, z] = land.corner([TOP[0] + 3.0, TOP[1] - 4.5], size);
    let mut site = Site {
        level: &mut land.level,
        at: [x, y, z],
    };
    let ([wide, deep], high) = (size, 6);
    site.fill([0, -1, 0], [wide, 1, deep], Block::Tile);
    site.walls([0, 0, 0], [wide, high, deep], Block::Plaster);
    site.fill([0, high, 0], [wide, 1, deep], Block::Concrete);
    site.fill([12, 0, 1], [1, high, deep - 2], Block::Plaster);
    site.door([12, 0, 9], [1, 3]);
    site.door([5, 0, deep - 1], [3, 1]);
    site.door([15, 0, 0], [3, 1]);
    for (from, size) in [
        ([1, 0, deep - 1], [3, 1]),
        ([14, 0, deep - 1], [4, 1]),
        ([3, 0, 0], [5, 1]),
        ([wide - 1, 0, 5], [1, 5]),
        ([0, 0, 2], [1, 3]),
    ] {
        site.window(from, size);
    }
    site.fill([2, 0, 1], [7, 2, 2], Block::Machine);
    site.fill([4, 0, 6], [4, 2, 2], Block::Planks);
    site.search("locker", [10, 0, 1], [2, 4, 1], Block::Machine);
    site.search("shelf", [wide - 2, 0, 1], [1, 4, 3], Block::Planks);
    site.fill([13, 0, 5], [2, 1, 4], Block::Planks);
    site.fill([5, high - 1, 4], [2, 1, 1], Block::GreenLamp);
    // The roof.
    let top = high + 1;
    site.walls([0, top, 0], [wide, 2, deep], Block::Plaster);
    for (from, size) in [([6, top, 0], [2, 2, 1]), ([14, top, deep - 1], [2, 2, 1])] {
        site.fill(from, size, Block::Air);
    }
    // A white ball, with what listened to the weather in it.
    for (i, wide) in [4, 6, 6, 6, 4].into_iter().enumerate() {
        let inset = (6 - wide) / 2;
        let from = [12 + inset, top + i as i32, 4 + inset];
        site.fill(from, [wide, 1, wide], Block::Plaster);
    }
    // Up along the west side.
    site.stairs([-3, 0, 9], [3, top], Block::Concrete);
    site.fill([0, top, 1], [1, 2, 3], Block::Air);
    site.fill([-3, 0, 1], [3, top, 2], Block::Concrete);
    site.fill([-3, top, 0], [3, 2, 1], Block::Rail);
    site.search("gun_case", [2, top, 11], [3, 1, 1], Block::Rust);
    land.take([x - 4, z - 1], [wide + 5, deep + 2]);
}

/// Its lamp still comes on now and then, and is seen over the clouds.
fn mast(land: &mut Land) {
    let [x, y, z] = land.corner([TOP[0] - 7.0, TOP[1] + 3.0], [3, 3]);
    let level = &mut land.level;
    let top = y + MAST;
    level.fill([x, y, z], [x + 3, top - 6, z + 3], Block::Rail);
    level.fill([x + 1, y, z + 1], [x + 2, top, z + 2], Block::Pipe);
    let lamp = [x + 1, top, z + 1];
    level.set(lamp, Block::DyingLamp);
    for (x, z) in [(x, z), (x + 2, z), (x, z + 2), (x + 2, z + 2)] {
        level.fill([x, y, z], [x + 1, top - 6, z + 1], Block::Rust);
    }
    land.take([x, z], [3, 3]);
    land.keep(TOP, 11.0);
}
