//! The high fence around it all, and old walls of stones without mortar, which are good to lie
//! behind.

use super::ground::{FENCE, SPINE};
use super::lines::nearest;
use super::{Land, SIZE, Spot, cell, middle};
use crate::level::Block;

const HIGH: i32 = 6;
/// And nobody gets over it within so many blocks above that.
const OVER: i32 = 16;
/// So many blocks from one of its posts to the next.
const POSTS: i32 = 10;
/// Where the road goes out, along x in blocks.
const GATE: [i32; 2] = [236, 248];
/// The stones are so long without a gap, and a gap is so long, in blocks.
const STONES: i32 = 13;
const GAP: i32 = 4;

/// How high the wall on the ridge is, in blocks, how far apart its gaps are and how wide, in metres.
const TALL: i32 = 4;
const HOLES: f32 = 19.0;
const HOLE: f32 = 2.6;

/// From where to where there are stones, always along x or along z.
const WALLS: [[Spot; 2]; 13] = [
    [[44.0, 106.0], [64.0, 106.0]],
    [[24.0, 104.0], [24.0, 130.0]],
    [[24.0, 130.0], [50.0, 130.0]],
    [[88.0, 144.0], [110.0, 144.0]],
    [[88.0, 144.0], [88.0, 170.0]],
    [[132.0, 162.0], [132.0, 182.0]],
    [[96.0, 172.0], [114.0, 172.0]],
    [[190.0, 114.0], [190.0, 132.0]],
    [[190.0, 114.0], [226.0, 114.0]],
    [[206.0, 146.0], [228.0, 146.0]],
    [[80.0, 48.0], [110.0, 48.0]],
    [[142.0, 46.0], [172.0, 46.0]],
    [[24.0, 44.0], [46.0, 44.0]],
];

pub fn build(land: &mut Land) {
    boundary(land);
    for [from, to] in WALLS {
        wall(land, cell(from), cell(to));
    }
    let [low, to_x, to_z] = [FENCE, SIZE[0] - FENCE - 1, SIZE[2] - FENCE - 1];
    for x in low..=to_x {
        fence(land, [x, low], x);
        fence(land, [x, to_z], x);
    }
    for z in low + 1..to_z {
        fence(land, [low, z], z);
        fence(land, [to_x, z], z);
    }
}

/// One column of the fence, from the lowest ground beside it up.
fn fence(land: &mut Land, [x, z]: [i32; 2], along: i32) {
    let beside = [[x, z], [x - 1, z], [x + 1, z], [x, z - 1], [x, z + 1]];
    let highs = beside.map(|at| land.ground.high(at));
    let most = highs.into_iter().fold(0, i32::max);
    let y = land.ground.high([x, z]);
    let is_gate = z > SIZE[2] / 2 && (GATE[0]..GATE[1]).contains(&x);
    let block = match along % POSTS {
        0 => Block::Rust,
        _ if is_gate => Block::Hazard,
        _ => Block::Rail,
    };
    let top = (most + HIGH + OVER).min(SIZE[1]);
    land.level
        .fill([x, y, z], [x + 1, top, z + 1], Block::Brink);
    let high = if block == Block::Hazard {
        y + 2
    } else {
        most + HIGH
    };
    land.level.fill([x, y, z], [x + 1, high, z + 1], block);
    land.take([x, z], [1, 1]);
}

/// A wall as high as a person, all along the lower ridge: from there one sees to one side of it or
/// to the other. One gets through where it has fallen in.
fn boundary(land: &mut Land) {
    let whole = nearest(&SPINE.line, SPINE.line[0]).long;
    for z in 0..SIZE[2] {
        for x in 0..SIZE[0] {
            let near = nearest(&SPINE.line, middle([x, z]));
            let (along, gap) = (near.along % HOLES, HOLES - HOLE);
            let is_there = near.away < 0.5 && near.along > 0.0 && near.along < whole;
            if !is_there || along > gap || !land.is_free([x, z], [1, 1], 0) {
                continue;
            }
            // It is a little lower beside a gap, but nobody climbs it there.
            let high = TALL - i32::from(along.min(gap - along) < 0.6);
            let y = land.ground.high([x, z]);
            // As high as that from wherever one stands beside it.
            let beside = (z - 2..=z + 2).flat_map(|z| (x - 2..=x + 2).map(move |x| [x, z]));
            let most = beside.map(|at| land.ground.high(at)).fold(y, i32::max);
            land.level
                .fill([x, y, z], [x + 1, most + high, z + 1], Block::Rock);
            land.take([x, z], [1, 1]);
        }
    }
}

/// It goes up and down with the ground, and now and then it has fallen in.
fn wall(land: &mut Land, [x, z]: [i32; 2], [to_x, to_z]: [i32; 2]) {
    let columns = (z..=to_z).flat_map(|z| (x..=to_x).map(move |x| [x, z]));
    for (i, [x, z]) in (0..).zip(columns) {
        let part = i % (STONES + GAP);
        if part >= STONES || !land.is_free([x, z], [1, 1], 0) {
            continue;
        }
        let y = land.ground.high([x, z]);
        // Its ends are lower than the rest.
        let high = if part == 0 || part == STONES - 1 {
            1
        } else {
            2
        };
        land.level
            .fill([x, y, z], [x + 1, y + high, z + 1], Block::Rock);
        land.take([x, z], [1, 1]);
    }
}
