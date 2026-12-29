//! The town: a crossing with a police station, a grocery and a few houses. Every building has more
//! than one way out, and windows to more than one side.

mod grocery;
mod houses;
mod police;

use super::lay::TOWN;
use super::{Land, cell};
use crate::level::rooms::site::Site;
use crate::level::{Block, Tree, TreeKind};

/// Their first blocks along x and z, from the middle of the town.
const POLICE: [i32; 2] = [-56, -46];
const GROCERY: [i32; 2] = [14, -40];
/// Low walls and fences around the yards: from where, how long, along x or not, and which.
const FENCES: [([i32; 2], i32, bool, Block); 9] = [
    ([-12, -46], 24, false, Block::Fence),
    ([-56, -52], 34, true, Block::Fence),
    ([12, -46], 16, true, Block::Fence),
    ([38, -68], 20, false, Block::Fence),
    ([-10, 13], 16, false, Block::Brick),
    ([-44, 34], 22, true, Block::Fence),
    ([12, 36], 26, true, Block::Fence),
    ([62, 12], 20, false, Block::Fence),
    ([10, 48], 14, false, Block::Brick),
];
/// Hedges, each a row of bushes: from where, how many, and whether along x.
const HEDGES: [([i32; 2], i32, bool); 5] = [
    ([-60, -34], 7, false),
    ([58, -34], 6, false),
    ([-38, 64], 6, true),
    ([16, 60], 5, true),
    ([36, 40], 5, false),
];
/// What carried the wires.
const POSTS: [[i32; 2]; 7] = [
    [6, -62],
    [6, -34],
    [-7, -8],
    [34, -7],
    [66, -7],
    [-60, -7],
    [6, 34],
];

pub fn build(land: &mut Land) {
    let [x, z] = cell(TOWN);
    let y = land.ground.high([x, z]);
    let on = |[dx, dz]: [i32; 2]| [x + dx, z + dz];
    let mut one = |at: [i32; 2], [wide, deep]: [i32; 2], build: &dyn Fn(&mut Site)| {
        let [x, z] = on(at);
        build(&mut Site {
            level: &mut land.level,
            at: [x, y, z],
        });
        land.take([x - 1, z - 1], [wide + 2, deep + 2]);
    };
    one(POLICE, police::SIZE, &police::build);
    one(GROCERY, grocery::SIZE, &grocery::build);
    for house in &houses::HOUSES {
        one(house.at, house.size, &|site| house.build(site));
    }
    for (at, long, along_x, block) in FENCES {
        let [x, z] = on(at);
        let [wide, deep] = if along_x { [long, 1] } else { [1, long] };
        // One gets through in the middle.
        for i in (0..long).filter(|i| (i - long / 2).abs() > 1) {
            let [x, z] = if along_x { [x + i, z] } else { [x, z + i] };
            land.level.fill([x, y, z], [x + 1, y + 2, z + 1], block);
        }
        land.take([x, z], [wide, deep]);
    }
    for (at, count, along_x) in HEDGES {
        for i in 0..count {
            let [x, z] = on(at);
            let [x, z] = if along_x {
                [x + i * 3, z]
            } else {
                [x, z + i * 3]
            };
            let kind = TreeKind::Spruce;
            let foot = [x, land.ground.high([x, z]), z];
            let size = 3 + i % 2;
            land.level.plant(Tree { kind, foot, size });
        }
    }
    for at in POSTS {
        let [x, z] = on(at);
        let foot = [x, land.ground.high([x, z]), z];
        let kind = TreeKind::Post;
        let size = 13;
        land.level.plant(Tree { kind, foot, size });
        land.take([x, z], [1, 1]);
    }
    land.keep(TOWN, 44.0);
}
