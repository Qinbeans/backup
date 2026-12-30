//! Where the stone was broken: a tall house on the bottom of the pit, and a conveyor in a long closed
//! box that leads from it over the roads and up to the edge. One can walk up beside its belt.

use super::Land;
use super::lay::{BOTTOM, RIM};
use crate::level::rooms::site::Site;
use crate::level::{Block, Cell};

/// Where the house begins, in blocks, and how large it is.
const HOUSE: [i32; 2] = [302, 334];
const SIZE: Cell = [38, 20, 32];
/// How high its upper floor is above the lower one, and the end of the conveyor above the land.
const STOREY: i32 = 9;

/// Where the conveyor begins and ends along z, how high it is at both ends, and where it lies along x.
pub const FROM: [i32; 2] = [HOUSE[1] + SIZE[2], BOTTOM + STOREY];
pub const TO: [i32; 2] = [492, RIM + STOREY];
const LINE: [i32; 2] = [317, 324];
/// From here on it is level.
const LEVEL: i32 = 474;
const HIGH: i32 = 6;
/// So many blocks from one pair of its legs to the next, and from one window to the next.
const LEGS: i32 = 22;
const WINDOWS: i32 = 9;
/// Where the tower at its upper end begins, along x.
const TOWER: i32 = 308;

pub fn build(land: &mut Land) {
    house(&mut Site {
        level: &mut land.level,
        at: [HOUSE[0], BOTTOM, HOUSE[1]],
    });
    conveyor(land);
    tower(&mut Site {
        level: &mut land.level,
        at: [TOWER, RIM, TO[0]],
    });
    land.take(HOUSE, [SIZE[0], SIZE[2]]);
    land.take([TOWER - 2, TO[0] - 2], [30, 32]);
}

fn house(site: &mut Site) {
    let [wide, high, deep] = SIZE;
    site.fill([0, -1, 0], [wide, 1, deep], Block::Floor);
    site.walls([0, 0, 0], [wide, high, deep], Block::Rust);
    site.fill([0, high, 0], [wide, 1, deep], Block::Rust);
    site.fill([0, 0, 0], [wide, 3, 1], Block::Concrete);
    site.fill([0, 0, deep - 1], [wide, 3, 1], Block::Concrete);
    // Lorries tipped it in from the west, and it fell through the breaker.
    site.fill([0, 0, 8], [1, 8, 9], Block::Air);
    site.fill([12, 0, 9], [10, 6, 8], Block::Machine);
    site.fill([14, 6, 11], [6, 6, 4], Block::Pipe);
    site.fill([13, 0, 8], [8, 2, 1], Block::Hazard);
    // The upper floor goes around it.
    site.fill([1, STOREY - 1, 1], [wide - 2, 1, deep - 2], Block::Grating);
    site.fill([11, STOREY - 1, 8], [12, 1, 10], Block::Air);
    site.fill([14, 6, 11], [6, 6, 4], Block::Pipe);
    site.fill([10, STOREY, 7], [14, 2, 1], Block::Rail);
    site.fill([10, STOREY, 18], [14, 2, 1], Block::Rail);
    site.fill([10, STOREY, 8], [1, 2, 10], Block::Rail);
    site.fill([23, STOREY, 8], [1, 2, 10], Block::Rail);
    // Up to it along the east wall.
    site.fill([wide - 5, STOREY - 1, 16], [4, 1, 8], Block::Air);
    site.stairs([wide - 5, 0, 23], [4, STOREY], Block::Concrete);
    site.fill([wide - 6, STOREY, 16], [1, 2, 8], Block::Rail);
    // Ways in on every side.
    site.door([4, 0, 0], [4, 1]);
    site.door([27, 0, 0], [3, 1]);
    site.door([wide - 1, 0, 3], [1, 4]);
    site.door([5, 0, deep - 1], [4, 1]);
    for x in [6, 28] {
        site.window([x, STOREY, 0], [4, 1]);
        site.window([x, STOREY, deep - 1], [4, 1]);
    }
    for z in [4, 22] {
        site.window([0, STOREY, z], [1, 4]);
        site.window([wide - 1, STOREY, z], [1, 4]);
    }
    site.search("locker", [1, STOREY, 14], [1, 4, 2], Block::Machine);
    site.search("chest", [25, STOREY, deep - 2], [2, 1, 1], Block::Machine);
    site.search("shelf", [24, 0, deep - 2], [4, 3, 1], Block::Planks);
    site.fill([4, 0, 20], [4, 3, 3], Block::Crate);
    site.fill([25, 0, 19], [3, 2, 5], Block::Crate);
    site.fill([3, STOREY, 26], [3, 2, 2], Block::Crate);
    for (at, lamp) in [
        ([6, high - 1, 6], Block::SodiumLamp),
        ([28, high - 1, 24], Block::SodiumLamp),
        ([28, STOREY - 2, 6], Block::SodiumLamp),
        ([6, STOREY - 2, 18], Block::SodiumLamp),
    ] {
        site.fill(at, [2, 1, 1], lamp);
    }
}

/// How high the floor of the conveyor is. It goes up steeply at first, to be over the rock faces.
pub fn floor(z: i32) -> i32 {
    let steep = FROM[1] + z - FROM[0];
    steep.min(TO[1] - (LEVEL - z) * 11 / 20).min(TO[1])
}

fn conveyor(land: &mut Land) {
    let [low, end] = LINE;
    for z in FROM[0]..TO[0] {
        let y = floor(z);
        let past = (z - FROM[0]) % LEGS;
        if past / 2 == LEGS / 4 {
            for x in [low, end - 1] {
                let foot = land.ground.high([x, z]);
                land.level
                    .fill([x, foot, z], [x + 1, y - 1, z + 1], Block::Concrete);
                land.take([x, z], [1, 1]);
            }
        }
        let level = &mut land.level;
        level.fill([low, y - 1, z], [end, y + HIGH + 1, z + 1], Block::Rust);
        level.fill([low + 1, y, z], [end - 1, y + HIGH, z + 1], Block::Air);
        // The belt, with some of the stone still on it.
        level.fill([low + 1, y, z], [low + 3, y + 1, z + 1], Block::Pipe);
        if z % 13 < 5 {
            level.set([low + 1, y + 1, z], Block::Crate);
        }
        if (z - FROM[0]) % WINDOWS < 2 {
            let x = if z / WINDOWS % 2 == 0 { low } else { end - 1 };
            level.fill([x, y + 2, z], [x + 1, y + 4, z + 1], Block::Air);
        }
        if (z - FROM[0]) % LEGS == LEGS - 4 {
            let lamp = [Block::SodiumLamp, Block::DeadLamp][(z / LEGS % 2) as usize];
            level.set([low + 4, y + HIGH - 1, z], lamp);
        }
    }
    // Into the house.
    let y = FROM[1];
    let from = [low + 1, y, FROM[0] - 1];
    land.level
        .fill(from, [end - 1, y + HIGH, FROM[0]], Block::Air);
}

/// The tower at the upper end, over a road for the lorries that were filled below it.
fn tower(site: &mut Site) {
    let (wide, high, deep) = (24, STOREY + 9, 24);
    for (x, z) in [(0, 0), (wide - 2, 0), (0, deep - 2), (wide - 2, deep - 2)] {
        site.fill([x, 0, z], [2, STOREY, 2], Block::Concrete);
    }
    let y = STOREY;
    site.fill([0, y - 1, 0], [wide, 1, deep], Block::Floor);
    site.walls([0, y, 0], [wide, high - y, deep], Block::Rust);
    site.fill([0, high, 0], [wide, 1, deep], Block::Rust);
    let [low, end] = LINE.map(|x| x - TOWER);
    site.fill([low + 1, y, 0], [end - low - 2, HIGH, 1], Block::Air);
    // What the belt fell into.
    site.fill([low - 5, y, 6], [6, 5, 6], Block::Machine);
    site.fill([low - 4, y - 3, 7], [3, 2, 4], Block::Pipe);
    // Down along its east side to the ground.
    site.fill([wide - 5, y - 1, 10], [4, 1, 8], Block::Air);
    site.stairs([wide - 5, 0, 17], [4, STOREY], Block::Concrete);
    site.fill([wide - 6, y, 10], [1, 2, 8], Block::Rail);
    site.fill([wide - 6, y, 18], [5, 2, 1], Block::Rail);
    for z in [4, 14] {
        site.window([0, y, z], [1, 4]);
    }
    site.window([4, y, deep - 1], [4, 1]);
    site.search("chest", [2, y, deep - 2], [2, 1, 1], Block::Machine);
    site.fill([2, y, 2], [2, 2, 3], Block::Crate);
    site.fill([10, high - 1, 14], [2, 1, 1], Block::SodiumLamp);
    site.fill([12, y - 2, 12], [2, 1, 2], Block::SodiumLamp);
}
