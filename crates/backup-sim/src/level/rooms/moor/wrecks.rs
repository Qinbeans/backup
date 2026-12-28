//! Cars that were towed here to be shot at, and a few that were left on the way.

use super::{Land, Spot, cell};
use crate::level::{Car, CarKind};
use crate::utils::angle::Turn;

const CARS: [(CarKind, Spot, f32, u8); 10] = [
    (CarKind::Lorry, [70.0, 77.0], 96.0, 0),
    (CarKind::Saloon, [94.0, 73.0], 62.0, 1),
    (CarKind::Van, [122.0, 83.0], 24.0, 0),
    (CarKind::Hatchback, [148.0, 73.0], 200.0, 2),
    (CarKind::Saloon, [172.0, 81.0], 8.0, 0),
    (CarKind::Van, [47.0, 80.0], 170.0, 2),
    (CarKind::Lorry, [111.0, 178.0], 4.0, 1),
    (CarKind::Van, [129.0, 172.0], 38.0, 1),
    (CarKind::Saloon, [115.5, 135.0], 168.0, 2),
    (CarKind::Hatchback, [212.0, 124.0], 285.0, 1),
];

/// Where the ground is even for them, and how far around.
pub fn grounds() -> impl Iterator<Item = (Spot, f32)> {
    CARS.into_iter().map(|(kind, spot, ..)| {
        let [wide, long] = kind.size();
        (spot, (wide * wide + long * long).sqrt() / 2.0 + 0.5)
    })
}

pub fn build(land: &mut Land) {
    for ((kind, spot, degrees, paint), (_, around)) in CARS.into_iter().zip(grounds()) {
        let at = land.ground.stand(cell(spot));
        let facing = Turn::from_degrees(degrees);
        land.level.park(Car {
            kind,
            at,
            facing,
            paint,
        });
        land.keep(spot, around + 0.3);
    }
}
