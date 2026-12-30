//! Stone that was cut and never sold, in rows on the land around the pit. One sees over none of them.

use super::ground::is_within;
use super::pit::Part;
use super::{Land, Spot, cell};
use crate::level::Block;
use crate::utils::rng::Rng;

/// Where the rows begin, and how many stacks there are along x and z.
const ROWS: [(Spot, [i32; 2]); 13] = [
    ([72.0, 30.0], [2, 3]),
    ([162.0, 20.0], [4, 2]),
    ([222.0, 20.0], [4, 3]),
    ([262.0, 58.0], [4, 4]),
    ([252.0, 118.0], [2, 4]),
    ([272.0, 158.0], [5, 5]),
    ([106.0, 262.0], [5, 2]),
    ([176.0, 280.0], [3, 3]),
    ([70.0, 262.0], [2, 5]),
    ([14.0, 128.0], [5, 3]),
    ([14.0, 190.0], [3, 2]),
    ([20.0, 90.0], [3, 2]),
    ([252.0, 280.0], [5, 3]),
];
/// From one to the next, in blocks, and how large each is.
const APART: [i32; 2] = [13, 11];
const SIZE: [i32; 2] = [7, 4];

pub fn build(land: &mut Land, rng: &mut Rng) {
    for (spot, [wide, deep]) in ROWS {
        let [x, z] = cell(spot);
        for (i, k) in (0..deep).flat_map(|k| (0..wide).map(move |i| (i, k))) {
            let off = [0, 1].map(|_| rng.below(4) as i32);
            let at = [x + i * APART[0] + off[0], z + k * APART[1] + off[1]];
            let (high, is_sold) = (4 + rng.below(3) as i32, rng.below(6) == 0);
            if !is_sold {
                stack(land, at, high);
            }
        }
    }
}

fn stack(land: &mut Land, at: [i32; 2], high: i32) {
    let [wide, deep] = SIZE;
    let columns = (at[1]..at[1] + deep).flat_map(|z| (at[0]..at[0] + wide).map(move |x| [x, z]));
    let is_around = |at| is_within(at) && land.ground.part(at) == Part::Around;
    if !columns.clone().all(is_around) || !land.is_free(at, SIZE, 1) {
        return;
    }
    let highs = columns.map(|at| land.ground.high(at));
    let (low, y) = highs.fold((i32::MAX, 0), |(low, most), y| (low.min(y), most.max(y)));
    if y - low > 4 {
        return;
    }
    // Two layers, with laths between them, and the upper one a little off.
    let [x, z] = at;
    let to = [x + wide, y + 2, z + deep];
    land.level.fill([x, low, z], to, Block::Plaster);
    let from = [x + 1, y + 2, z];
    land.level
        .fill(from, [x + wide, y + high, z + deep], Block::Plaster);
    land.take(at, SIZE);
}
