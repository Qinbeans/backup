//! Where enemies come from: vents and drains, on both floors.

use super::{CHANNEL, GROUND, UPPER, place};
use crate::level::{Arrivals, Block, Cell, Level};

/// Enemies come from no nearer than this to the player, and by ways no longer than this, in
/// metres.
const NEAR: f32 = 13.0;
const FAR: f32 = 48.0;

/// Bars in a wall, and where one stands who has come out of there.
struct Vent {
    low: Cell,
    high: Cell,
    /// Which way it is dark behind the bars.
    behind: Cell,
    at: Cell,
}

const WEST: Cell = [-1, 0, 0];
const EAST: Cell = [1, 0, 0];
const NORTH: Cell = [0, 0, -1];
const SOUTH: Cell = [0, 0, 1];

/// So many blocks wide and high, with its lowest corner at `low`.
const fn vent(low: Cell, [wide, high]: [i32; 2], behind: Cell, at: Cell) -> Vent {
    let [x, y, z] = low;
    let high = match behind {
        [0, ..] => [x + wide, y + high, z + 1],
        _ => [x + 1, y + high, z + wide],
    };
    Vent {
        low,
        high,
        behind,
        at,
    }
}

const VENTS: [Vent; 16] = [
    // The ends of the corridors, and halfway down them.
    vent([1, GROUND, 5], [4, 4], WEST, [4, GROUND, 7]),
    vent([114, GROUND, 5], [4, 4], EAST, [112, GROUND, 7]),
    vent([1, GROUND, 79], [4, 4], WEST, [4, GROUND, 81]),
    vent([114, GROUND, 79], [4, 4], EAST, [112, GROUND, 81]),
    vent([66, GROUND, 2], [4, 3], NORTH, [68, GROUND, 5]),
    vent([44, GROUND, 85], [4, 3], SOUTH, [46, GROUND, 83]),
    // The rooms.
    vent([1, GROUND, 13], [3, 3], WEST, [4, GROUND, 14]),
    vent([1, GROUND, 72], [3, 3], WEST, [4, GROUND, 74]),
    vent([114, GROUND, 26], [4, 3], EAST, [112, GROUND, 28]),
    vent([114, GROUND, 72], [3, 3], EAST, [112, GROUND, 74]),
    vent([114, GROUND, 57], [3, 3], EAST, [112, GROUND, 58]),
    vent([114, UPPER, 13], [3, 3], EAST, [112, UPPER, 14]),
    // The drains at the ends of the channel.
    vent([23, CHANNEL, 44], [2, 1], WEST, [28, CHANNEL, 45]),
    vent([92, CHANNEL, 44], [2, 1], EAST, [88, CHANNEL, 45]),
    // The catwalks.
    vent([19, UPPER, 76], [3, 3], SOUTH, [20, UPPER, 74]),
    vent([94, UPPER, 76], [3, 3], SOUTH, [96, UPPER, 74]),
];

pub fn build(level: &mut Level) {
    for Vent {
        low, high, behind, ..
    } in VENTS
    {
        level.fill(low, high, Block::Rail);
        let back = |cell: Cell| std::array::from_fn(|i| cell[i] + behind[i]);
        level.fill(back(low), back(high), Block::Air);
    }
    level.arrivals = Arrivals {
        places: VENTS.map(|vent| place(vent.at)).to_vec(),
        near: NEAR,
        far: FAR,
        around: None,
    };
}
