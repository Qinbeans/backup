//! The ways between the hall, the corridors and the rooms. One of them is shut in every raid,
//! and there always is another way.

use super::{GROUND, Span, UPPER};
use crate::level::{Block, Cell, Level};
use crate::utils::rng::Rng;

/// How high they are, in blocks.
const HIGH: i32 = 5;

pub struct Door {
    x: Span,
    y: i32,
    z: Span,
    /// Whether it can be shut.
    shuts: bool,
}

const fn door(x: Span, y: i32, z: Span, shuts: bool) -> Door {
    Door { x, y, z, shuts }
}

const DOORS: [Door; 21] = [
    // Between the lift, the store and the lockers.
    door((8, 12), GROUND, (32, 34), true),
    door((8, 12), GROUND, (54, 56), true),
    // The hall, from the west.
    door((16, 18), GROUND, (22, 26), true),
    door((16, 18), GROUND, (40, 48), false),
    door((16, 18), GROUND, (62, 66), true),
    // From the east.
    door((98, 100), GROUND, (22, 26), true),
    door((98, 100), GROUND, (45, 51), false),
    door((98, 100), GROUND, (66, 70), true),
    // From the corridors.
    door((46, 50), GROUND, (10, 12), true),
    door((84, 88), GROUND, (10, 12), true),
    door((28, 32), GROUND, (76, 78), true),
    door((62, 66), GROUND, (76, 78), true),
    // The corridors, from the rooms.
    door((8, 12), GROUND, (10, 12), true),
    door((104, 108), GROUND, (10, 12), true),
    door((8, 12), GROUND, (76, 78), true),
    door((104, 108), GROUND, (76, 78), true),
    // Between the rooms in the east.
    door((102, 106), GROUND, (38, 40), true),
    door((102, 106), GROUND, (60, 62), true),
    // The control room, and the stairs to it from the catwalk.
    door((98, 100), UPPER, (14, 18), false),
    door((109, 114), UPPER, (38, 40), false),
    door((98, 100), UPPER, (40, 44), false),
];

impl Door {
    fn opening(&self) -> (Cell, Cell) {
        let low = [self.x.0, self.y, self.z.0];
        (low, [self.x.1, self.y + HIGH, self.z.1])
    }
}

/// The lowest and the highest cell of each, without the highest.
#[cfg(test)]
pub fn openings() -> impl Iterator<Item = (Cell, Cell)> {
    DOORS.iter().map(Door::opening)
}

pub fn build(level: &mut Level, rng: &mut Rng) {
    let can: Vec<usize> = (0..DOORS.len()).filter(|i| DOORS[*i].shuts).collect();
    let shut = can[rng.below(can.len() as u32) as usize];
    for (i, door) in DOORS.iter().enumerate() {
        let (low, high) = door.opening();
        if i != shut {
            level.fill(low, high, Block::Air);
            continue;
        }
        level.fill(low, high, Block::Rust);
        let stripe = [high[0], door.y + 3, high[2]];
        level.fill([low[0], door.y + 2, low[2]], stripe, Block::Hazard);
    }
}

/// Whether something on the ground there would stand in a door or right in front of one.
pub fn is_near(x: i32, z: i32) -> bool {
    let within = |(low, high): Span, at: i32| (low - 3..high + 3).contains(&at);
    DOORS
        .iter()
        .any(|door| within(door.x, x) && within(door.z, z))
}
