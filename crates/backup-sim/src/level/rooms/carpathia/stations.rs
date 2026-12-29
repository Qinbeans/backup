//! The cable car: a station in the valley, one in the middle, and the pylons between them. Its cable is
//! gone, and its cars hang and lie where they were.

use super::lay::{MIDDLE as HALFWAY, PYLONS, VALLEY};
use super::{Land, Spot, cell};
use crate::level::Block;
use crate::level::rooms::site::Site;

/// How high a pylon is, in blocks.
const PYLON: i32 = 22;

pub fn build(land: &mut Land) {
    valley(land);
    halfway(land);
    for (i, spot) in PYLONS.into_iter().enumerate() {
        pylon(land, spot, i == 1);
    }
    // One of them came down.
    let [x, y, z] = land.corner([190.0, 283.0], [5, 4]);
    let mut site = Site {
        level: &mut land.level,
        at: [x, y, z],
    };
    gondola(&mut site, [0, 0, 0]);
    site.search("chest", [1, 0, 1], [2, 1, 1], Block::Machine);
    land.take([x - 1, z - 1], [7, 6]);
}

/// Five blocks wide, four deep and five high, open to the south.
fn gondola(site: &mut Site, [x, y, z]: [i32; 3]) {
    site.fill([x, y, z], [5, 5, 4], Block::Rust);
    site.fill([x + 1, y, z + 1], [3, 4, 3], Block::Air);
    site.fill([x + 1, y + 2, z], [3, 2, 1], Block::Air);
    for x in [x, x + 4] {
        site.fill([x, y + 2, z + 1], [1, 2, 2], Block::Air);
    }
}

fn valley(land: &mut Land) {
    let size = [30, 22];
    let [x, y, z] = land.corner(VALLEY, size);
    let mut site = Site {
        level: &mut land.level,
        at: [x, y, z],
    };
    let ([wide, deep], high) = (size, 11);
    site.fill([0, -1, 0], [wide, 1, deep], Block::Floor);
    site.walls([0, 0, 0], [wide, high, deep], Block::Concrete);
    site.fill([0, high, 0], [wide, 1, deep], Block::Concrete);
    // Where the cars came in, a gate for people, and a door aside.
    site.fill([8, 0, 0], [12, 9, 1], Block::Air);
    site.fill([13, 0, deep - 1], [6, 5, 1], Block::Air);
    site.door([wide - 1, 0, 14], [1, 3]);
    site.fill([10, high - 3, deep], [12, 2, 1], Block::Hazard);
    for x in [2, 7, 21, 25] {
        site.window([x, 0, deep - 1], [3, 1]);
    }
    // The wheel that turned it all, and the car that is still in.
    site.fill([11, 7, 5], [8, 1, 8], Block::Rust);
    site.fill([14, 0, 8], [2, 10, 2], Block::Machine);
    gondola(&mut site, [3, 0, 3]);
    // Whoever ran it sat in here.
    site.fill([21, 0, 1], [1, 6, 10], Block::Plaster);
    site.fill([22, 0, 10], [wide - 23, 6, 1], Block::Plaster);
    site.fill([21, 6, 1], [wide - 22, 1, 10], Block::Planks);
    site.door([24, 0, 10], [3, 1]);
    site.window([21, 0, 3], [1, 5]);
    site.search("locker", [27, 0, 1], [2, 4, 1], Block::Machine);
    site.search("locker", [24, 0, 1], [2, 4, 1], Block::Machine);
    site.fill([22, 0, 4], [1, 2, 4], Block::Machine);
    site.fill([25, 5, 5], [2, 1, 1], Block::GreenLamp);
    site.search("shelf", [2, 0, 12], [1, 4, 4], Block::Planks);
    site.fill([5, 0, 15], [3, 2, 1], Block::Planks);
    site.fill([10, 0, 15], [3, 2, 1], Block::Planks);
    site.fill([14, high - 1, 15], [2, 1, 1], Block::SodiumLamp);
    land.take([x - 1, z - 1], [wide + 2, deep + 3]);
    land.keep(VALLEY, 13.0);
}

/// A platform under a roof, open to both sides, in the clouds for most of the time.
fn halfway(land: &mut Land) {
    let size = [26, 18];
    let [x, y, z] = land.corner(HALFWAY, size);
    let mut site = Site {
        level: &mut land.level,
        at: [x, y, z],
    };
    let ([wide, deep], high) = (size, 9);
    site.fill([0, -1, 0], [wide, 1, deep], Block::Floor);
    site.walls([0, 0, 0], [wide, high, deep], Block::Concrete);
    site.fill([0, high, 0], [wide, 1, deep], Block::Rust);
    for z in [0, deep - 1] {
        site.fill([7, 0, z], [12, 8, 1], Block::Air);
        site.fill([12, 0, z], [1, 9, 1], Block::Rust);
    }
    site.door([0, 0, 7], [1, 4]);
    site.door([wide - 1, 0, 7], [1, 4]);
    site.window([0, 0, 2], [1, 3]);
    site.window([wide - 1, 0, 13], [1, 3]);
    site.fill([8, 6, 6], [6, 1, 6], Block::Rust);
    site.fill([10, 0, 8], [2, 8, 2], Block::Machine);
    gondola(&mut site, [19, 0, 11]);
    site.fill([2, 0, 13], [4, 2, 3], Block::Crate);
    site.fill([2, 2, 13], [2, 2, 2], Block::Crate);
    site.search("locker", [2, 0, 1], [2, 4, 1], Block::Machine);
    site.search("shelf", [21, 0, 1], [4, 4, 1], Block::Planks);
    site.fill([12, high - 1, 13], [2, 1, 1], Block::SodiumLamp);
    // A lamp before each door shows where it is from a few metres away.
    site.fill([-1, 5, 8], [1, 1, 2], Block::SodiumLamp);
    site.fill([wide, 5, 8], [1, 1, 2], Block::SodiumLamp);
    land.take([x - 2, z - 1], [wide + 4, deep + 2]);
    land.keep(HALFWAY, 10.0);
}

fn pylon(land: &mut Land, spot: Spot, has_car: bool) {
    let [x, z] = cell(spot);
    let feet = [[x, z], [x + 3, z], [x, z + 3], [x + 3, z + 3]];
    let highs = feet.map(|at| land.ground.high(at));
    let low = highs.into_iter().fold(i32::MAX, i32::min);
    let top = highs.into_iter().fold(0, i32::max) + PYLON;
    let level = &mut land.level;
    for y in (low + 6..top).step_by(5) {
        level.fill([x, y, z], [x + 4, y + 1, z + 4], Block::Rust);
        level.fill([x + 1, y, z + 1], [x + 3, y + 1, z + 3], Block::Air);
    }
    for [x, z] in feet {
        level.fill([x, low, z], [x + 1, top, z + 1], Block::Rust);
    }
    level.fill([x - 5, top, z + 1], [x + 9, top + 1, z + 3], Block::Rust);
    if has_car {
        level.fill([x - 4, top - 4, z + 1], [x - 3, top, z + 2], Block::Pipe);
        let at = [x - 6, top - 9, z];
        gondola(&mut Site { level, at }, [0, 0, 0]);
    }
    land.take([x - 1, z - 1], [6, 6]);
    land.keep(spot, 3.0);
}
