//! A dam with a road on top of it: a lake to the north of that, a cliff and a valley to the south,
//! and galleries and a turbine hall below.
//!
//! ```text
//!  beach   |            the lake             |   beach
//!  booths ===== the road, full of cars ===== booths
//!  rocks   |      cliff, and the hall        |   rocks
//! ```
//!
//! North is -z, and x goes east. Five ways lead down from the road into the upper galleries, which
//! are as long as the dam: a tower at each end, two hatches in the walks, and the intake tower in
//! the lake. From there it goes on down to a lower gallery and to the turbine hall, twice each.
//! Nothing is a dead end.
//!
//! The layout is always the same, and so are the cars. What colour those have, which lamps are out,
//! where the crates are and on which beach one begins comes from the seed.

mod arrivals;
mod below;
mod checkpoints;
mod crest;
mod ground;
mod hall;
mod lamps;
mod road;
mod shore;

use crate::level::{BLOCK_SIZE, Block, Cell, Level};
use crate::utils::rng::Rng;
use crate::utils::vec3::Vec3;

/// 128 m by 32 m by 52 m.
const SIZE: Cell = [256, 64, 104];
/// The heights in blocks at which one stands: on the road, in the upper and the lower gallery, on
/// the catwalks of the hall and on its floor.
const ROAD: i32 = 48;
const GALLERY: i32 = 38;
const TUNNEL: i32 = 28;
const DECK: i32 = 17;
const HALL: i32 = 7;
/// How high the water of the lake and that of the river are.
const LAKE: i32 = 44;
const RIVER: i32 = 4;

/// From where to where along x or z, in blocks, without the last.
type Span = (i32, i32);

/// Where the dam is along x, and its top along z.
const DAM: Span = (52, 204);
const CREST: Span = (36, 60);
/// The road between the two walks.
const LANES: Span = (40, 56);
/// How high doors and galleries are.
const HIGH: i32 = 5;

/// A raid on the dam.
pub fn dam(seed: u64) -> Level {
    let mut rng = Rng::new(seed ^ 0x0044_414d);
    let mut level = Level::filled(SIZE, Block::Air);
    level.has_sky = true;
    level.lake = Some(LAKE as f32 * BLOCK_SIZE + 0.1);
    let ground = ground::Ground::new();
    ground.fill(&mut level);
    crest::build(&mut level);
    hall::build(&mut level);
    below::build(&mut level);
    checkpoints::build(&mut level);
    lamps::build(&mut level, &mut rng);
    road::build(&mut level, &mut rng);
    shore::build(&mut level, &ground, &mut rng);
    let begins = shore::BEGINS[rng.below(2) as usize];
    level.spawn = shore::stand(&ground, begins);
    arrivals::build(&mut level, &ground);
    level
}

/// A corner of blocks as a place in metres.
fn place([x, y, z]: Cell) -> Vec3 {
    Vec3::new(x as f32, y as f32, z as f32) * BLOCK_SIZE
}

/// The same edge at the other end.
const fn flip(x: i32) -> i32 {
    SIZE[0] - x
}

/// The same box at the other end of the dam, if `is_east`.
const fn turned([low, high]: [Cell; 2], is_east: bool) -> [Cell; 2] {
    if !is_east {
        return [low, high];
    }
    let [x, y, z] = low;
    let [to_x, to_y, to_z] = high;
    [[flip(to_x), y, z], [flip(x), to_y, to_z]]
}

/// Hollow out a room, with this on its floor.
fn hollow(level: &mut Level, low: Cell, high: Cell, floor: Block) {
    let [x, y, z] = low;
    level.fill([x, y - 1, z], [high[0], y, high[2]], floor);
    level.fill(low, high, Block::Air);
}

/// How much room there is above a step: whoever is on their way stands over three of them.
const OVER_STEPS: i32 = HIGH + 1;

/// Stairs down, of one block for each step.
struct Flight {
    /// The first step on the way down, and how high one stands before it.
    from: i32,
    top: i32,
    /// Whether it goes down along x or along z, and which way.
    along_x: bool,
    ahead: i32,
    steps: i32,
    /// From where to where it is wide, along the other axis.
    wide: Span,
}

impl Flight {
    /// Cut it out of whatever is there, and fill what is below its steps down to `foot`.
    fn build(&self, level: &mut Level, foot: i32, block: Block) {
        for i in 0..self.steps {
            let at = self.from + self.ahead * i;
            let [[x, z], [to_x, to_z]] = match self.along_x {
                true => [[at, self.wide.0], [at + 1, self.wide.1]],
                false => [[self.wide.0, at], [self.wide.1, at + 1]],
            };
            let feet = self.top - 1 - i;
            level.fill([x, feet, z], [to_x, feet + OVER_STEPS, to_z], Block::Air);
            level.fill([x, foot.min(feet - 1), z], [to_x, feet, to_z], block);
            // The first and the last are marked.
            if i == 0 || i == self.steps - 1 {
                level.fill([x, feet - 1, z], [to_x, feet, to_z], Block::Hazard);
            }
        }
    }
}

#[cfg(test)]
mod tests;
