//! The two corridors along the hall. Walls stand out into them by turns, so that nobody sees
//! from one end to the other.

use super::{GROUND, LOW_CEILING, Span, hollow};
use crate::level::{Block, Level};

const X: Span = (2, 114);
const NORTH: Span = (3, 10);
const SOUTH: Span = (78, 85);
/// How far those walls stand out, of the seven blocks there are.
const OUT: i32 = 3;

pub fn build(level: &mut Level) {
    for (z, to_z) in [NORTH, SOUTH] {
        let (low, high) = ([X.0, GROUND, z], [X.1, LOW_CEILING, to_z]);
        hollow(level, low, high, Block::Floor, Block::Rust);
    }
    // Along the outer walls, above the heads.
    for z in [NORTH.0, SOUTH.1 - 2] {
        level.fill(
            [X.0, LOW_CEILING - 2, z],
            [X.1, LOW_CEILING, z + 2],
            Block::Pipe,
        );
    }
    for (x, is_outer) in [(16, true), (38, false), (60, true), (76, false), (96, true)] {
        for ((z, to_z), outer_first) in [(NORTH, true), (SOUTH, false)] {
            let from = if is_outer == outer_first {
                z
            } else {
                to_z - OUT
            };
            let high = [x + 2, LOW_CEILING, from + OUT];
            level.fill([x, GROUND, from], high, Block::Concrete);
        }
    }
    // Pools under where it drips.
    for (x, z) in [(26, 5), (84, 4), (50, 80), (88, 79)] {
        level.fill([x, GROUND - 1, z], [x + 6, GROUND, z + 4], Block::WetFloor);
    }
}
