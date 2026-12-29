//! The grocery: large windows, rows of shelves that hide whoever stoops, and a store behind it.

use crate::level::Block;
use crate::level::rooms::site::Site;

pub const SIZE: [i32; 2] = [40, 26];
const HIGH: i32 = 7;
/// Up to here the store goes, from the back.
const STORE: i32 = 7;

pub fn build(site: &mut Site) {
    let [wide, deep] = SIZE;
    site.fill([0, -1, 0], [wide, 1, deep], Block::Tile);
    site.walls([0, 0, 0], [wide, HIGH, deep], Block::Plaster);
    site.fill([0, HIGH, 0], [wide, 1, deep], Block::Concrete);
    site.fill([1, 0, STORE], [wide - 2, HIGH, 1], Block::Plaster);
    front(site);
    shelves(site);
    store(site);
    roof(site);
}

fn front(site: &mut Site) {
    let front = SIZE[1] - 1;
    site.door([18, 0, front], [4, 1]);
    // The panes are gone.
    for x in [2, 10, 23, 31] {
        site.fill([x, 1, front], [7, 4, 1], Block::Air);
    }
    site.window([0, 0, 14], [1, 5]);
    site.window([SIZE[0] - 1, 0, 14], [1, 5]);
    let [x, y, z] = site.sign_at([15, HIGH + 1, front + 1]);
    site.fill([0, HIGH - 1, z], [SIZE[0], 1, 3], Block::Planks);
    site.sign([x, y, z], Block::GrocerySign, Block::Planks);
}

fn shelves(site: &mut Site) {
    // One gets by at both ends and between them.
    for (i, x) in [5, 10, 15, 24, 29, 34].into_iter().enumerate() {
        for (part, z) in [11, 16].into_iter().enumerate() {
            let size = [1, 3, 4];
            if (i + part) % 2 == 0 {
                site.search("shelf", [x, 0, z], size, Block::Crate);
            } else {
                site.fill([x, 0, z], size, Block::Planks);
            }
        }
    }
    site.fill([24, 0, 22], [6, 2, 1], Block::Planks);
    site.fill([29, 0, 21], [1, 2, 1], Block::Planks);
    site.fill([36, 0, 9], [3, 2, 1], Block::Machine);
    site.fill([1, 0, 9], [1, 4, 4], Block::Machine);
    site.fill([19, HIGH - 1, 14], [2, 1, 1], Block::DyingLamp);
    site.fill([8, HIGH - 1, 14], [2, 1, 1], Block::DeadLamp);
}

fn store(site: &mut Site) {
    site.door([6, 0, STORE], [3, 1]);
    site.door([30, 0, STORE], [3, 1]);
    // Where they brought the goods, and a door to the back.
    site.door([0, 0, 2], [1, 4]);
    site.door([33, 0, 0], [3, 1]);
    site.search("shelf", [12, 0, 1], [4, 3, 1], Block::Crate);
    site.search("shelf", [21, 0, 1], [4, 3, 1], Block::Crate);
    site.fill([17, 0, 1], [2, 2, 2], Block::Crate);
    site.fill([26, 0, 5], [2, 4, 2], Block::Crate);
    site.fill([11, 0, 5], [3, 2, 2], Block::Crate);
    site.fill([19, HIGH - 1, 3], [2, 1, 1], Block::DeadLamp);
}

/// Flat, with a low wall, and stairs up to it at the back.
fn roof(site: &mut Site) {
    let (y, [wide, deep]) = (HIGH + 1, SIZE);
    site.walls([0, y, 0], [wide, 2, deep], Block::Plaster);
    for i in 0..=HIGH {
        site.fill([10 + i, 0, -3], [1, i + 1, 3], Block::Rust);
    }
    site.fill([11 + HIGH, 0, -3], [3, y, 3], Block::Rust);
    site.fill([11 + HIGH, y, 0], [3, 2, 1], Block::Air);
    site.fill([14 + HIGH, 0, -3], [1, y + 2, 3], Block::Rail);
    site.fill([28, y, 8], [4, 2, 3], Block::Machine);
    site.fill([8, y, 14], [3, 2, 2], Block::Pipe);
}
