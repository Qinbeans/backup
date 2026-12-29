//! The bridge over the gorge: a grating between two rails, of which some are gone.

use super::lay::BRIDGE;
use super::{Land, cell};
use crate::level::Block;

/// Half as wide as it is, in blocks.
const HALF: i32 = 2;

pub fn build(land: &mut Land) {
    let [[from, z], [to, _]] = BRIDGE.map(cell);
    let y = land.ground.high([from, z]);
    // It lies on the ground at its ends, and only where there is none it is one.
    for x in from..=to {
        for z in z - HALF..z + HALF {
            if land.ground.high([x, z]) < y {
                land.level
                    .fill([x, y - 1, z], [x + 1, y, z + 1], Block::Grating);
            }
        }
        let is_over = land.ground.high([x, z]) < y - 1;
        for (side, gap) in [(z - HALF - 1, 0), (z + HALF, 7)] {
            if is_over && (x + gap) % 13 > 3 {
                land.level
                    .fill([x, y - 1, side], [x + 1, y + 2, side + 1], Block::Rail);
            }
        }
    }
    let long = to - from + 1;
    land.take([from, z - HALF - 1], [long, HALF * 2 + 2]);
    // Two posts at each end, to find it by.
    for x in [from + 5, to - 5] {
        for side in [z - HALF - 1, z + HALF] {
            let y = land.ground.high([x, side]);
            land.level
                .fill([x, y, side], [x + 1, y + 5, side + 1], Block::Rust);
        }
    }
}
