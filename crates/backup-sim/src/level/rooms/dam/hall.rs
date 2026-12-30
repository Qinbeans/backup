//! The turbine hall at the foot of the dam, the rooms at its two ends, and the terrace over the
//! river.

use super::crest::OPEN;
use super::{DECK, Flight, HALL, HIGH, SIZE, Span, hollow};
use crate::level::{Block, Cell, Level};

/// The hall along x and z, and its ceiling.
const X: Span = (104, 150);
const Z: Span = (62, 82);
const CEILING: i32 = 22;
/// The rooms beside it, which have two floors, and the ceiling of the lower ones.
const WEST: Span = (92, 102);
const EAST: Span = (152, 168);
const LOW_CEILING: i32 = 13;
/// How wide its catwalks are, with their rail.
const WIDE: i32 = 5;
const BRIDGE: Span = (124, 130);
const TERRACE: Span = (84, 90);
/// Where water stands on its floor: the middle of each, and how far it gets along x and z.
const PUDDLES: [[i32; 4]; 4] = [
    [119, 71, 5, 3],
    [108, 68, 3, 2],
    [135, 76, 6, 3],
    [146, 77, 2, 3],
];

pub fn build(level: &mut Level) {
    level.fill([90, 0, 60], [170, 24, 84], Block::Concrete);
    hollow(level, [X.0, HALL, Z.0], [X.1, CEILING, Z.1], Block::Tile);
    for (x, z) in [(112, 76), (128, 70), (143, 70)] {
        turbine(level, x, z);
    }
    for puddle in PUDDLES {
        wet(level, puddle);
    }
    catwalks(level);
    // The crane stopped here.
    level.fill([134, 20, Z.0], [137, CEILING, Z.1], Block::Hazard);
    level.fill([134, 18, 68], [137, 20, 71], Block::Machine);
    west(level);
    east(level);
    terrace(level);
}

/// Round, 4 m across, with its shaft.
fn turbine(level: &mut Level, x: i32, z: i32) {
    for (dx, dz) in (-4..4).flat_map(|x| (-4..4).map(move |z| (x, z))) {
        let (from_x, from_z) = (dx * 2 + 1, dz * 2 + 1);
        let out = from_x * from_x + from_z * from_z;
        for (most, from, to, block) in [
            (66, 0, 1, Block::Hazard),
            (66, 1, 4, Block::Machine),
            (20, 4, 5, Block::Rust),
            (2, 5, 6, Block::Pipe),
        ] {
            if out <= most {
                let (x, z) = (x + dx, z + dz);
                level.fill([x, HALL + from, z], [x + 1, HALL + to, z + 1], block);
            }
        }
    }
}

/// Water that has run out of a turbine.
fn wet(level: &mut Level, [x, z, long, wide]: [i32; 4]) {
    for (dx, dz) in (-long..=long).flat_map(|dx| (-wide..=wide).map(move |dz| (dx, dz))) {
        let is_in = dx * dx * wide * wide + dz * dz * long * long <= long * long * wide * wide;
        let floor = [x + dx, HALL - 1, z + dz];
        if is_in && level.block(floor) == Block::Tile {
            level.fill(floor, floor.map(|n| n + 1), Block::WetFloor);
        }
    }
}

fn walk(level: &mut Level, x: Span, z: Span) {
    level.fill([x.0, DECK - 1, z.0], [x.1, DECK, z.1], Block::Grating);
}

fn rail(level: &mut Level, x: Span, z: Span) {
    level.fill([x.0, DECK, z.0], [x.1, DECK + 2, z.1], Block::Rail);
}

/// All around the hall and once across it, with stairs down on both sides.
fn catwalks(level: &mut Level) {
    let (north, south) = (Z.0 + WIDE - 1, Z.1 - WIDE);
    let (west, east) = (X.0 + WIDE - 1, X.1 - WIDE);
    walk(level, X, (Z.0, Z.0 + WIDE));
    walk(level, X, (Z.1 - WIDE, Z.1));
    walk(level, (X.0, X.0 + WIDE), Z);
    walk(level, (X.1 - WIDE, X.1), Z);
    walk(level, BRIDGE, Z);
    for z in [north, south] {
        rail(level, (west, BRIDGE.0 + 1), (z, z + 1));
        rail(level, (BRIDGE.1 - 1, east + 1), (z, z + 1));
    }
    for x in [west, BRIDGE.0, BRIDGE.1 - 1, east] {
        rail(level, (x, x + 1), (north, south + 1));
        for z in [north, south] {
            level.fill([x, HALL, z], [x + 1, DECK - 1, z + 1], Block::Rust);
        }
    }
    // Each from a landing beside the catwalk, whose rail is open there.
    let down = Flight {
        from: 113,
        top: DECK,
        along_x: true,
        ahead: 1,
        steps: DECK - HALL,
        wide: (north + 1, north + 4),
    };
    walk(level, (109, 113), down.wide);
    level.fill([110, DECK, north], [113, DECK + 2, north + 1], Block::Air);
    rail(level, (109, 113), (north + 4, north + 5));
    down.build(level, HALL, Block::Rust);
    let other = Flight {
        from: 140,
        ahead: -1,
        wide: (south - 3, south),
        ..down
    };
    walk(level, (141, 145), other.wide);
    level.fill([141, DECK, south], [144, DECK + 2, south + 1], Block::Air);
    rail(level, (141, 145), (south - 4, south - 3));
    other.build(level, HALL, Block::Rust);
}

fn open(level: &mut Level, low: Cell, high: Cell) {
    level.fill(low, high, Block::Air);
}

/// A store, and above it the room with the switches.
fn west(level: &mut Level) {
    let ((x, to_x), (z, to_z)) = (WEST, Z);
    hollow(level, [x, HALL, z], [to_x, LOW_CEILING, to_z], Block::Floor);
    hollow(level, [x, DECK, z], [to_x, CEILING, to_z], Block::Tile);
    open(level, [to_x, HALL, 71], [X.0, HALL + HIGH, 75]);
    open(level, [to_x, DECK, 62], [X.0, DECK + HIGH, 66]);
    open(level, [to_x, DECK, 77], [X.0, DECK + HIGH, 81]);
    let down = Flight {
        from: 66,
        top: DECK,
        along_x: false,
        ahead: 1,
        steps: DECK - HALL,
        wide: (x, x + 3),
    };
    down.build(level, HALL, Block::Concrete);
    rail(level, (x + 3, x + 4), (66, 66 + OPEN + 1));
    rail(level, (x, x + 3), (66 + OPEN, 66 + OPEN + 1));
    level.fill([98, DECK, 68], [100, DECK + 4, 76], Block::Machine);
    level.fill([98, DECK + 2, 70], [99, DECK + 3, 72], Block::GreenLamp);
    // Shelves.
    level.fill([98, HALL, 63], [100, HALL + 4, 70], Block::Rust);
    level.fill([98, HALL + 1, 64], [100, HALL + 2, 69], Block::Crate);
    level.fill([92, HALL, 80], [97, HALL + 2, 82], Block::Crate);
}

/// The pumps, and the control room above them, which has a window over the hall.
fn east(level: &mut Level) {
    let ((x, to_x), (z, to_z)) = (EAST, Z);
    hollow(
        level,
        [x, HALL, z],
        [to_x, LOW_CEILING, to_z],
        Block::WetFloor,
    );
    hollow(level, [x, DECK, z], [to_x, CEILING, to_z], Block::Tile);
    open(level, [X.1, HALL, 77], [x, HALL + HIGH, 81]);
    open(level, [X.1, HALL, 62], [x, HALL + HIGH, 66]);
    open(level, [X.1, DECK, 62], [x, DECK + HIGH, 66]);
    open(level, [X.1, DECK, 78], [x, DECK + HIGH, 82]);
    open(level, [X.1, DECK + 2, 68], [x, DECK + 4, 77]);
    let down = Flight {
        from: 77,
        top: DECK,
        along_x: false,
        ahead: -1,
        steps: DECK - HALL,
        wide: (to_x - 3, to_x),
    };
    down.build(level, HALL, Block::Concrete);
    let end = 77 - OPEN;
    rail(level, (to_x - 4, to_x - 3), (end, 78));
    rail(level, (to_x - 3, to_x), (end, end + 1));
    // The desk below the window, and cupboards.
    level.fill([153, DECK, 69], [155, DECK + 2, 76], Block::Machine);
    level.fill([158, DECK, 70], [160, DECK + 4, 74], Block::Machine);
    level.fill([158, DECK + 2, 71], [159, DECK + 3, 73], Block::GreenLamp);
    for (x, z) in [(154, 68), (154, 73), (159, 70)] {
        level.fill([x, HALL, z], [x + 3, HALL + 3, z + 2], Block::Machine);
        level.fill(
            [x + 1, HALL + 3, z],
            [x + 2, LOW_CEILING, z + 1],
            Block::Pipe,
        );
        level.fill([x, HALL, z], [x + 1, HALL + 2, z + 2], Block::Hazard);
    }
    level.fill(
        [x, LOW_CEILING - 1, 66],
        [to_x, LOW_CEILING, 68],
        Block::Pipe,
    );
}

/// Outside, between the hall and the river. One sees the whole cliff from there.
fn terrace(level: &mut Level) {
    let ((x, to_x), (z, to_z)) = (X, TERRACE);
    level.fill([x, 0, z], [to_x, HALL + 2, to_z], Block::Concrete);
    level.fill([x, HALL + 2, z], [to_x, SIZE[1], to_z], Block::Brink);
    open(level, [x + 1, HALL, z], [to_x - 1, SIZE[1], to_z - 1]);
    for x in [118, 141] {
        open(level, [x, HALL, Z.1], [x + 4, HALL + HIGH, z]);
    }
    // Windows, whose bars are still there.
    let (low, high) = (HALL + 4, DECK + 1);
    for (x, y) in [
        (107, high),
        (118, high),
        (132, high),
        (142, high),
        (106, low),
        (127, low),
        (133, low),
    ] {
        open(level, [x, y, Z.1], [x + 5, y + 3, z]);
        level.fill([x, y, Z.1], [x + 5, y + 3, Z.1 + 1], Block::Rail);
    }
}
