//! The galleries inside the dam: two beside each other below the road, and one further down.

use super::{DECK, Flight, GALLERY, HIGH, SIZE, Span, TUNNEL, hollow, turned};
use crate::level::{Block, Level};

/// Along z and x: the wide one, and the narrow one beside it.
const NORTH: (Span, Span) = ((42, 48), (60, 196));
const SOUTH: (Span, Span) = ((52, 56), (65, 191));
/// The lower one.
const LOWER: (Span, Span) = ((50, 54), (102, 154));
/// The stairs further down are between the galleries and the cliff.
const STAIRS: Span = (56, 59);

pub fn build(level: &mut Level) {
    let up = GALLERY + HIGH;
    let ((north, to_north), (x, to_x)) = NORTH;
    hollow(
        level,
        [x, GALLERY, north],
        [to_x, up, to_north],
        Block::Floor,
    );
    // Pipes above the heads.
    level.fill([x, up - 1, north], [to_x, up, north + 1], Block::Pipe);
    // Bars at the ends, and it is dark behind them.
    for (bars, dark) in [(x - 1, x - 2), (to_x, to_x + 1)] {
        for (x, block) in [(bars, Block::Rail), (dark, Block::Air)] {
            level.fill([x, GALLERY, 43], [x + 1, GALLERY + 4, 47], block);
        }
    }
    let ((south, to_south), (x, to_x)) = SOUTH;
    hollow(
        level,
        [x, GALLERY, south],
        [to_x, up, to_south],
        Block::Concrete,
    );
    for x in [84, 112, 142, 168] {
        hollow(
            level,
            [x, GALLERY, to_north],
            [x + 4, up, south],
            Block::Concrete,
        );
    }
    // Walls stand out into them by turns, so that nobody sees from one end to the other.
    for (x, is_north) in [
        (76, true),
        (98, false),
        (120, true),
        (138, false),
        (156, true),
        (180, false),
    ] {
        let z = if is_north { north } else { to_north - 3 };
        level.fill([x, GALLERY, z], [x + 2, up, z + 3], Block::Concrete);
    }
    for (x, is_north) in [
        (80, false),
        (104, true),
        (126, false),
        (160, true),
        (178, false),
    ] {
        let z = if is_north { south } else { to_south - 2 };
        level.fill([x, GALLERY, z], [x + 2, up, z + 2], Block::Rust);
    }
    for (x, z, long) in [
        (66, 43, 8),
        (89, 44, 7),
        (122, 43, 9),
        (150, 42, 6),
        (174, 44, 8),
    ] {
        level.fill(
            [x, GALLERY - 1, z],
            [x + long, GALLERY, z + 3],
            Block::WetFloor,
        );
    }
    for (x, z, long, deep) in [
        (70, 45, 2, 3),
        (104, 42, 2, 2),
        (148, 46, 3, 2),
        (186, 42, 2, 3),
    ] {
        level.fill(
            [x, GALLERY, z],
            [x + long, GALLERY + 3, z + deep],
            Block::Machine,
        );
    }
    lower(level);
}

fn lower(level: &mut Level) {
    let up = TUNNEL + HIGH;
    let ((z, to_z), (x, to_x)) = LOWER;
    hollow(level, [x, TUNNEL, z], [to_x, up, to_z], Block::WetFloor);
    for (x, is_north) in [(114, true), (128, false), (141, true)] {
        let z = if is_north { z } else { to_z - 2 };
        level.fill([x, TUNNEL, z], [x + 1, up, z + 2], Block::Pipe);
    }
    for is_east in [false, true] {
        let mut room = |(x, to_x): Span, y: i32, (z, to_z): Span| {
            let [low, high] = turned([[x, y, z], [to_x, y + HIGH, to_z]], is_east);
            hollow(level, low, high, Block::Floor);
        };
        // From the southern gallery down to the lower one.
        room((88, 92), GALLERY, STAIRS);
        room((102, 106), TUNNEL, (to_z, STAIRS.1));
        // And from there to the catwalks of the hall.
        room((120, 124), TUNNEL, (to_z, STAIRS.1));
        room((105, 109), DECK, (55, 62));
        let ahead = if is_east { -1 } else { 1 };
        let at = |x: i32| if is_east { SIZE[0] - 1 - x } else { x };
        let first = Flight {
            from: at(92),
            top: GALLERY,
            along_x: true,
            ahead,
            steps: GALLERY - TUNNEL,
            wide: STAIRS,
        };
        first.build(level, TUNNEL - 1, Block::Concrete);
        let second = Flight {
            from: at(119),
            top: TUNNEL,
            ahead: -ahead,
            steps: TUNNEL - DECK,
            ..first
        };
        second.build(level, DECK - 1, Block::Concrete);
    }
}
