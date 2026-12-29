//! Right through the mountain, below the clouds: two halves that do not lie in one line, so that nobody
//! sees from one mouth to the other, and a hall in which they meet.

use std::ops::Range;

use super::lay::{BORE, EAST, HALL, TUNNEL, WEST};
use super::{Land, SIZE};
use crate::level::Block;
use crate::level::rooms::site::Site;

const HIGH: i32 = 6;
/// Every so many blocks there is a lamp, and every so many of those still burn.
const LAMPS: i32 = 22;
const BURNS: i32 = 3;

pub fn build(land: &mut Land) {
    let [low, end] = HALL.map(|at| at.map(|n| (n * 2.0) as i32));
    bore(land, WEST, 40..low[0]);
    bore(land, EAST, end[0]..SIZE[0] - 40);
    hall(land, low, [end[0] - low[0], end[1] - low[1]]);
}

fn rows(middle: f32) -> Range<i32> {
    ((middle - BORE) * 2.0) as i32..((middle + BORE) * 2.0) as i32
}

/// Everything along one line that has enough rock above it.
fn bore(land: &mut Land, middle: f32, xs: Range<i32>) {
    let zs = rows(middle);
    let (from, to) = (zs.start - 1, zs.end + 1);
    for x in xs {
        if !land.ground.covers_the_tunnel(x, from, to) {
            continue;
        }
        let is_mouth = [x - 1, x + 1]
            .iter()
            .any(|x| !land.ground.covers_the_tunnel(*x, from, to));
        let y = TUNNEL;
        let level = &mut land.level;
        level.fill([x, y - 1, from], [x + 1, y, to], Block::Floor);
        level.fill([x, y, from], [x + 1, y + HIGH + 1, to], Block::Concrete);
        level.fill([x, y, zs.start], [x + 1, y + HIGH, zs.end], Block::Air);
        if is_mouth {
            let top = y + HIGH;
            level.fill([x, top, from], [x + 1, top + 1, to], Block::Hazard);
        } else if x % LAMPS == 0 {
            let lamp = match x / LAMPS % BURNS {
                0 => Block::SodiumLamp,
                _ => Block::DeadLamp,
            };
            let z = (zs.start + zs.end) / 2;
            level.fill([x, y + HIGH - 1, z - 1], [x + 1, y + HIGH, z + 1], lamp);
        } else if x % LAMPS == LAMPS / 2 {
            // Something to be behind, on one side and then on the other.
            let z = match x / LAMPS % 2 {
                0 => zs.start,
                _ => zs.end - 3,
            };
            level.fill([x, y, z], [x + 1, y + 3, z + 3], Block::Crate);
        }
    }
}

fn hall(land: &mut Land, [x, z]: [i32; 2], [wide, deep]: [i32; 2]) {
    let mut site = Site {
        level: &mut land.level,
        at: [x, TUNNEL, z],
    };
    let high = 10;
    site.fill([0, -1, 0], [wide, 1, deep], Block::Floor);
    site.walls([0, 0, 0], [wide, high, deep], Block::Concrete);
    site.fill([0, high, 0], [wide, 1, deep], Block::Concrete);
    for (x, middle) in [(0, WEST), (wide - 1, EAST)] {
        let rows = rows(middle);
        let size = [1, HIGH, rows.end - rows.start];
        site.fill([x, 0, rows.start - z], size, Block::Air);
    }
    // Where they kept what they shot down snow with, and a room for whoever was on duty.
    let far = deep - 14;
    site.fill([1, 0, far], [14, high, 1], Block::Concrete);
    site.door([9, 0, far], [3, 1]);
    site.window([3, 0, far], [4, 1]);
    site.fill([15, 0, far], [1, high, 13], Block::Concrete);
    site.search("locker", [2, 0, deep - 2], [2, 4, 1], Block::Machine);
    site.search("locker", [5, 0, deep - 2], [2, 4, 1], Block::Machine);
    site.fill([2, 0, far + 3], [2, 2, 4], Block::Planks);
    site.fill([7, high - 1, far + 6], [2, 1, 1], Block::GreenLamp);
    site.fill([20, 0, 6], [4, 4, 3], Block::Crate);
    site.fill([22, 0, 9], [3, 2, 3], Block::Crate);
    site.fill([18, 0, 22], [3, 3, 6], Block::Rust);
    site.fill([6, 0, 28], [4, 3, 4], Block::Crate);
    site.search("chest", [26, 0, 3], [1, 1, 2], Block::Machine);
    site.fill([15, high - 1, 14], [2, 1, 2], Block::SodiumLamp);
}
