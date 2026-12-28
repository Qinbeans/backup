//! The rooms at the two ends of the hall, and what stands in them.

use super::catwalk::step_block;
use super::{GROUND, LOW_CEILING, Span, UPPER, hollow};
use crate::level::{Block, Level};

const WEST: Span = (2, 16);
const EAST: Span = (100, 114);
/// The ceiling of the control room, and of the stairs up to it.
const TOP: i32 = UPPER + 7;

pub fn build(level: &mut Level) {
    use Block::{Concrete, Floor, Machine, Rust, Tile, WetFloor};
    let mut room = |x: Span, z: Span, y: Span, floor, walls| {
        hollow(level, [x.0, y.0, z.0], [x.1, y.1, z.1], floor, walls);
    };
    let low = (GROUND, LOW_CEILING);
    room(WEST, (12, 32), low, Floor, Concrete);
    room(WEST, (34, 54), low, Floor, Rust);
    room(WEST, (56, 76), low, Tile, Tile);
    room(EAST, (12, 38), low, WetFloor, Tile);
    room(EAST, (40, 60), (GROUND, TOP), Floor, Rust);
    room(EAST, (62, 76), low, Floor, Rust);
    room(EAST, (12, 38), (UPPER, TOP), Tile, Machine);
    lift(level);
    store(level);
    lockers(level);
    valves(level);
    stairwell(level);
    generator(level);
    control(level);
}

/// The cage one comes down in.
fn lift(level: &mut Level) {
    for z in [39, 48] {
        level.fill([2, GROUND, z], [8, LOW_CEILING, z + 1], Block::Hazard);
        level.fill([3, GROUND + 1, z], [7, LOW_CEILING - 1, z + 1], Block::Rail);
    }
    level.fill([2, GROUND - 1, 40], [8, GROUND, 48], Block::Grating);
    level.fill([2, GROUND - 2, 40], [8, GROUND - 1, 48], Block::Rust);
    level.fill([1, GROUND, 40], [2, LOW_CEILING, 48], Block::Rust);
}

/// Shelves to go around, higher than one can see over.
fn store(level: &mut Level) {
    for (x, z, to_z) in [(5, 16, 24), (10, 20, 29)] {
        level.fill([x, GROUND, z], [x + 2, GROUND + 5, to_z], Block::Rust);
        for y in [1, 3] {
            let high = [x + 2, GROUND + y + 1, to_z - 1];
            level.fill([x, GROUND + y, z + 1], high, Block::Crate);
        }
    }
}

/// Two rows of lockers, and the bench between them.
fn lockers(level: &mut Level) {
    level.fill([6, GROUND, 60], [12, GROUND + 4, 62], Block::Machine);
    level.fill([6, GROUND, 69], [12, GROUND + 4, 71], Block::Machine);
    level.fill([7, GROUND, 65], [11, GROUND + 1, 66], Block::Crate);
}

/// Pipes from floor to ceiling, and a low one between them.
fn valves(level: &mut Level) {
    for (x, z) in [(104, 17), (109, 22), (104, 27), (109, 32)] {
        level.fill([x, GROUND, z], [x + 2, LOW_CEILING, z + 2], Block::Pipe);
        level.fill(
            [x, GROUND + 2, z],
            [x + 2, GROUND + 3, z + 2],
            Block::Hazard,
        );
    }
    level.fill([106, GROUND, 17], [110, GROUND + 2, 19], Block::Pipe);
    level.fill([100, GROUND + 4, 27], [104, GROUND + 6, 29], Block::Pipe);
}

/// Up to the control room along the east wall, and a landing to the catwalk.
fn stairwell(level: &mut Level) {
    let steps = UPPER - GROUND;
    for step in 0..steps {
        let z = 54 - step * 2;
        let high = [114, GROUND + step + 1, z + 2];
        level.fill(
            [109, GROUND, z],
            high,
            step_block(step, steps, Block::Concrete),
        );
    }
    level.fill([100, UPPER - 1, 40], [109, UPPER, 45], Block::Grating);
    level.fill([100, UPPER, 44], [109, UPPER + 2, 45], Block::Rail);
    level.fill([102, GROUND, 52], [105, GROUND + 4, 55], Block::Machine);
}

fn generator(level: &mut Level) {
    level.fill([104, GROUND, 66], [110, GROUND + 1, 72], Block::Concrete);
    level.fill([105, GROUND + 1, 67], [109, GROUND + 4, 71], Block::Machine);
    level.fill([109, GROUND + 1, 68], [110, GROUND + 3, 70], Block::Hazard);
    level.fill([106, GROUND + 4, 68], [108, LOW_CEILING, 70], Block::Pipe);
}

/// Desks along the window over the hall, which has no glass left.
fn control(level: &mut Level) {
    level.fill([98, UPPER + 2, 22], [100, UPPER + 5, 34], Block::Air);
    level.fill([101, UPPER, 23], [103, UPPER + 2, 33], Block::Machine);
    level.fill([107, UPPER, 20], [109, UPPER + 4, 27], Block::Machine);
    level.fill([107, UPPER + 2, 22], [108, UPPER + 3, 24], Block::GreenLamp);
}
