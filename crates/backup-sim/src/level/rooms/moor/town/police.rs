//! The police station: two storeys and a terrace, and a roof from which one sees both streets.

use crate::level::Block;
use crate::level::rooms::site::Site;

/// Along x and z. The upper storey is only as wide as `UPPER`, and beside it there is the terrace.
pub const SIZE: [i32; 2] = [40, 32];
const UPPER: i32 = 26;
/// From one floor to the next, and how high a room is.
const STOREY: i32 = 7;
const HIGH: i32 = STOREY - 1;

pub fn build(site: &mut Site) {
    ground_floor(site);
    upper_floor(site);
    roof(site);
    front(site);
}

fn ground_floor(site: &mut Site) {
    let [wide, deep] = SIZE;
    site.fill([0, -1, 0], [wide, 1, deep], Block::Tile);
    site.walls([0, 0, 0], [wide, HIGH, deep], Block::Brick);
    site.fill([0, HIGH, 0], [wide, 1, deep], Block::Concrete);
    // The hall in front, and behind it the cells, the stairs and the lockers.
    site.fill([1, 0, 18], [wide - 2, HIGH, 1], Block::Plaster);
    site.fill([14, 0, 1], [1, HIGH, 17], Block::Plaster);
    site.fill([26, 0, 1], [1, HIGH, 17], Block::Plaster);
    for z in [6, 12] {
        site.fill([1, 0, z], [9, HIGH, 1], Block::Concrete);
    }
    site.fill([10, 0, 1], [1, HIGH, 17], Block::Rail);
    for z in [2, 8, 14] {
        site.door([10, 0, z], [1, 3]);
        site.fill([1, 0, z], [2, 1, 4], Block::Planks);
        // One sees out of a cell only on one's toes.
        site.fill([0, 4, z + 1], [1, 1, 2], Block::Air);
    }
    site.door([11, 0, 18], [3, 1]);
    site.door([20, 0, 18], [4, 1]);
    site.door([26, 0, 12], [1, 3]);
    // Out at the front, at the back and to the yard.
    site.door([18, 0, deep - 1], [4, 1]);
    site.door([21, 0, 0], [3, 1]);
    site.door([wide - 1, 0, 3], [1, 3]);
    for x in [3, 9, 26, 33] {
        site.window([x, 0, deep - 1], [4, 1]);
    }
    site.window([0, 0, 23], [1, 4]);
    site.window([wide - 1, 0, 22], [1, 5]);
    site.window([30, 0, 0], [4, 1]);
    // What stands around in the hall.
    site.fill([24, 0, 22], [1, 2, 7], Block::Planks);
    site.fill([25, 0, 22], [9, 2, 1], Block::Planks);
    site.fill([3, 0, 20], [6, 1, 2], Block::Planks);
    site.fill([29, 0, 26], [4, 2, 2], Block::Planks);
    site.fill([36, 0, 19], [3, 4, 1], Block::Machine);
    for x in [28, 31, 34] {
        site.search("locker", [x, 0, 9], [2, 4, 1], Block::Machine);
    }
    for z in [2, 5] {
        site.search("locker", [27, 0, z], [1, 4, 2], Block::Machine);
    }
    site.fill([31, 0, 13], [4, 1, 2], Block::Planks);
    site.fill([31, HIGH - 1, 5], [2, 1, 1], Block::SodiumLamp);
    site.fill([18, HIGH - 1, 24], [2, 1, 1], Block::SodiumLamp);
    site.fill([6, HIGH - 1, 9], [2, 1, 1], Block::DeadLamp);
    site.stairs([15, 0, 14], [3, STOREY], Block::Concrete);
    site.fill([15, HIGH, 9], [3, 1, 6], Block::Air);
}

fn upper_floor(site: &mut Site) {
    let (wide, deep) = (UPPER, SIZE[1]);
    let y = STOREY;
    site.walls([0, y, 0], [wide, HIGH, deep], Block::Brick);
    site.fill([0, y + HIGH, 0], [wide, 1, deep], Block::Concrete);
    site.fill([1, y, 16], [wide - 2, HIGH, 1], Block::Plaster);
    site.door([5, y, 16], [3, 1]);
    site.door([19, y, 16], [3, 1]);
    // Nobody falls down the stairs from beside them.
    site.fill([14, y, 9], [1, 2, 6], Block::Rail);
    site.fill([18, y, 9], [1, 2, 6], Block::Rail);
    site.fill([14, y, 15], [5, 2, 1], Block::Rail);
    for x in [3, 10, 18] {
        site.window([x, y, deep - 1], [4, 1]);
    }
    for x in [4, 20] {
        site.window([x, y, 0], [4, 1]);
    }
    for z in [6, 22] {
        site.window([0, y, z], [1, 4]);
    }
    site.window([wide - 1, y, 27], [1, 3]);
    site.door([wide - 1, y, 21], [1, 3]);
    for (x, z) in [(3, 25), (12, 25)] {
        site.fill([x, y, z], [5, 2, 2], Block::Planks);
    }
    site.search("locker", [1, y, 18], [1, 4, 2], Block::Machine);
    site.fill([4, y, 6], [3, 2, 4], Block::Crate);
    site.fill([10, y, 1], [2, 4, 2], Block::Crate);
    site.fill([10, y + HIGH - 1, 22], [2, 1, 1], Block::DeadLamp);
    // The terrace, with a wall that one kneels behind.
    site.fill([wide, y, 0], [SIZE[0] - wide, 2, deep], Block::Brick);
    site.fill([wide, y, 1], [SIZE[0] - wide - 1, 2, deep - 2], Block::Air);
    site.fill([34, y, 25], [3, 3, 3], Block::Machine);
}

fn roof(site: &mut Site) {
    let y = STOREY * 2;
    // From the terrace up to it.
    site.stairs([UPPER, STOREY, 15], [3, STOREY], Block::Concrete);
    site.fill([UPPER, STOREY, 6], [3, STOREY, 3], Block::Concrete);
    site.fill([UPPER + 2, y, 6], [1, 2, 3], Block::Rail);
    site.fill([UPPER, y, 5], [3, 2, 1], Block::Rail);
    site.walls([0, y, 0], [UPPER, 2, SIZE[1]], Block::Brick);
    site.door([UPPER - 1, y, 6], [1, 3]);
    // Gaps to look through from below the edge of it.
    for x in [6, 18] {
        site.fill([x, y, SIZE[1] - 1], [2, 2, 1], Block::Air);
        site.fill([x, y, 0], [2, 2, 1], Block::Air);
    }
    site.fill([4, y, 8], [4, 3, 3], Block::Machine);
    site.fill([15, y, 20], [3, 2, 2], Block::Pipe);
    site.search("gun_case", [10, y, 27], [3, 1, 1], Block::Rust);
}

fn front(site: &mut Site) {
    let front = SIZE[1];
    let [x, y, _] = site.sign_at([15, STOREY + 1, front]);
    site.sign([x, y, front], Block::PoliceSign, Block::Concrete);
    // A roof over the door, on two posts, and a step in front of it.
    site.fill([x - 1, HIGH - 1, front], [10, 1, 4], Block::Concrete);
    for x in [x - 1, x + 8] {
        site.fill([x, 0, front + 3], [1, HIGH - 1, 1], Block::Concrete);
    }
}
