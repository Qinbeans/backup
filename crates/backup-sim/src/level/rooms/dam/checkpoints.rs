//! Where everybody had to stop: a roof over the road at both ends of the dam, with a booth
//! below it. Nobody is there any more.

use super::{LANES, ROAD, turned};
use crate::level::{Block, Cell, Level};

/// The underside of the roof.
pub const ROOF: i32 = ROAD + 8;

pub fn build(level: &mut Level) {
    for is_east in [false, true] {
        let mut fill = |low: Cell, high: Cell, block| {
            let [low, high] = turned([low, high], is_east);
            level.fill(low, high, block);
        };
        roof(&mut fill);
        booth(&mut fill);
        barriers(&mut fill);
    }
}

type Fill<'a> = dyn FnMut(Cell, Cell, Block) + 'a;

fn roof(fill: &mut Fill) {
    fill([42, ROOF, 38], [54, ROOF + 1, 58], Block::Concrete);
    for x in [42, 53] {
        fill([x, ROOF, 38], [x + 1, ROOF + 1, 58], Block::Hazard);
    }
    for (x, z) in [(43, 39), (43, 56), (52, 39), (52, 56)] {
        fill([x, ROAD, z], [x + 1, ROOF, z + 1], Block::Concrete);
        fill([x, ROAD, z], [x + 1, ROAD + 2, z + 1], Block::Hazard);
    }
}

/// Between the lanes. One looks out of it to all sides.
fn booth(fill: &mut Fill) {
    let (x, z) = (45, 46);
    fill([x, ROAD, z], [x + 6, ROAD + 5, z + 5], Block::Rust);
    fill([x + 1, ROAD, z + 1], [x + 5, ROAD + 5, z + 4], Block::Air);
    fill([x + 1, ROAD + 2, z], [x + 5, ROAD + 4, z + 5], Block::Air);
    fill([x, ROAD + 2, z + 1], [x + 6, ROAD + 4, z + 4], Block::Air);
    // The door.
    fill([x + 3, ROAD, z + 4], [x + 5, ROAD + 4, z + 5], Block::Air);
    fill([x, ROAD + 5, z], [x + 6, ROAD + 6, z + 5], Block::Rust);
    fill(
        [x + 1, ROAD, z + 1],
        [x + 2, ROAD + 1, z + 4],
        Block::Machine,
    );
}

/// The northern lane is shut. In the other the bar is up.
fn barriers(fill: &mut Fill) {
    let (z, to_z) = LANES;
    let x = 48;
    fill([x, ROAD, 45], [x + 1, ROAD + 3, 46], Block::Machine);
    fill([x, ROAD + 2, z + 1], [x + 1, ROAD + 3, 45], Block::Hazard);
    fill([x, ROAD, to_z], [x + 1, ROAD + 2, to_z + 1], Block::Machine);
    fill(
        [x, ROAD + 2, to_z],
        [x + 1, ROAD + 7, to_z + 1],
        Block::Hazard,
    );
    // One drives around these, slowly.
    for (x, z) in [(35, 41), (30, 50), (58, 41), (62, 52)] {
        fill([x, ROAD, z], [x + 1, ROAD + 2, z + 4], Block::Concrete);
        fill([x, ROAD, z + 3], [x + 1, ROAD + 2, z + 4], Block::Hazard);
    }
}
