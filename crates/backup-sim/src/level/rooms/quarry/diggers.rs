//! Machines that stand where work stopped: diggers with a long arm, and a loader.

use super::lay::BOTTOM;
use super::{Land, Spot, cell};
use crate::level::Block;
use crate::level::rooms::site::Site;

/// Where they stand, and whether their arm points to larger x.
pub const DIGGERS: [(Spot, bool); 4] = [
    ([180.0, 156.0], true),
    ([134.0, 152.0], false),
    ([236.0, 250.0], true),
    ([71.0, 225.0], true),
];
/// So many blocks to the first corner, and along x and z.
const HALF: [i32; 2] = [4, 3];

pub fn build(land: &mut Land) {
    for (spot, to_east) in DIGGERS {
        let [x, z] = cell(spot);
        let y = under(spot)
            .map(|at| land.ground.high(at))
            .fold(BOTTOM, i32::max);
        let mut site = Site {
            level: &mut land.level,
            at: [x, y, z],
        };
        digger(&mut site, if to_east { 1 } else { -1 });
        land.take([x - HALF[0], z - HALF[1]], [9, 7]);
        land.keep(spot, 7.0);
    }
}

/// The columns that the tracks of one stand on.
pub fn under(spot: Spot) -> impl Iterator<Item = [i32; 2]> {
    let [x, z] = cell(spot);
    let sides = [z - 3, z - 2, z + 2, z + 3].into_iter();
    sides.flat_map(move |z| (x - HALF[0]..=x + HALF[0]).map(move |x| [x, z]))
}

/// Two tracks, a body that turned on them, and an arm that goes up, out and down again.
fn digger(site: &mut Site, way: i32) {
    for z in [-3, 2] {
        site.fill([-4, -2, z], [9, 4, 2], Block::Pipe);
    }
    site.fill([-2, 1, -1], [5, 1, 3], Block::Rust);
    site.fill([-4, 2, -3], [8, 3, 6], Block::Hazard);
    // Where somebody sat, beside the arm.
    let cabin = if way > 0 { 1 } else { -4 };
    site.fill([cabin, 5, 0], [3, 3, 3], Block::Machine);
    let mut along = |from: i32, up: i32, high: i32, block| {
        site.fill([from * way, up, -2], [1, high, 2], block);
    };
    // Its foot is on the body.
    along(3, 5, 1, Block::Hazard);
    for (i, up) in [5, 6, 7, 8, 9, 9, 8, 7].into_iter().enumerate() {
        along(4 + i as i32, up, 2, Block::Hazard);
    }
    along(11, 3, 5, Block::Rust);
    along(12, 1, 3, Block::Rust);
    along(11, 1, 2, Block::Rust);
}
