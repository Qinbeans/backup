//! The house over the way up from the mines, with the wheel that pulled tubs up it.

use super::Land;
use super::lay::RIM;
use crate::level::Block;
use crate::level::rooms::site::Site;

/// Its first corner, in blocks. The way up comes out in its middle, from the south.
const AT: [i32; 2] = [242, 44];
const SIZE: [i32; 2] = [30, 40];
const HIGH: i32 = 9;

pub fn build(land: &mut Land) {
    let mut site = Site {
        level: &mut land.level,
        at: [AT[0], RIM, AT[1]],
    };
    let [wide, deep] = SIZE;
    site.walls([0, 0, 0], [wide, HIGH, deep], Block::Planks);
    site.fill([0, HIGH, 0], [wide, 1, deep], Block::Rust);
    // Open to the north, as wide as a tub needs it, and a door to each side.
    site.fill([10, 0, 0], [8, 6, 1], Block::Air);
    site.door([0, 0, 6], [1, 4]);
    site.door([wide - 1, 0, 26], [1, 4]);
    for z in [16, 28] {
        site.window([0, 0, z], [1, 4]);
        site.window([wide - 1, 0, z - 10], [1, 4]);
    }
    // Nobody falls in.
    for x in [8, 19] {
        site.fill([x, 0, 14], [1, 2, 22], Block::Rail);
    }
    // The engine, and the wheel over the roof on two legs.
    site.fill([2, 0, 32], [4, 4, 5], Block::Machine);
    site.fill([3, 4, 33], [2, HIGH - 4, 2], Block::Pipe);
    for x in [10, 17] {
        site.fill([x, HIGH + 1, 8], [1, 9, 2], Block::Rust);
        site.fill([x, HIGH + 1, 16], [1, 5, 2], Block::Rust);
    }
    site.fill([10, HIGH + 9, 8], [8, 1, 2], Block::Rust);
    site.fill([11, HIGH + 6, 8], [6, 1, 2], Block::Rust);
    site.fill([13, HIGH + 5, 7], [2, 4, 4], Block::Pipe);
    site.search("locker", [24, 0, deep - 2], [2, 4, 1], Block::Machine);
    site.search("locker", [26, 0, deep - 2], [2, 4, 1], Block::Machine);
    site.fill([23, 0, 8], [3, 3, 3], Block::Crate);
    site.fill([24, 0, 11], [2, 2, 4], Block::Crate);
    site.fill([13, HIGH - 1, 10], [2, 1, 1], Block::SodiumLamp);
    site.fill([4, HIGH - 1, 22], [2, 1, 1], Block::SodiumLamp);
    site.fill([24, HIGH - 1, 24], [2, 1, 1], Block::DeadLamp);
    land.take(AT, SIZE);
    land.keep([128.0, 18.0], 5.0);
}
