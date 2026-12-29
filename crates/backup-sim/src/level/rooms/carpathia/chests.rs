//! What can be searched beside the cars and in the houses: green chests on ledges and under roofs, and
//! long cases for guns where one is seen from afar, or sees nothing.

use super::{BLOCK_SIZE, Land, Spot, cell};
use crate::level::{Block, Cell, Container};
use crate::utils::angle::Turn;
use crate::utils::rng::Rng;
use crate::utils::vec3::Vec3;

const CHEST: &str = "chest";
const CASE: &str = "gun_case";
/// In how many of the places for them there is one.
const CHESTS: usize = 16;
const CASES: usize = 5;

/// Whether it is long along x, too.
const FOR_CHESTS: [(Spot, bool); 24] = [
    // Beside the ways up from the valley.
    ([176.0, 304.0], false),
    ([228.0, 293.0], true),
    ([174.0, 275.0], false),
    ([209.0, 258.5], true),
    // Around the hut and the shoulder.
    ([110.0, 246.0], false),
    ([132.0, 245.0], true),
    ([100.0, 233.0], false),
    ([145.0, 201.0], true),
    // On both sides of the bridge, and below it.
    ([256.0, 232.0], true),
    ([284.0, 240.0], true),
    ([271.0, 240.0], false),
    ([276.0, 258.0], false),
    ([308.0, 208.0], false),
    ([268.0, 181.0], true),
    ([310.0, 162.0], false),
    // Behind the mountain.
    ([138.0, 56.0], true),
    ([160.0, 58.0], false),
    ([62.0, 128.0], false),
    ([108.0, 152.0], false),
    ([352.0, 106.0], false),
    ([218.0, 98.0], true),
    ([88.0, 44.0], true),
    // At the mouths of the tunnel.
    ([40.0, 200.5], true),
    ([324.0, 218.0], true),
];
const FOR_CASES: [(Spot, bool); 9] = [
    // The tops, in the wind.
    ([206.0, 178.0], true),
    ([288.0, 133.5], true),
    ([136.0, 200.5], true),
    ([249.0, 153.0], true),
    // Where nobody sees them before they stand beside them.
    ([164.0, 235.0], true),
    ([240.0, 250.0], true),
    ([102.0, 186.0], false),
    ([210.0, 128.0], true),
    ([302.0, 104.0], true),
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
    let highs = columns.clone().map(|at| land.ground.high(at));
    let y = highs.fold(0, i32::max);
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
