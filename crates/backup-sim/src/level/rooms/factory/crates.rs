//! Crates, which are somewhere else in every raid.

use super::{GROUND, Span, doors};
use crate::level::{Block, Level};
use crate::utils::rng::Rng;

/// The edge of a crate, in blocks.
const CRATE: i32 = 2;
/// How many places are tried, in each part of the level.
const TRIES: u32 = 400;
/// Along x and z, counted in crates, and how many stacks stand there.
const PARTS: [(Span, Span, u32); 9] = [
    // The hall: north and south of the channel, and beside it.
    ((11, 47), (9, 14), 5),
    ((11, 47), (18, 21), 4),
    ((11, 47), (24, 27), 4),
    ((11, 47), (31, 36), 5),
    // The corridors.
    ((3, 55), (2, 5), 4),
    ((3, 55), (39, 42), 4),
    // The rooms.
    ((1, 8), (6, 15), 2),
    ((4, 8), (17, 27), 2),
    ((50, 57), (31, 38), 2),
];

pub fn build(level: &mut Level, rng: &mut Rng) {
    for ((x, to_x), (z, to_z), stacks) in PARTS {
        let mut left = stacks;
        for _ in 0..TRIES {
            let at_x = CRATE * (x + rng.below((to_x - x) as u32) as i32);
            let at_z = CRATE * (z + rng.below((to_z - z) as u32) as i32);
            if left == 0 || !has_room(level, at_x, at_z) {
                continue;
            }
            // Now and then one on top, which one cannot see over.
            let high = if rng.below(3) == 0 { 2 } else { 1 };
            let top = [at_x + CRATE, GROUND + CRATE * high, at_z + CRATE];
            level.fill([at_x, GROUND, at_z], top, Block::Crate);
            left -= 1;
        }
    }
}

/// Whether one can still walk around whatever stands there, and through every door.
fn has_room(level: &Level, x: i32, z: i32) -> bool {
    let around = |at: i32| at - CRATE..at + CRATE * 2;
    !doors::is_near(x, z)
        && !doors::is_near(x + CRATE - 1, z + CRATE - 1)
        && around(x).all(|x| {
            around(z).all(|z| {
                let is_open = |y: i32| !level.block([x, y, z]).is_solid();
                (GROUND..GROUND + 5).all(is_open) && !is_open(GROUND - 1)
            })
        })
}
