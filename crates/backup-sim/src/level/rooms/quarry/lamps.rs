//! Lamps on masts: on the bottom, where the roads begin, and at the gates.

use super::lay::GATES;
use super::{Land, Spot, cell};
use crate::level::Block;

const HIGH: i32 = 13;

/// Which way it leans over, too, in blocks along x and z.
const MASTS: [(Spot, [i32; 2], Block); 12] = [
    ([134.0, 178.0], [0, 1], Block::SodiumLamp),
    ([143.0, 137.0], [-1, 0], Block::SodiumLamp),
    ([184.0, 137.0], [0, -1], Block::DyingLamp),
    ([179.0, 184.0], [1, 0], Block::SodiumLamp),
    ([97.0, 89.0], [0, 1], Block::SodiumLamp),
    ([233.0, 232.0], [0, -1], Block::SodiumLamp),
    ([64.0, 66.0], [-1, 0], Block::DeadLamp),
    ([250.0, 184.0], [1, 0], Block::DyingLamp),
    ([64.0, 90.0], [-1, 0], Block::SodiumLamp),
    ([50.0, 262.0], [-1, 0], Block::SodiumLamp),
    ([246.0, 252.0], [1, 0], Block::DeadLamp),
    ([184.0, 266.0], [0, 1], Block::SodiumLamp),
];

pub fn build(land: &mut Land) {
    let gates = GATES.map(|[x, z]| ([x + 5.0, z + 5.0], [-1, 0], Block::SodiumLamp));
    for (spot, [dx, dz], lamp) in MASTS.into_iter().chain(gates) {
        let [x, z] = cell(spot);
        let y = land.ground.high([x, z]);
        let level = &mut land.level;
        level.fill([x, y, z], [x + 1, y + HIGH, z + 1], Block::Rust);
        level.set([x + dx, y + HIGH - 1, z + dz], Block::Rust);
        level.set([x + dx * 2, y + HIGH - 1, z + dz * 2], lamp);
        land.take([x, z], [1, 1]);
    }
}
