//! What can be searched beside the cars: green chests under a roof or below a bank, and long cases
//! for guns where one is seen from afar.

use super::{BLOCK_SIZE, Land, Spot, cell};
use crate::level::{Block, Cell, Container};
use crate::utils::angle::Turn;
use crate::utils::rng::Rng;
use crate::utils::vec3::Vec3;

const CHEST: &str = "chest";
const CASE: &str = "gun_case";
/// In how many of the places for them there is one.
const CHESTS: usize = 28;
const CASES: usize = 9;

/// Whether it is long along x, too.
const FOR_CHESTS: [(Spot, bool); 42] = [
    // The shelter, and the butts.
    ([209.8, 133.0], false),
    ([209.8, 142.0], false),
    ([385.0, 134.0], false),
    ([385.0, 148.0], false),
    // The bunkers, and the hut at the mast.
    ([228.3, 58.8], false),
    ([476.3, 60.8], false),
    ([816.3, 58.8], false),
    ([416.3, 247.2], false),
    ([196.3, 262.8], false),
    ([726.3, 254.8], false),
    ([526.3, 467.2], false),
    ([776.3, 475.2], false),
    ([88.3, 481.2], false),
    ([646.8, 53.0], false),
    // The houses of boards.
    ([837.8, 193.5], true),
    ([847.0, 194.0], false),
    ([858.8, 194.0], true),
    ([839.0, 209.5], true),
    ([850.0, 209.0], true),
    ([858.5, 209.6], true),
    // The houses of the town.
    ([533.5, 350.0], false),
    ([529.0, 386.5], true),
    ([507.0, 384.0], true),
    ([513.5, 404.5], false),
    // The folds.
    ([109.0, 202.0], true),
    ([259.0, 430.0], true),
    // In the dug ways.
    ([85.0, 105.0], true),
    ([275.0, 104.0], true),
    ([505.0, 111.0], true),
    ([770.0, 107.0], true),
    ([90.0, 217.0], true),
    ([410.0, 208.0], true),
    ([755.0, 220.0], true),
    ([105.0, 283.0], true),
    ([365.0, 289.0], true),
    ([710.0, 294.0], true),
    ([905.0, 299.0], true),
    ([90.0, 426.0], true),
    ([280.0, 443.0], true),
    ([530.0, 440.0], true),
    ([820.0, 443.0], true),
    ([388.0, 412.0], false),
];
const FOR_CASES: [(Spot, bool); 16] = [
    // The tops, in the wind.
    ([313.5, 49.0], true),
    ([353.5, 471.0], true),
    ([655.0, 54.0], true),
    ([560.0, 175.0], true),
    ([860.0, 395.0], true),
    ([330.0, 400.0], true),
    ([96.0, 362.0], true),
    // In the middle of the lane.
    ([317.5, 142.0], false),
    ([291.5, 138.0], false),
    ([367.5, 139.0], false),
    // On the ridges.
    ([150.0, 40.0], true),
    ([910.0, 44.0], true),
    ([650.0, 250.0], true),
    ([130.0, 252.0], true),
    ([190.0, 466.0], true),
    ([880.0, 466.0], true),
];

pub fn build(land: &mut Land, rng: &mut Rng) {
    for (kind, places, count, long) in [
        (CASE, &FOR_CASES[..], CASES, 3),
        (CHEST, &FOR_CHESTS[..], CHESTS, 2),
    ] {
        let mut places = places.to_vec();
        for i in (1..places.len()).rev() {
            places.swap(i, rng.below(i as u32 + 1) as usize);
        }
        for (spot, along_x) in places.into_iter().take(count) {
            put(land, kind, spot, [long, along_x.into()]);
        }
    }
}

/// On the highest ground below it. It is as large as its blocks.
fn put(land: &mut Land, kind: &'static str, spot: Spot, [long, along_x]: [i32; 2]) {
    let [x, z] = cell(spot);
    let size = if along_x == 1 { [long, 1] } else { [1, long] };
    let columns = (z..z + size[1]).flat_map(|z| (x..x + size[0]).map(move |x| [x, z]));
    let y = columns
        .clone()
        .map(|at| land.ground.high(at))
        .fold(0, i32::max);
    let block = if kind == CASE {
        Block::Rust
    } else {
        Block::Machine
    };
    for [x, z] in columns {
        for y in land.ground.high([x, z])..=y {
            let at: Cell = [x, y, z];
            if land.level.block(at) == Block::Air {
                land.level.set(at, block);
            }
        }
    }
    let middle = [
        x as f32 + size[0] as f32 / 2.0,
        z as f32 + size[1] as f32 / 2.0,
    ];
    let at = Vec3::new(middle[0], y as f32, middle[1]) * BLOCK_SIZE;
    let facing = Turn::from_degrees(if along_x == 1 { 90.0 } else { 0.0 });
    let measures = [BLOCK_SIZE, long as f32 * BLOCK_SIZE];
    let container = Container::new(kind, at, measures, facing);
    land.level.containers.push(container);
    land.take([x, z], size);
    land.keep(spot, 1.6);
}
