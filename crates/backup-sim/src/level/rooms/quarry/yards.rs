//! What stands around the pit: an office, a workshop for lorries, huts, a store of concrete, roofs that
//! give shade, and boxes of steel.

use super::Land;
use super::lay::RIM;
use crate::level::Block;
use crate::level::rooms::site::Site;

/// Boxes: where, in blocks, whether they lie along x, and whether one can go through.
const BOXES: [([i32; 2], bool, bool); 16] = [
    ([420, 562], true, true),
    ([436, 562], true, false),
    ([424, 574], false, true),
    ([444, 574], true, true),
    ([460, 580], false, false),
    ([84, 208], true, true),
    ([570, 230], false, true),
    ([540, 372], true, true),
    ([80, 470], false, true),
    ([440, 60], true, true),
    ([300, 578], true, true),
    ([252, 566], false, false),
    ([60, 252], false, false),
    ([506, 140], true, true),
    ([232, 104], true, false),
    ([560, 330], false, false),
];

pub fn build(land: &mut Land) {
    on(land, [88, 168], [28, 24], office);
    on(land, [506, 458], [76, 56], workshop);
    on(land, [36, 480], [30, 18], |site| hut(site, true));
    on(land, [40, 520], [30, 18], |site| hut(site, false));
    on(land, [500, 40], [40, 32], store);
    for at in [[76, 502], [152, 199], [474, 470], [284, 75]] {
        on(land, at, [14, 10], shade);
    }
    for (at, along_x, is_open) in BOXES {
        steel(land, at, along_x, is_open);
    }
}

fn on(land: &mut Land, at: [i32; 2], size: [i32; 2], build: impl Fn(&mut Site)) {
    let columns =
        (at[1]..at[1] + size[1]).flat_map(|z| (at[0]..at[0] + size[0]).map(move |x| [x, z]));
    let y = columns.map(|at| land.ground.high(at)).fold(0, i32::max);
    build(&mut Site {
        level: &mut land.level,
        at: [at[0], y, at[1]],
    });
    debug_assert!(y > RIM - 8);
    land.take([at[0] - 1, at[1] - 1], size.map(|n| n + 2));
}

/// Two storeys, from whose windows somebody looked at who came down the road.
fn office(site: &mut Site) {
    const UP: i32 = 7;
    let [wide, deep] = [28, 24];
    site.fill([0, -1, 0], [wide, 1, deep], Block::Tile);
    for y in [0, UP] {
        site.walls([0, y, 0], [wide, UP - 1, deep], Block::Brick);
        site.fill([0, y + UP - 1, 0], [wide, 1, deep], Block::Concrete);
        site.fill([1, y, 11], [wide - 2, UP - 1, 1], Block::Plaster);
        site.door([18, y, 11], [3, 1]);
        for x in [5, 14, 21] {
            site.window([x, y, 0], [3, 1]);
        }
        site.window([wide - 1, y, 4], [1, 4]);
        site.window([0, y, 15], [1, 4]);
        site.window([18, y, deep - 1], [4, 1]);
    }
    site.door([wide - 1, 0, 15], [1, 4]);
    site.door([9, 0, 0], [3, 1]);
    // The stairs, along the west wall.
    site.fill([1, UP - 1, 3], [3, 1, 7], Block::Air);
    site.stairs([1, 0, 9], [3, UP], Block::Concrete);
    site.fill([4, UP, 4], [1, 2, 6], Block::Rail);
    site.fill([10, 0, 4], [5, 2, 2], Block::Planks);
    site.fill([6, 0, 15], [6, 2, 2], Block::Planks);
    site.fill([14, UP, 4], [5, 2, 2], Block::Planks);
    site.fill([6, UP, 15], [2, 2, 5], Block::Planks);
    site.search("locker", [24, 0, 9], [2, 4, 1], Block::Machine);
    site.search("shelf", [2, 0, deep - 2], [4, 3, 1], Block::Planks);
    site.search("chest", [22, UP, 9], [2, 1, 1], Block::Machine);
    site.fill([12, UP - 2, 17], [2, 1, 1], Block::SodiumLamp);
    site.fill([12, UP * 2 - 2, 5], [2, 1, 1], Block::DyingLamp);
}

/// High enough for a lorry on a jack, open at both ends, with a walk along one side.
fn workshop(site: &mut Site) {
    let [wide, high, deep] = [76, 14, 56];
    site.fill([0, -1, 0], [wide, 1, deep], Block::Floor);
    site.walls([0, 0, 0], [wide, high, deep], Block::Rust);
    site.fill([0, high, 0], [wide, 1, deep], Block::Rust);
    site.fill([0, 0, 0], [1, 4, deep], Block::Concrete);
    site.fill([0, 0, 0], [wide, 4, 1], Block::Concrete);
    for x in [10, 32, 54] {
        site.fill([x, 0, 0], [10, 9, 1], Block::Air);
    }
    site.fill([20, 0, deep - 1], [10, 9, 1], Block::Air);
    site.door([0, 0, 24], [1, 4]);
    site.door([wide - 1, 0, 30], [1, 4]);
    // Where the roof fell in, the sun does.
    for (x, z) in [(14, 18), (40, 30), (60, 12)] {
        site.fill([x, high, z], [6, 1, 4], Block::Air);
    }
    for (x, z) in [(25, 18), (49, 18), (25, 38), (49, 38)] {
        site.fill([x, 0, z], [2, high, 2], Block::Concrete);
    }
    // Along the south wall, 4 m up.
    let y = 8;
    site.fill([29, y - 1, deep - 10], [wide - 30, 1, 9], Block::Grating);
    site.fill([30, y, deep - 10], [wide - 36, 2, 1], Block::Rail);
    site.fill([29, y, deep - 9], [1, 2, 8], Block::Rail);
    for i in 0..y {
        let from = [wide - 5, 0, deep - 9 - y + i];
        site.fill(from, [4, i + 1, 1], Block::Concrete);
    }
    site.search("gun_case", [34, y, deep - 2], [3, 1, 1], Block::Rust);
    site.search("chest", [44, y, deep - 2], [2, 1, 1], Block::Machine);
    // What they worked on, and with.
    site.fill([8, 0, 12], [6, 4, 14], Block::Machine);
    site.fill([9, 4, 13], [4, 2, 5], Block::Rust);
    site.fill([33, 0, 26], [12, 3, 5], Block::Rust);
    site.fill([56, 0, 24], [5, 2, 10], Block::Hazard);
    site.fill([57, 2, 25], [3, 3, 8], Block::Pipe);
    for (from, size) in [
        ([3, 0, 40], [5, 3, 3]),
        ([12, 0, 46], [3, 4, 3]),
        ([34, 0, 8], [3, 2, 5]),
        ([64, 0, 6], [6, 3, 3]),
        ([18, 0, 32], [4, 2, 2]),
        ([66, 0, 20], [3, 4, 3]),
        ([40, 0, 40], [6, 3, 3]),
    ] {
        site.fill(from, size, Block::Crate);
    }
    for z in [6, 9, 12] {
        site.search("locker", [1, 0, z], [1, 4, 2], Block::Machine);
    }
    site.search("shelf", [4, 0, deep - 2], [5, 4, 1], Block::Planks);
    site.search("shelf", [11, 0, deep - 2], [5, 4, 1], Block::Planks);
    for (x, z, lamp) in [
        (20, 10, Block::SodiumLamp),
        (54, 28, Block::DyingLamp),
        (32, 44, Block::SodiumLamp),
        (66, 44, Block::DeadLamp),
    ] {
        site.fill([x, high - 1, z], [3, 1, 1], lamp);
    }
    // Over its doors, for whoever comes home by night.
    site.fill([26, 9, -1], [2, 1, 1], Block::SodiumLamp);
    site.fill([48, 9, -1], [2, 1, 1], Block::SodiumLamp);
}

fn hut(site: &mut Site, has_beds: bool) {
    let [wide, high, deep] = [30, 6, 18];
    site.fill([0, -1, 0], [wide, 1, deep], Block::Planks);
    site.walls([0, 0, 0], [wide, high, deep], Block::Plaster);
    site.fill([-1, high, -1], [wide + 2, 1, deep + 2], Block::Rust);
    site.fill([14, 0, 1], [1, high, deep - 2], Block::Planks);
    site.door([14, 0, 7], [1, 3]);
    site.door([wide - 1, 0, 6], [1, 4]);
    site.door([5, 0, 0], [3, 1]);
    for x in [9, 19] {
        site.window([x, 0, 0], [3, 1]);
        site.window([x, 0, deep - 1], [3, 1]);
    }
    if has_beds {
        for x in [2, 7, 17, 22] {
            site.fill([x, 0, 12], [2, 1, 4], Block::Planks);
        }
        site.search("locker", [1, 0, 2], [1, 4, 2], Block::Machine);
        site.search("chest", [26, 0, 16], [2, 1, 1], Block::Machine);
    } else {
        site.fill([3, 0, 10], [8, 2, 2], Block::Planks);
        site.fill([18, 0, 5], [2, 2, 8], Block::Planks);
        site.search("shelf", [23, 0, deep - 2], [5, 4, 1], Block::Planks);
        site.search("shelf", [16, 0, deep - 2], [5, 4, 1], Block::Planks);
    }
    site.fill([10, high - 1, 8], [2, 1, 1], Block::SodiumLamp);
}

/// A roof on four posts, with a bench and cans of water below it. Nobody worked at noon.
fn shade(site: &mut Site) {
    let [wide, deep] = [14, 10];
    for (x, z) in [(1, 1), (wide - 2, 1), (1, deep - 2), (wide - 2, deep - 2)] {
        site.fill([x, -2, z], [1, 8, 1], Block::Planks);
    }
    site.fill([0, 6, 0], [wide, 1, deep], Block::Rust);
    site.fill([4, 0, 3], [6, 2, 2], Block::Planks);
    site.fill([4, 0, 6], [6, 1, 1], Block::Planks);
    for (x, z, block) in [(5, 3, Block::Machine), (8, 4, Block::Tile)] {
        site.fill([x, 2, z], [1, 1, 1], block);
    }
    site.fill([10, 0, 7], [1, 1, 1], Block::Machine);
    site.fill([2, 0, 3], [1, 2, 2], Block::Machine);
}

/// Thick walls, a bend behind the door, and hardly any window. What they blew the rock up with was here.
fn store(site: &mut Site) {
    let [wide, high, deep] = [40, 7, 32];
    site.fill([0, -1, 0], [wide, 1, deep], Block::Floor);
    site.fill([0, 0, 0], [wide, high + 1, deep], Block::Concrete);
    site.fill([2, 0, 2], [wide - 4, high, deep - 4], Block::Air);
    site.fill([2, 0, 20], [28, high, 2], Block::Concrete);
    site.fill([20, 0, 2], [2, high, 12], Block::Concrete);
    site.fill([4, 0, deep - 2], [4, 5, 2], Block::Air);
    site.fill([wide - 2, 0, 4], [2, 5, 4], Block::Air);
    site.fill([3, 5, deep - 1], [6, 1, 1], Block::Hazard);
    site.fill([wide - 1, 5, 3], [1, 1, 6], Block::Hazard);
    for z in [4, 9] {
        site.fill([4, 0, z], [4, 3, 3], Block::Crate);
    }
    site.fill([12, 0, 3], [3, 4, 3], Block::Crate);
    site.fill([25, 0, 12], [5, 2, 3], Block::Crate);
    site.fill([33, 0, 24], [3, 3, 3], Block::Crate);
    site.search("gun_case", [3, 0, 18], [3, 1, 1], Block::Rust);
    site.search("chest", [11, 0, 18], [2, 1, 1], Block::Machine);
    site.search("chest", [24, 0, 3], [2, 1, 1], Block::Machine);
    site.fill([13, high - 1, 12], [2, 1, 1], Block::DyingLamp);
    site.fill([32, high - 1, 18], [2, 1, 1], Block::SodiumLamp);
}

/// A box that came on a lorry, 6 m long.
fn steel(land: &mut Land, at: [i32; 2], along_x: bool, is_open: bool) {
    let size = if along_x { [12, 5] } else { [5, 12] };
    on(land, at, size, |site| {
        let [wide, deep] = size;
        // Down to the ground, wherever that is lower below it.
        site.fill([0, -4, 0], [wide, 4, deep], Block::Concrete);
        site.fill([0, 0, 0], [wide, 6, deep], Block::Rust);
        if is_open {
            let (from, inner) = match along_x {
                true => ([0, 0, 1], [wide, 5, deep - 2]),
                false => ([1, 0, 0], [wide - 2, 5, deep]),
            };
            site.fill(from, inner, Block::Air);
        }
    });
}
