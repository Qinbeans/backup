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
const CHESTS: usize = 13;
const CASES: usize = 5;

/// Whether it is long along x, too.
const FOR_CHESTS: [(Spot, bool); 20] = [
    // The shelter, and the butts.
    ([28.8, 71.0], false),
    ([28.8, 80.0], false),
    ([206.0, 72.0], false),
    ([206.0, 86.0], false),
    // The bunkers, and the hut at the mast.
    ([122.3, 36.8], false),
    ([84.3, 111.7], false),
    ([48.3, 169.2], false),
    ([188.8, 38.0], false),
    // The village.
    ([143.8, 120.5], true),
    ([153.0, 121.0], false),
    ([164.8, 121.0], true),
    ([145.0, 136.5], true),
    ([156.0, 136.0], true),
    ([164.5, 136.6], true),
    // The fold, and in the dug ways.
    ([63.0, 152.0], true),
    ([74.0, 95.9], true),
    ([163.0, 94.4], true),
    ([71.0, 62.6], true),
    ([168.0, 60.2], true),
    ([98.0, 128.0], true),
];
const FOR_CASES: [(Spot, bool); 8] = [
    // The tops, in the wind.
    ([67.5, 38.0], true),
    ([197.0, 39.0], true),
    ([184.0, 166.0], true),
    // In the middle of the lane.
    ([136.5, 80.0], false),
    ([110.5, 76.0], false),
    ([186.5, 76.0], false),
    // On the spine.
    ([160.0, 102.5], true),
    ([74.0, 115.0], true),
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
