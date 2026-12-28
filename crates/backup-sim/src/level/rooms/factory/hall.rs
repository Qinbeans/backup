//! The hall itself: the channel, the pumps and the tanks.

use super::{CHANNEL, GROUND, HIGH_CEILING, Span, hollow};
use crate::level::{Block, Level};

/// Along x and along z.
pub const X: Span = (18, 98);
pub const Z: Span = (12, 76);
const CHANNEL_X: Span = (24, 92);
const CHANNEL_Z: Span = (42, 48);
/// Where one crosses the channel without going down.
const BRIDGE: Span = (55, 61);

pub fn build(level: &mut Level) {
    let low = [X.0, GROUND, Z.0];
    let high = [X.1, HIGH_CEILING, Z.1];
    hollow(level, low, high, Block::Floor, Block::Tile);
    channel(level);
    for (x, z, to_channel) in [(28, 27, 1), (62, 27, 1), (58, 53, -1), (78, 53, -1)] {
        pump(level, x, z, to_channel);
    }
    for (x, z, high) in [(82, 26, 12), (26, 56, 14), (40, 54, 9)] {
        tank(level, x, z, high);
    }
    // Pillars, and the beams they carry.
    for x in [24, 48, 74, 90] {
        level.fill([x, 19, Z.0], [x + 2, 21, Z.1], Block::Rust);
        for z in [23, 64] {
            level.fill(
                [x, GROUND, z],
                [x + 2, HIGH_CEILING, z + 2],
                Block::Concrete,
            );
            level.fill([x, GROUND, z], [x + 2, GROUND + 2, z + 2], Block::Hazard);
        }
    }
    // The crane stopped here.
    level.fill([X.0, 17, 34], [X.1, 19, 35], Block::Rust);
    level.fill([X.0, 17, 58], [X.1, 19, 59], Block::Rust);
    level.fill([70, 17, 34], [73, 19, 59], Block::Hazard);
    level.fill([70, 13, 44], [73, 17, 47], Block::Machine);
}

fn channel(level: &mut Level) {
    let ((x, to_x), (z, to_z)) = (CHANNEL_X, CHANNEL_Z);
    level.fill([x, CHANNEL - 1, z], [to_x, CHANNEL, to_z], Block::WetFloor);
    level.fill([x, CHANNEL, z], [to_x, GROUND, to_z], Block::Air);
    // Water has run over its edges.
    for (x, z) in [(38, 38), (48, 48), (74, 38), (70, 48)] {
        level.fill([x, GROUND - 1, z], [x + 7, GROUND, z + 4], Block::WetFloor);
    }
    // Steps down, at both ends and twice on both sides.
    for x in [x, to_x - 2] {
        level.fill([x, CHANNEL, z], [x + 2, CHANNEL + 1, to_z], Block::Concrete);
    }
    for x in [42, 74] {
        for z in [z, to_z - 2] {
            level.fill(
                [x, CHANNEL, z],
                [x + 4, CHANNEL + 1, z + 2],
                Block::Concrete,
            );
        }
    }
    let (low, high) = ([BRIDGE.0, GROUND - 1, z], [BRIDGE.1, GROUND, to_z]);
    level.fill(low, high, Block::Grating);
}

/// 6 m by 4.5 m, on a plinth that one can walk on. Its pipe goes to the channel, which is
/// further along z, or back.
fn pump(level: &mut Level, x: i32, z: i32, to_channel: i32) {
    let y = GROUND;
    level.fill([x, y, z], [x + 12, y + 1, z + 9], Block::Concrete);
    // The pump, its motor, and the pipe down from the roof.
    level.fill([x + 2, y + 1, z + 2], [x + 8, y + 6, z + 7], Block::Machine);
    level.fill([x + 3, y + 6, z + 2], [x + 7, y + 7, z + 6], Block::Rust);
    level.fill(
        [x + 4, y + 7, z + 3],
        [x + 6, HIGH_CEILING, z + 5],
        Block::Pipe,
    );
    level.fill([x + 8, y + 1, z + 3], [x + 11, y + 3, z + 6], Block::Rust);
    level.fill([x + 8, y + 1, z + 3], [x + 9, y + 4, z + 6], Block::Hazard);
    let (from, to) = if to_channel > 0 {
        (z + 7, CHANNEL_Z.0 + 1)
    } else {
        (CHANNEL_Z.1 - 1, z + 2)
    };
    level.fill([x + 4, y, from], [x + 6, y + 2, to], Block::Pipe);
}

/// Round, 4 m across.
fn tank(level: &mut Level, x: i32, z: i32, high: i32) {
    for (dx, dz) in (0..8).flat_map(|x| (0..8).map(move |z| (x, z))) {
        let (from_x, from_z) = (dx * 2 - 7, dz * 2 - 7);
        if from_x * from_x + from_z * from_z > 66 {
            continue;
        }
        for y in 0..high {
            let block = match y {
                0 => Block::Concrete,
                3 => Block::Hazard,
                _ => Block::Rust,
            };
            level.set([x + dx, GROUND + y, z + dz], block);
        }
    }
    let (low, high) = ([x + 3, GROUND + high, z + 3], [x + 5, HIGH_CEILING, z + 5]);
    level.fill(low, high, Block::Pipe);
}
