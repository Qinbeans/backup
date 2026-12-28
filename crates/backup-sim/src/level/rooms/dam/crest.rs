//! The dam itself, the road on it, and what stands beside that: the two towers over the cliff, the
//! one in the lake, and the hatches in the walks. All of them have stairs down.

use super::{
    CREST, DAM, Flight, GALLERY, HIGH, LANES, OVER_STEPS, RIVER, ROAD, SIZE, flip, hollow, turned,
};
use crate::level::{Block, Cell, Level};

/// How high the parapets are. Whatever one climbs onto, nobody gets over them.
const PARAPET: i32 = 2;
/// From the road down to the upper galleries.
const DOWN: i32 = ROAD - GALLERY;
/// How many steps of a flight are open to the floor above it.
pub const OPEN: i32 = OVER_STEPS;

pub fn build(level: &mut Level) {
    let ((x, to_x), (z, to_z)) = (DAM, CREST);
    level.fill([x, 0, z], [to_x, ROAD - 1, to_z], Block::Concrete);
    level.fill([x, ROAD - 1, z], [to_x, ROAD, to_z], Block::Floor);
    let lanes = [to_x, ROAD, LANES.1];
    level.fill([x, ROAD - 1, LANES.0], lanes, Block::Asphalt);
    let middle = (LANES.0 + LANES.1) / 2;
    let line = [to_x, ROAD, middle + 1];
    level.fill([x, ROAD - 1, middle], line, Block::RoadLine);
    for z in [z, to_z - 1] {
        let up = ROAD + PARAPET;
        level.fill([x, ROAD, z], [to_x, up, z + 1], Block::Concrete);
        level.fill([x, up, z], [to_x, SIZE[1], z + 1], Block::Brink);
    }
    face(level);
    for is_east in [false, true] {
        tower(level, is_east);
    }
    intake(level);
    hatches(level);
}

/// Ribs down the cliff side, with a ledge below the road.
fn face(level: &mut Level) {
    let ((x, to_x), (_, z)) = (DAM, CREST);
    let ledge = [to_x, ROAD - 1, z + 1];
    level.fill([x, ROAD - 3, z], ledge, Block::Concrete);
    for x in (x + 4..to_x - 4).step_by(12) {
        level.fill([x, RIVER, z], [x + 2, ROAD - 3, z + 1], Block::Concrete);
        // Water has run out of the wall there for years.
        let drain = [x + 7, GALLERY - 1, z + 1];
        level.fill([x + 6, GALLERY - 2, z - 1], drain, Block::Pipe);
        level.fill([x + 6, 26, z - 1], [x + 7, GALLERY - 2, z], Block::Rust);
    }
}

fn rail(level: &mut Level, [x, y, z]: Cell, [to_x, to_z]: [i32; 2]) {
    level.fill([x, y, z], [to_x, y + 2, to_z], Block::Rail);
}

/// A hut on a pillar over the cliff. Its stairs end at the southern gallery.
fn tower(level: &mut Level, is_east: bool) {
    let mut fill = |low, high, block| {
        let [low, high] = turned([low, high], is_east);
        level.fill(low, high, block);
    };
    fill([64, RIVER, 60], [80, ROAD + 7, 70], Block::Concrete);
    fill([63, ROAD + 7, 60], [81, ROAD + 8, 71], Block::Rust);
    fill([65, ROAD - 1, 61], [79, ROAD, 69], Block::Floor);
    fill([65, ROAD, 61], [79, ROAD + 6, 69], Block::Air);
    // The door from the road, and the windows over the valley.
    fill([73, ROAD, 59], [77, ROAD + HIGH, 61], Block::Air);
    for x in [67, 73] {
        fill([x, ROAD + 2, 69], [x + 4, ROAD + 4, 70], Block::Rail);
    }
    fill([65, ROAD, 61], [68, ROAD + 4, 62], Block::Machine);
    // At the bottom around to the gallery.
    fill([65, GALLERY - 1, 56], [68, GALLERY, 69], Block::Floor);
    fill([65, GALLERY, 56], [68, GALLERY + HIGH, 69], Block::Air);
    let stairs = Flight {
        from: if is_east { flip(77) } else { 76 },
        top: ROAD,
        along_x: true,
        ahead: if is_east { 1 } else { -1 },
        steps: DOWN,
        wide: (65, 69),
    };
    stairs.build(level, GALLERY - 1, Block::Concrete);
    for (x, z, to_x, to_z) in [(70, 64, 77, 65), (70, 65, 71, 69)] {
        let [low, high] = turned([[x, ROAD, z], [to_x, ROAD, to_z]], is_east);
        rail(level, low, [high[0], high[2]]);
    }
}

/// The tower in the lake, from where the gates were moved. Below its floor is a room with
/// the valves.
fn intake(level: &mut Level) {
    level.fill([118, 0, 19], [139, ROAD + 8, 36], Block::Concrete);
    level.fill([117, ROAD + 8, 18], [140, ROAD + 9, 38], Block::Rust);
    hollow(level, [120, ROAD, 21], [137, ROAD + 7, 35], Block::Floor);
    level.fill([126, ROAD, 35], [131, ROAD + HIGH, 37], Block::Air);
    for x in [122, 131] {
        level.fill([x, ROAD + 2, 19], [x + 4, ROAD + 4, 21], Block::Air);
        level.fill([x, ROAD + 2, 20], [x + 4, ROAD + 4, 21], Block::Rail);
    }
    // The winch, and what hung from it.
    level.fill([128, ROAD, 25], [134, ROAD + 1, 30], Block::Concrete);
    level.fill([129, ROAD + 1, 26], [133, ROAD + 4, 29], Block::Machine);
    level.fill([130, ROAD + 4, 27], [132, ROAD + 7, 28], Block::Pipe);
    level.fill([133, ROAD + 1, 26], [134, ROAD + 3, 29], Block::Hazard);
    let up = GALLERY + HIGH;
    hollow(level, [124, GALLERY, 21], [137, up, 34], Block::WetFloor);
    hollow(level, [120, GALLERY, 21], [124, up, 24], Block::Floor);
    level.fill([128, GALLERY, 26], [131, up, 29], Block::Pipe);
    level.fill(
        [128, GALLERY + 2, 26],
        [131, GALLERY + 3, 29],
        Block::Hazard,
    );
    level.fill([134, GALLERY, 23], [137, GALLERY + 3, 26], Block::Machine);
    let stairs = Flight {
        from: 33,
        top: ROAD,
        along_x: false,
        ahead: -1,
        steps: DOWN,
        wide: (120, 123),
    };
    stairs.build(level, GALLERY - 1, Block::Concrete);
    let end = 33 - OPEN;
    rail(level, [123, ROAD, end], [124, 34]);
    rail(level, [120, ROAD, end], [123, end + 1]);
    // To the long gallery.
    hollow(level, [130, GALLERY, 34], [134, up, 42], Block::Floor);
}

/// Stairs under a hole in the walk: in the west on the side of the lake, in the east on the other.
fn hatches(level: &mut Level) {
    let west = Flight {
        from: 98,
        top: ROAD,
        along_x: true,
        ahead: 1,
        steps: DOWN,
        wide: (CREST.0 + 1, LANES.0),
    };
    let (z, to_z) = west.wide;
    let up = GALLERY + HIGH;
    hollow(level, [108, GALLERY, z], [112, up, 42], Block::Floor);
    west.build(level, GALLERY - 1, Block::Concrete);
    let end = 98 + OPEN;
    rail(level, [98, ROAD, to_z], [end + 1, to_z + 1]);
    rail(level, [end, ROAD, z], [end + 1, to_z]);
    let east = Flight {
        from: flip(99),
        ahead: -1,
        wide: (LANES.1, CREST.1 - 1),
        ..west
    };
    let (z, to_z) = east.wide;
    hollow(
        level,
        [flip(112), GALLERY, z],
        [flip(108), up, to_z],
        Block::Floor,
    );
    east.build(level, GALLERY - 1, Block::Concrete);
    rail(level, [flip(end + 1), ROAD, z - 1], [flip(98), z]);
    rail(level, [flip(end + 1), ROAD, z], [flip(end), to_z]);
}
