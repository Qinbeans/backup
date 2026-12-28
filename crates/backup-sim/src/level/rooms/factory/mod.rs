//! The dead pump hall: 58 m by 44 m, walls included.
//!
//! North is -z, and x goes east. The lift is in the west. The hall is in the middle, with a
//! channel down its length, two rows of pumps and tanks, and catwalks 4 m up around it and
//! across. A corridor runs along its north and its south side, and rooms at both ends join
//! them, so that there is a way around everything:
//!
//! ```text
//! north corridor ------------------------------------------
//! store    |  stairs                      |  valve room (control room above it)
//! lift     |  hall, with the channel      |  stairwell
//! lockers  |                      stairs  |  generator room
//! south corridor ------------------------------------------
//! ```
//!
//! The layout is always the same. Which door is shut, which lamps are out and where the
//! crates are comes from the seed.

mod arrivals;
mod catwalk;
mod corridors;
mod crates;
mod doors;
mod hall;
mod lamps;
mod rooms;

use crate::level::{BLOCK_SIZE, Block, Cell, Level};
use crate::utils::rng::Rng;
use crate::utils::vec3::Vec3;

const SIZE: Cell = [116, 24, 88];
/// The heights in blocks at which one stands: in the channel, on the ground, and on the
/// catwalks and in the control room.
const CHANNEL: i32 = 1;
const GROUND: i32 = 3;
const UPPER: i32 = 11;
/// The ceilings of the corridors and of the rooms on the ground, and that of the hall.
const LOW_CEILING: i32 = 9;
const HIGH_CEILING: i32 = 22;

/// From where to where along x or z, in blocks, without the last.
type Span = (i32, i32);

pub fn factory(seed: u64) -> Level {
    let mut rng = Rng::new(seed ^ 0x50_554d_5053);
    let mut level = Level::filled(SIZE, Block::Concrete);
    hall::build(&mut level);
    corridors::build(&mut level);
    rooms::build(&mut level);
    catwalk::build(&mut level);
    doors::build(&mut level, &mut rng);
    lamps::build(&mut level, &mut rng);
    crates::build(&mut level, &mut rng);
    level.spawn = place([5, GROUND, 44]);
    arrivals::build(&mut level);
    level
}

/// A corner of blocks as a place in metres.
fn place([x, y, z]: Cell) -> Vec3 {
    Vec3::new(x as f32, y as f32, z as f32) * BLOCK_SIZE
}

/// Hollow out a room, with this on its floor and on its walls, up to 1.5 m.
fn hollow(level: &mut Level, low: Cell, high: Cell, floor: Block, walls: Block) {
    let [x, y, z] = low;
    let [to_x, _, to_z] = high;
    level.fill([x - 1, y, z - 1], [to_x + 1, y + 3, to_z + 1], walls);
    level.fill([x, y - 1, z], [to_x, y, to_z], floor);
    level.fill(low, high, Block::Air);
}

#[cfg(test)]
mod tests;
