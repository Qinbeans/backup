//! What can be searched beside the cars and in the houses: in the mines, on the bottom and on the land
//! around.

use super::{BLOCK_SIZE, Land, Spot, cell};
use crate::level::{Block, Cell, Container};
use crate::utils::angle::Turn;
use crate::utils::rng::Rng;
use crate::utils::vec3::Vec3;

const CHEST: &str = "chest";
const CASE: &str = "gun_case";
/// In how many of the places for them there is one.
const CHESTS: usize = 12;
const CASES: usize = 4;

/// Whether it is long along x, too, and how high about it is, in blocks: in the mines there is rock above.
const FOR_CHESTS: [(Spot, bool, i32); 20] = [
    // In the halls of the mines, and where galleries meet.
    ([85.0, 170.0], false, 24),
    ([97.0, 178.0], true, 24),
    ([145.0, 74.0], true, 24),
    ([159.0, 86.0], false, 24),
    ([246.0, 141.0], false, 24),
    ([235.0, 151.0], true, 24),
    ([164.0, 247.0], true, 24),
    ([176.0, 238.0], false, 24),
    ([226.0, 170.0], false, 10),
    ([203.0, 191.0], true, 10),
    // On the bottom.
    ([183.0, 150.0], false, 24),
    ([144.0, 158.0], false, 24),
    ([166.0, 116.5], true, 24),
    // On the land around.
    ([140.0, 48.0], true, 88),
    ([66.0, 54.0], true, 88),
    ([262.0, 120.0], false, 88),
    ([274.0, 180.0], false, 88),
    ([36.0, 160.0], true, 88),
    ([90.0, 274.0], true, 88),
    ([214.0, 286.0], false, 88),
];
const FOR_CASES: [(Spot, bool, i32); 8] = [
    // As far down as it goes.
    ([223.0, 171.0], true, 10),
    ([217.5, 164.0], false, 10),
    ([152.0, 89.0], true, 24),
    ([247.0, 150.0], false, 24),
    // On heaps, where one is seen.
    ([92.0, 40.0], true, 100),
    ([284.0, 142.0], true, 100),
    ([190.0, 162.0], true, 30),
    ([28.0, 206.0], false, 100),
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
        for (spot, along_x, high) in places.into_iter().take(count) {
            put(land, kind, spot, high, [long, along_x.into()]);
        }
    }
}

/// The floor nearest to a height that has air above it.
fn floor(land: &Land, [x, z]: [i32; 2], near: i32) -> i32 {
    let is_floor = |y: &i32| {
        land.level.block([x, *y, z]) == Block::Air && land.level.block([x, y - 1, z]).is_solid()
    };
    let mut far = (0..24).flat_map(|off| [near - off, near + off]);
    far.find(is_floor).unwrap_or(near)
}

/// On the highest floor below it. It is as large as its blocks.
fn put(land: &mut Land, kind: &'static str, spot: Spot, near: i32, [long, along_x]: [i32; 2]) {
    let [x, z] = cell(spot);
    let size = if along_x == 1 { [long, 1] } else { [1, long] };
    let columns = (z..z + size[1]).flat_map(|z| (x..x + size[0]).map(move |x| [x, z]));
    let floors: Vec<_> = columns.map(|at| (at, floor(land, at, near))).collect();
    let y = floors.iter().map(|(_, y)| *y).fold(0, i32::max);
    let block = if kind == CASE {
        Block::Rust
    } else {
        Block::Machine
    };
    for ([x, z], low) in floors {
        for y in low..=y {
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
