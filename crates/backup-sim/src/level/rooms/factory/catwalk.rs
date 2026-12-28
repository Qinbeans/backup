//! The catwalks along the walls of the hall and across it, and the stairs up to them.

use super::{GROUND, Span, UPPER, hall};
use crate::level::{Block, Level};

/// How wide they are, with the rail.
const WIDE: i32 = 5;
/// The one across, which has a rail on both sides.
const ACROSS: Span = (51, 57);
/// So many steps, of 1 m each, which rise by a block.
const STEPS: i32 = UPPER - GROUND;
/// How far the stairs come out of the catwalk that they lead to.
const STAIRS: i32 = 4;

pub fn build(level: &mut Level) {
    let ((x, to_x), (z, to_z)) = (hall::X, hall::Z);
    // The floor first, then the rails, which are open where two catwalks meet.
    walk(level, (x, to_x), (z, z + WIDE));
    walk(level, (x, to_x), (to_z - WIDE, to_z));
    walk(level, (x, x + WIDE), (z, to_z));
    walk(level, (to_x - WIDE, to_x), (z, to_z));
    walk(level, ACROSS, (z, to_z));
    let (west, east) = (x + WIDE - 1, to_x - WIDE);
    let (north, south) = (z + WIDE - 1, to_z - WIDE);
    for z in [north, south] {
        rail(level, (west, ACROSS.0 + 1), (z, z + 1));
        rail(level, (ACROSS.1 - 1, east + 1), (z, z + 1));
    }
    for x in [west, ACROSS.0, ACROSS.1 - 1, east] {
        rail(level, (x, x + 1), (north, south + 1));
    }
    // Posts under the inner edge.
    for x in [west, 38, ACROSS.0, 66, 82, east] {
        for z in [north, south] {
            post(level, x, z);
        }
    }
    for x in [ACROSS.0, ACROSS.1 - 1] {
        for z in [36, 53] {
            post(level, x, z);
        }
    }
    // Up in the north-west and in the south-east.
    stairs(level, 24, 1, north + 1, north);
    stairs(level, 92, -1, south - STAIRS, south);
}

fn walk(level: &mut Level, x: Span, z: Span) {
    level.fill([x.0, UPPER - 1, z.0], [x.1, UPPER, z.1], Block::Grating);
}

/// 1 m high.
fn rail(level: &mut Level, x: Span, z: Span) {
    level.fill([x.0, UPPER, z.0], [x.1, UPPER + 2, z.1], Block::Rail);
}

fn post(level: &mut Level, x: i32, z: i32) {
    level.fill([x, GROUND, z], [x + 1, UPPER - 1, z + 1], Block::Rust);
}

/// What a step is made of: the first and the last are marked.
pub fn step_block(step: i32, steps: i32, usual: Block) -> Block {
    match step {
        0 => Block::Hazard,
        n if n == steps - 1 => Block::Hazard,
        _ => usual,
    }
}

/// From `x` on, which way `along` says, beside a catwalk whose rail is at `opens`.
fn stairs(level: &mut Level, x: i32, along: i32, z: i32, opens: i32) {
    for step in 0..STEPS {
        let at = x + along * step * 2;
        let at = if along > 0 { at } else { at - 2 };
        let high = [at + 2, GROUND + step + 1, z + STAIRS];
        level.fill([at, GROUND, z], high, step_block(step, STEPS, Block::Rust));
    }
    // At the top one turns to the catwalk.
    let top = x + along * STEPS * 2;
    let top = if along > 0 { top } else { top - STAIRS };
    walk(level, (top, top + STAIRS), (z, z + STAIRS));
    let end = if along > 0 { top + STAIRS - 1 } else { top };
    rail(level, (end, end + 1), (z, z + STAIRS));
    let aside = if opens < z { z + STAIRS - 1 } else { z };
    rail(level, (top, top + STAIRS), (aside, aside + 1));
    let gap = if along > 0 {
        (top, end)
    } else {
        (end + 1, top + STAIRS)
    };
    let high = [gap.1, UPPER + 2, opens + 1];
    level.fill([gap.0, UPPER, opens], high, Block::Air);
}
