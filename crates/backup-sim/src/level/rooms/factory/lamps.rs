//! What light there is. Some lamps have gone out, and some are about to.

use super::{HIGH_CEILING, LOW_CEILING, UPPER};
use crate::level::{Block, Cell, Level};
use crate::utils::rng::Rng;

/// How high the lamps hang in the hall.
const HANG: i32 = 13;
/// Of a hundred lamps, how many are dead and how many are dying.
const DEAD: u32 = 18;
const DYING: u32 = 13;

pub fn build(level: &mut Level, rng: &mut Rng) {
    use Block::{GreenLamp, SodiumLamp};
    // One is always led from the lift into the hall.
    long(level, [9, LOW_CEILING, 43], SodiumLamp);
    hang(level, 30, 45, SodiumLamp);
    // The other lamps of the hall, large, on a pipe.
    for (x, z) in [
        (46, 40),
        (62, 45),
        (84, 45),
        (58, 22),
        (78, 22),
        (36, 65),
        (68, 65),
        (90, 51),
        (25, 35),
    ] {
        let lamp = state(SodiumLamp, rng);
        hang(level, x, z, lamp);
    }
    // Under the catwalks, in the corridors and in the rooms.
    let lamps = [
        ([32, UPPER - 1, 13], SodiumLamp),
        ([70, UPPER - 1, 13], SodiumLamp),
        ([92, UPPER - 1, 13], GreenLamp),
        ([44, UPPER - 1, 74], GreenLamp),
        ([80, UPPER - 1, 74], SodiumLamp),
        ([19, UPPER - 1, 32], GreenLamp),
        ([19, UPPER - 1, 64], SodiumLamp),
        ([95, UPPER - 1, 34], SodiumLamp),
        ([10, LOW_CEILING, 7], SodiumLamp),
        ([28, LOW_CEILING, 7], SodiumLamp),
        ([48, LOW_CEILING, 7], GreenLamp),
        ([68, LOW_CEILING, 7], SodiumLamp),
        ([86, LOW_CEILING, 7], SodiumLamp),
        ([106, LOW_CEILING, 7], GreenLamp),
        ([10, LOW_CEILING, 80], GreenLamp),
        ([30, LOW_CEILING, 80], SodiumLamp),
        ([50, LOW_CEILING, 80], SodiumLamp),
        ([66, LOW_CEILING, 80], GreenLamp),
        ([86, LOW_CEILING, 80], SodiumLamp),
        ([106, LOW_CEILING, 80], SodiumLamp),
        ([8, LOW_CEILING, 18], SodiumLamp),
        ([8, LOW_CEILING, 27], SodiumLamp),
        ([8, LOW_CEILING, 63], GreenLamp),
        ([8, LOW_CEILING, 73], GreenLamp),
        ([106, LOW_CEILING, 21], GreenLamp),
        ([106, LOW_CEILING, 32], GreenLamp),
        ([102, LOW_CEILING, 65], SodiumLamp),
        ([110, LOW_CEILING, 74], SodiumLamp),
        ([104, UPPER + 7, 50], SodiumLamp),
        ([104, UPPER + 7, 30], GreenLamp),
        // Under the landing of the stairwell, for the foot of its stairs.
        ([106, UPPER - 1, 43], SodiumLamp),
    ];
    for (at, lamp) in lamps {
        let lamp = state(lamp, rng);
        long(level, at, lamp);
    }
}

/// The same lamp, or what has become of it.
fn state(lamp: Block, rng: &mut Rng) -> Block {
    match rng.below(100) {
        n if n < DEAD => Block::DeadLamp,
        n if n < DEAD + DYING => Block::DyingLamp,
        _ => lamp,
    }
}

/// A tube of 1 m.
fn long(level: &mut Level, [x, y, z]: Cell, lamp: Block) {
    level.fill([x, y, z], [x + 2, y + 1, z + 1], lamp);
}

fn hang(level: &mut Level, x: i32, z: i32, lamp: Block) {
    level.fill([x, HANG + 1, z], [x + 1, HIGH_CEILING, z + 1], Block::Pipe);
    level.fill([x - 1, HANG, z - 1], [x + 2, HANG + 1, z + 1], lamp);
}
