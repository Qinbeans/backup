//! The cars that were left on the road, as if everybody had run. They are cover, and between them
//! and the parapets there is always a way, but never a straight one.

use super::ROAD;
use crate::level::{BLOCK_SIZE, Car, CarKind, Level};
use crate::utils::angle::Turn;
use crate::utils::rng::Rng;
use crate::utils::vec3::Vec3;

use CarKind::{Hatchback, Lorry, Saloon, Van};

/// Where the middle of each is along x and z in metres, and where it points in degrees: 90 is east.
const CARS: [(CarKind, f32, f32, f32); 27] = [
    // Before the western checkpoint.
    (Saloon, 9.6, 22.3, 93.0),
    (Hatchback, 11.4, 26.0, 262.0),
    (Van, 13.4, 29.0, 90.0),
    // On the dam, from west to east.
    (Saloon, 32.4, 22.1, 88.0),
    (Hatchback, 34.2, 26.7, 274.0),
    (Hatchback, 36.6, 23.9, 62.0),
    (Van, 41.4, 26.9, 268.0),
    (Saloon, 41.6, 21.2, 96.0),
    (Saloon, 46.6, 24.3, 38.0),
    (Hatchback, 50.6, 27.6, 278.0),
    (Van, 52.6, 22.8, 87.0),
    (Saloon, 57.0, 26.2, 112.0),
    (Lorry, 63.6, 24.3, 64.0),
    (Hatchback, 69.6, 21.4, 262.0),
    (Saloon, 70.8, 26.7, 94.0),
    (Van, 75.8, 23.6, 128.0),
    (Saloon, 78.6, 19.8, 90.0),
    (Saloon, 82.2, 26.4, 247.0),
    (Hatchback, 84.4, 21.7, 84.0),
    (Saloon, 88.6, 24.7, 8.0),
    (Van, 94.0, 20.9, 271.0),
    (Hatchback, 93.8, 27.0, 82.0),
    (Saloon, 98.4, 24.4, 284.0),
    // Behind the eastern checkpoint.
    (Saloon, 109.4, 26.3, 268.0),
    (Van, 116.4, 22.4, 97.0),
    (Hatchback, 115.0, 29.1, 270.0),
    (Hatchback, 116.4, 26.0, 238.0),
];

pub fn build(level: &mut Level, rng: &mut Rng) {
    for (kind, x, z, degrees) in CARS {
        level.park(Car {
            kind,
            at: Vec3::new(x, ROAD as f32 * BLOCK_SIZE, z),
            facing: Turn::from_degrees(degrees),
            paint: rng.below(CarKind::PAINTS) as u8,
        });
    }
}
