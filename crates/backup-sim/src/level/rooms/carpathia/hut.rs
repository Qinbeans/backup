//! Houses of wood: the hut where people slept on their way up, and the sheds of the yard behind the
//! mountain.

use super::lay::{HUT, YARD};
use super::{Land, Spot};
use crate::level::Block;
use crate::level::rooms::site::Site;

pub fn build(land: &mut Land) {
    hut(land);
    shed(land, [YARD[0] - 6.0, YARD[1] - 3.0], true);
    shed(land, [YARD[0] + 6.0, YARD[1] - 6.0], false);
    // Logs, sawn and not.
    for (off, size) in [([-5.0, 6.5], [8, 3, 3]), ([4.0, 5.0], [3, 2, 7])] {
        let spot = [YARD[0] + off[0], YARD[1] + off[1]];
        let [wide, high, deep] = size;
        let [x, y, z] = land.corner(spot, [wide, deep]);
        land.level
            .fill([x, y, z], [x + wide, y + high, z + deep], Block::Planks);
        land.take([x, z], [wide, deep]);
    }
}

fn hut(land: &mut Land) {
    let size = [20, 14];
    let [x, y, z] = land.corner(HUT, size);
    let mut site = Site {
        level: &mut land.level,
        at: [x, y, z],
    };
    let ([wide, deep], high) = (size, 6);
    site.fill([0, -1, 0], [wide, 1, deep], Block::Planks);
    site.walls([0, 0, 0], [wide, high, deep], Block::Planks);
    // Its foot is of stone, but not of rock, which is drawn like the ground.
    for (from, size) in [
        ([0, 0, 0], [wide, 1, 1]),
        ([0, 0, deep - 1], [wide, 1, 1]),
        ([0, 0, 0], [1, 1, deep]),
        ([wide - 1, 0, 0], [1, 1, deep]),
    ] {
        site.fill(from, size, Block::Concrete);
    }
    gable(&mut site, [wide, deep], high);
    // The room where they ate, and the one with the beds.
    site.fill([12, 0, 1], [1, high, deep - 2], Block::Planks);
    site.door([12, 0, 5], [1, 3]);
    site.door([4, 0, deep - 1], [3, 1]);
    site.door([wide - 1, 0, 8], [1, 3]);
    for (from, size) in [
        ([8, 0, deep - 1], [3, 1]),
        ([14, 0, deep - 1], [3, 1]),
        ([5, 0, 0], [4, 1]),
        ([0, 0, 5], [1, 4]),
    ] {
        site.window(from, size);
    }
    site.fill([1, 0, 1], [3, 3, 2], Block::Machine);
    site.fill([1, 3, 1], [1, high - 3, 1], Block::Pipe);
    site.fill([5, 0, 6], [3, 2, 3], Block::Planks);
    for z in [1, 9] {
        site.fill([13, 0, z], [4, 1, 2], Block::Planks);
        site.fill([13, 3, z], [4, 1, 2], Block::Planks);
    }
    site.search("shelf", [9, 0, 1], [3, 4, 1], Block::Planks);
    site.search("locker", [wide - 2, 0, 3], [1, 4, 2], Block::Machine);
    // On a beam, as the roof is far above it.
    site.fill([1, high, 5], [wide - 2, 1, 1], Block::Planks);
    site.fill([7, high - 1, 5], [2, 1, 1], Block::SodiumLamp);
    site.fill([7, 4, deep], [1, 1, 1], Block::SodiumLamp);
    land.take([x - 2, z - 2], [wide + 4, deep + 4]);
    land.keep(HUT, 8.0);
}

/// A roof that goes down to the north and to the south.
fn gable(site: &mut Site, [wide, deep]: [i32; 2], high: i32) {
    for i in 0..=deep / 2 {
        let (from, to) = (i - 1, deep - i);
        for z in [from, to] {
            site.fill([-1, high + i, z], [wide + 2, 1, 1], Block::Roof);
        }
        // What closes it at both ends.
        if to - from > 1 {
            for x in [0, wide - 1] {
                site.fill(
                    [x, high + i, from + 1],
                    [1, 1, to - from - 1],
                    Block::Planks,
                );
            }
        }
    }
}

fn shed(land: &mut Land, spot: Spot, is_shut: bool) {
    let size = [14, 10];
    let [x, y, z] = land.corner(spot, size);
    let mut site = Site {
        level: &mut land.level,
        at: [x, y, z],
    };
    let ([wide, deep], high) = (size, 6);
    site.walls([0, 0, 0], [wide, high, deep], Block::Planks);
    site.fill([0, high, 0], [wide, 1, deep], Block::Rust);
    site.fill([4, 0, deep - 1], [6, 5, 1], Block::Air);
    site.window([0, 0, 4], [1, 3]);
    if is_shut {
        site.door([wide - 1, 0, 3], [1, 3]);
        site.search("shelf", [2, 0, 1], [4, 4, 1], Block::Planks);
        site.fill([10, high - 1, 4], [1, 1, 2], Block::SodiumLamp);
    } else {
        site.fill([wide - 1, 0, 1], [1, high, deep - 2], Block::Air);
        site.fill([3, 0, 2], [5, 2, 2], Block::Machine);
        site.fill([3, 0, 5], [2, 3, 2], Block::Crate);
    }
    land.take([x - 1, z - 1], [wide + 2, deep + 3]);
    land.keep(spot, 6.0);
}
