//! Where people sat and watched: concrete, with a slit to one side and a way in on the other.

use super::{BUNKERS, Land};
use crate::level::Block;

/// Whether each of them looks to the south, and whether there is still light in it.
const LOOKS: [(bool, bool); 3] = [(true, true), (false, false), (false, false)];
const SIZE: [i32; 2] = [10, 8];

pub fn build(land: &mut Land) {
    for (spot, (looks_south, is_lit)) in BUNKERS.into_iter().zip(LOOKS) {
        let [x, y, z] = land.corner(spot, SIZE);
        let [to_x, to_z] = [x + SIZE[0], z + SIZE[1]];
        let level = &mut land.level;
        level.fill([x, y - 1, z], [to_x, y, to_z], Block::Floor);
        level.fill([x, y, z], [to_x, y + 6, to_z], Block::Concrete);
        level.fill([x + 1, y, z + 1], [to_x - 1, y + 5, to_z - 1], Block::Air);
        let (front, back) = match looks_south {
            true => (to_z - 1, z),
            false => (z, to_z - 1),
        };
        level.fill(
            [x + 2, y + 2, front],
            [to_x - 2, y + 4, front + 1],
            Block::Air,
        );
        level.fill([x + 6, y, back], [x + 9, y + 4, back + 1], Block::Air);
        // One also sees a little to the side.
        let aside = (front + back) / 2;
        level.fill([x, y + 2, aside], [x + 1, y + 4, aside + 2], Block::Air);
        let lamp = if is_lit {
            Block::SodiumLamp
        } else {
            Block::DeadLamp
        };
        level.fill([x + 4, y + 5, z + 3], [x + 6, y + 6, z + 4], lamp);
        level.fill([x, y + 6, front], [to_x, y + 7, front + 1], Block::Hazard);
        land.take([x - 1, z - 1], [SIZE[0] + 2, SIZE[1] + 2]);
        land.keep(spot, 6.5);
    }
}
