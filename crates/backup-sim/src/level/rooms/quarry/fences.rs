//! The high fence around it all.

use super::ground::FENCE;
use super::lay::GATES;
use super::{Land, SIZE, cell};
use crate::level::Block;

const HIGH: i32 = 6;
/// And nobody gets over it within so many blocks above that.
const OVER: i32 = 16;
/// So many blocks from one of its posts to the next.
const POSTS: i32 = 10;
/// Half as wide as the gap for a road is, in blocks, and how far a gate is from its fence at most.
const GATE: i32 = 6;
const NEAR: i32 = 40;

pub fn build(land: &mut Land) {
    let [low, to_x, to_z] = [FENCE, SIZE[0] - FENCE - 1, SIZE[2] - FENCE - 1];
    for x in low..=to_x {
        fence(land, [x, low], x, 0);
        fence(land, [x, to_z], x, 0);
    }
    for z in low + 1..to_z {
        fence(land, [low, z], z, 1);
        fence(land, [to_x, z], z, 1);
    }
}

/// One column of the fence, from the lowest ground beside it up. `axis` is the one it goes along.
fn fence(land: &mut Land, [x, z]: [i32; 2], along: i32, axis: usize) {
    let beside = [[x, z], [x - 1, z], [x + 1, z], [x, z - 1], [x, z + 1]];
    let highs = beside.map(|at| land.ground.high(at));
    let most = highs.into_iter().fold(0, i32::max);
    let y = land.ground.high([x, z]);
    let at = [x, z];
    let across = 1 - axis;
    let mut gates = GATES.iter().map(|gate| cell(*gate));
    // The road to a gate goes on in a straight line.
    let is_gate = gates.any(|gate| {
        (gate[across] - at[across]).abs() < NEAR && (gate[axis] - at[axis]).abs() < GATE
    });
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
