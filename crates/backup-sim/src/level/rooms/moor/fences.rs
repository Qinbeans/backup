//! The high fence around it all, and old walls of stones without mortar, which are good to lie
//! behind.

use super::ground::FENCE;
use super::lay::{GATES, WALLS};
use super::{Land, SIZE, cell};
use crate::level::Block;

const HIGH: i32 = 6;
/// And nobody gets over it within so many blocks above that.
const OVER: i32 = 16;
/// So many blocks from one of its posts to the next.
const POSTS: i32 = 10;
/// Half as wide as the gap for a road is, in blocks.
const GATE: i32 = 6;
/// The stones are so long without a gap, and a gap is so long, in blocks.
const STONES: i32 = 13;
const GAP: i32 = 4;

pub fn build(land: &mut Land) {
    for [from, to] in WALLS {
        wall(land, cell(from), cell(to));
    }
    let [low, to_x, to_z] = [FENCE, SIZE[0] - FENCE - 1, SIZE[2] - FENCE - 1];
    for x in low..=to_x {
        fence(land, [x, low], x);
        fence(land, [x, to_z], x);
    }
    for z in low + 1..to_z {
        fence(land, [low, z], z);
        fence(land, [to_x, z], z);
    }
}

/// One column of the fence, from the lowest ground beside it up.
fn fence(land: &mut Land, [x, z]: [i32; 2], along: i32) {
    let beside = [[x, z], [x - 1, z], [x + 1, z], [x, z - 1], [x, z + 1]];
    let highs = beside.map(|at| land.ground.high(at));
    let most = highs.into_iter().fold(0, i32::max);
    let y = land.ground.high([x, z]);
    // The roads go out in the west and in the east.
    let is_end = x == FENCE || x == SIZE[0] - FENCE - 1;
    let mut gates = GATES.iter().map(|gate| cell(*gate));
    let is_gate =
        is_end && gates.any(|gate| (gate[0] - x).abs() < 40 && (gate[1] - z).abs() < GATE);
    let block = match along % POSTS {
        0 => Block::Rust,
        _ if is_gate => Block::Hazard,
        _ => Block::Rail,
    };
    let top = (most + HIGH + OVER).min(SIZE[1]);
    land.level
        .fill([x, y, z], [x + 1, top, z + 1], Block::Brink);
    let high = if block == Block::Hazard {
        y + 2
    } else {
        most + HIGH
    };
    land.level.fill([x, y, z], [x + 1, high, z + 1], block);
    land.take([x, z], [1, 1]);
}

/// It goes up and down with the ground, and now and then it has fallen in.
fn wall(land: &mut Land, [x, z]: [i32; 2], [to_x, to_z]: [i32; 2]) {
    let columns = (z..=to_z).flat_map(|z| (x..=to_x).map(move |x| [x, z]));
    for (i, [x, z]) in (0..).zip(columns) {
        let part = i % (STONES + GAP);
        if part >= STONES || !land.is_free([x, z], [1, 1], 0) {
            continue;
        }
        let y = land.ground.high([x, z]);
        // Its ends are lower than the rest.
        let high = if part == 0 || part == STONES - 1 {
            1
        } else {
            2
        };
        land.level
            .fill([x, y, z], [x + 1, y + high, z + 1], Block::Rock);
        land.take([x, z], [1, 1]);
    }
}
