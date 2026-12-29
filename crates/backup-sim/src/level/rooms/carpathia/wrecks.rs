//! Cars that nobody came back to, mostly before the station in the valley.

use super::{Land, Spot, cell};
use crate::level::{Car, CarKind};
use crate::utils::angle::Turn;

const CARS: [(CarKind, Spot, f32, u8); 8] = [
    (CarKind::Saloon, [187.5, 355.0], 4.0, 0),
    (CarKind::Hatchback, [191.8, 355.5], 356.0, 2),
    (CarKind::Van, [208.8, 354.5], 12.0, 1),
    (CarKind::Lorry, [178.0, 375.5], 82.0, 0),
    (CarKind::Saloon, [88.0, 366.0], 96.0, 1),
    (CarKind::Van, [300.0, 381.5], 70.0, 0),
    (CarKind::Lorry, [141.0, 61.5], 95.0, 1),
    (CarKind::Hatchback, [352.0, 211.0], 40.0, 0),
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
