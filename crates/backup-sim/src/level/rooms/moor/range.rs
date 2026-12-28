//! The lane: a shelter to shoot from at its west end, the butts at its east end, and between them
//! boards to shoot at and posts that say how far it is.

use super::{BUTTS, Land, SHELTER, Spot, cell};
use crate::level::{Block, Cell};

/// From here distances are counted, along x in metres.
const LINE: f32 = 34.0;
/// How far out there are posts, in metres. They have one stripe for each fifty.
const FAR: [i32; 3] = [50, 100, 150];
const POSTS: [f32; 2] = [71.0, 88.5];
const BOARDS: [Spot; 7] = [
    [58.0, 74.0],
    [59.5, 82.0],
    [84.5, 79.0],
    [109.0, 73.0],
    [134.5, 78.0],
    [160.0, 82.0],
    [184.5, 75.0],
];

pub fn build(land: &mut Land) {
    shelter(land);
    butts(land);
    for metres in FAR {
        for z in POSTS {
            post(land, [LINE + metres as f32, z], metres / 50);
        }
    }
    for spot in BOARDS {
        board(land, spot);
    }
}

/// A roof on posts, open to the lane, with a table in front of each place.
fn shelter(land: &mut Land) {
    let size = [12, 36];
    let [x, y, z] = land.corner(SHELTER, size);
    let [to_x, to_z] = [x + size[0], z + size[1]];
    let level = &mut land.level;
    level.fill([x, y - 1, z], [to_x, y, to_z], Block::Concrete);
    level.fill([x, y, z], [x + 1, y + 6, to_z], Block::Concrete);
    for z in [z, to_z - 1] {
        level.fill([x, y, z], [x + 6, y + 6, z + 1], Block::Concrete);
    }
    for z in [z + 6, to_z - 10] {
        level.fill([x, y, z], [x + 1, y + 4, z + 4], Block::Air);
    }
    level.fill([x, y + 6, z], [to_x + 1, y + 7, to_z], Block::Rust);
    for i in 0..4 {
        let z = z + 1 + i * 11;
        level.fill([to_x - 1, y, z], [to_x, y + 6, z + 1], Block::Concrete);
        if i == 3 {
            continue;
        }
        // One lies down on it, or stands behind it.
        level.fill([to_x - 2, y, z + 4], [to_x, y + 2, z + 8], Block::Planks);
        let lamp = if i == 1 {
            Block::SodiumLamp
        } else {
            Block::DeadLamp
        };
        level.fill([x + 5, y + 5, z + 5], [x + 6, y + 6, z + 7], lamp);
    }
    level.fill([to_x, y - 1, z], [to_x + 1, y, to_z], Block::Hazard);
    land.take([x - 1, z - 1], [size[0] + 3, size[1] + 2]);
}

/// A wall, and behind it a covered way for those who looked after the targets that stand on it.
/// Behind that there is only sand.
fn butts(land: &mut Land) {
    let size = [9, 40];
    let [x, y, z] = land.corner(BUTTS, size);
    let [to_x, to_z] = [x + size[0], z + size[1]];
    let level = &mut land.level;
    level.fill([x, y - 1, z], [to_x, y, to_z], Block::Floor);
    level.fill([x, y, z], [x + 1, y + 5, to_z], Block::Concrete);
    level.fill([x, y + 5, z], [x + 6, y + 6, to_z], Block::Concrete);
    for i in 0..5 {
        let z = z + i * 9;
        level.fill([x + 5, y, z + 1], [x + 6, y + 5, z + 2], Block::Concrete);
        level.fill([x + 1, y + 6, z], [x + 2, y + 10, z + 4], Block::Planks);
    }
    for z in [z + 12, z + 25] {
        level.fill([x, y, z], [x + 1, y + 4, z + 3], Block::Air);
    }
    level.fill(
        [x + 2, y + 4, z + 18],
        [x + 3, y + 5, z + 20],
        Block::GreenLamp,
    );
    land.take([x - 1, z - 1], [size[0] + 2, size[1] + 2]);
}

fn post(land: &mut Land, spot: Spot, stripes: i32) {
    let [x, z] = cell(spot);
    let y = land.ground.high([x, z]);
    let top = y + 2 + stripes * 2;
    land.level
        .fill([x, y, z], [x + 1, top, z + 1], Block::Concrete);
    for i in 0..stripes {
        let y = y + 2 + i * 2;
        land.level
            .fill([x, y, z], [x + 1, y + 1, z + 1], Block::Hazard);
    }
    land.take([x, z], [1, 1]);
}

/// Two posts and boards between them, as large as somebody.
fn board(land: &mut Land, spot: Spot) {
    let [x, z] = cell(spot);
    let highs = [z, z + 3].map(|z| land.ground.high([x, z]));
    let y = highs[0].max(highs[1]);
    for (z, high) in [z, z + 3].into_iter().zip(highs) {
        fill(land, [x, high, z], [x + 1, y + 1, z + 1], Block::Planks);
    }
    fill(land, [x, y + 1, z], [x + 1, y + 4, z + 4], Block::Planks);
    land.take([x, z], [1, 4]);
}

fn fill(land: &mut Land, low: Cell, high: Cell, block: Block) {
    land.level.fill(low, high, block);
}
