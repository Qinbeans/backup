//! What stands around in the mines: pillars that hold up the halls, tubs on the rails, and what was left
//! behind.

use super::Land;
use super::mines::KNOTS;
use crate::level::rooms::site::Site;
use crate::level::{Block, Cell};

/// From where, in blocks from the middle of a hall, how large, and what.
type Thing = (Cell, Cell, Block);

/// The west: tubs that wait for each other.
const WEST: [Thing; 7] = [
    ([-9, 0, -8], [3, 12, 3], Block::Rock),
    ([5, 0, 5], [3, 12, 3], Block::Rock),
    ([-3, 0, -3], [3, 2, 5], Block::Rust),
    ([-3, 0, 4], [3, 2, 5], Block::Rust),
    ([-2, 2, 5], [1, 1, 3], Block::Crate),
    ([8, 0, -9], [4, 3, 3], Block::Crate),
    ([-14, 0, 5], [2, 4, 2], Block::Machine),
];
/// The north, the largest: a breaker that never got out again.
const NORTH: [Thing; 7] = [
    ([-11, 0, -7], [4, 14, 4], Block::Rock),
    ([8, 0, 7], [4, 14, 4], Block::Rock),
    ([-3, 0, -4], [8, 5, 6], Block::Machine),
    ([-1, 5, -3], [4, 3, 4], Block::Pipe),
    ([-4, 0, -4], [1, 2, 6], Block::Hazard),
    ([7, 0, -12], [5, 3, 3], Block::Crate),
    ([-13, 0, 6], [3, 2, 5], Block::Rust),
];
/// The east: where they ate.
const EAST: [Thing; 6] = [
    ([5, 0, -8], [3, 11, 3], Block::Rock),
    ([-8, 0, 3], [3, 11, 3], Block::Rock),
    ([-3, 0, -6], [2, 2, 7], Block::Planks),
    ([0, 0, -6], [1, 1, 7], Block::Planks),
    ([-5, 0, -6], [1, 1, 7], Block::Planks),
    ([6, 0, 6], [4, 4, 3], Block::Crate),
];
/// The south: timber, and a tub that lies on its side.
const SOUTH: [Thing; 6] = [
    ([-8, 0, -4], [3, 12, 3], Block::Rock),
    ([6, 0, 2], [3, 12, 3], Block::Rock),
    ([-4, 0, 6], [9, 2, 2], Block::Planks),
    ([-3, 2, 6], [7, 1, 2], Block::Planks),
    ([1, 0, -9], [5, 3, 3], Block::Rust),
    ([9, 0, 9], [3, 3, 3], Block::Crate),
];
/// Further down: pumps that gave up.
const LANDING: [Thing; 1] = [([3, 0, -4], [3, 4, 3], Block::Machine)];
const LOWEST: [Thing; 4] = [
    ([-2, 0, -2], [4, 10, 4], Block::Rock),
    ([-9, 0, 2], [3, 4, 3], Block::Machine),
    ([-8, 4, 3], [1, 6, 1], Block::Pipe),
    ([5, 0, -8], [3, 2, 3], Block::Crate),
];
const THINGS: [(usize, &[Thing]); 6] = [
    (4, &WEST),
    (5, &NORTH),
    (6, &EAST),
    (7, &SOUTH),
    (17, &LANDING),
    (18, &LOWEST),
];

/// Lamps in the halls: green ones where one gets out from there the quickest.
const LAMPS: [(usize, [i32; 2], Block); 10] = [
    (4, [8, 8], Block::SodiumLamp),
    (4, [-8, -10], Block::DeadLamp),
    (5, [-8, 6], Block::SodiumLamp),
    (5, [8, -6], Block::SodiumLamp),
    (5, [-14, -12], Block::GreenLamp),
    (6, [-2, 8], Block::SodiumLamp),
    (6, [8, 2], Block::DeadLamp),
    (7, [4, -4], Block::SodiumLamp),
    (17, [-3, 2], Block::SodiumLamp),
    (18, [4, 4], Block::SodiumLamp),
];

pub fn build(land: &mut Land) {
    for (knot, things) in THINGS {
        let mut site = hall(land, knot);
        for thing in things {
            fill(&mut site, *thing);
        }
        if knot == 18 {
            flood(&mut site);
        }
    }
    for (knot, [x, z], lamp) in LAMPS {
        let site = hall(land, knot);
        let at = |y| [site.at[0] + x, site.at[1] + y, site.at[2] + z];
        // Below the ceiling, wherever that is.
        let top = (0..20).find(|y| site.level.block(at(*y)).is_solid());
        if let Some(top) = top.filter(|top| *top > 5) {
            let at = at(top - 1);
            site.level.set(at, lamp);
        }
    }
}

fn hall(land: &mut Land, knot: usize) -> Site<'_> {
    let ([x, z], floor) = KNOTS[knot];
    Site {
        level: &mut land.level,
        at: [(x * 2.0) as i32, floor, (z * 2.0) as i32],
    }
}

/// Water gathers in the lowest.
fn flood(site: &mut Site) {
    for (x, z) in (-11..11).flat_map(|z| (-11..11).map(move |x| (x, z))) {
        let [bed, over] = [-1, 0].map(|y| [site.at[0] + x, site.at[1] + y, site.at[2] + z]);
        let is_floor = site.level.block(over) == Block::Air;
        if is_floor && x * x + z * z < 90 && site.level.block(bed).is_sloped() {
            site.level.set(bed, Block::Water);
        }
    }
}

/// Only where there is air: up to the ceiling, and not into the wall.
fn fill(site: &mut Site, (from, [wide, high, deep], block): Thing) {
    for y in 0..high {
        for (x, z) in (0..deep).flat_map(|z| (0..wide).map(move |x| (x, z))) {
            let at = [x, y, z];
            let at = [0, 1, 2].map(|i| site.at[i] + from[i] + at[i]);
            if site.level.block(at) == Block::Air {
                site.level.set(at, block);
            }
        }
    }
}
