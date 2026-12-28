//! Cars that were towed here to be shot at, and a few that were left on the way.

use super::{Land, Spot, cell};
use crate::level::{Car, CarKind};
use crate::utils::angle::Turn;

const CARS: [(CarKind, Spot, f32, u8); 28] = [
    // Along the lane.
    (CarKind::Lorry, [251.0, 139.0], 96.0, 0),
    (CarKind::Saloon, [275.0, 135.0], 62.0, 1),
    (CarKind::Van, [303.0, 145.0], 24.0, 0),
    (CarKind::Hatchback, [329.0, 135.0], 200.0, 2),
    (CarKind::Saloon, [353.0, 143.0], 8.0, 0),
    // Along the road in the north.
    (CarKind::Van, [66.0, 160.0], 80.0, 2),
    (CarKind::Hatchback, [160.0, 158.0], 285.0, 1),
    (CarKind::Lorry, [258.0, 206.0], 128.0, 1),
    (CarKind::Saloon, [440.0, 198.0], 95.0, 2),
    (CarKind::Van, [540.0, 210.0], 110.0, 0),
    (CarKind::Hatchback, [650.0, 202.0], 60.0, 2),
    (CarKind::Lorry, [780.0, 212.0], 274.0, 0),
    (CarKind::Saloon, [918.0, 194.0], 92.0, 1),
    // Along the road in the south, and at the passes.
    (CarKind::Saloon, [120.0, 300.0], 100.0, 0),
    (CarKind::Van, [236.0, 296.0], 84.0, 1),
    (CarKind::Lorry, [306.0, 276.0], 4.0, 1),
    (CarKind::Hatchback, [372.0, 308.0], 88.0, 0),
    (CarKind::Saloon, [470.0, 303.0], 71.0, 2),
    (CarKind::Van, [594.0, 246.0], 12.0, 0),
    (CarKind::Saloon, [636.0, 370.0], 97.0, 1),
    (CarKind::Hatchback, [740.0, 355.0], 256.0, 0),
    (CarKind::Van, [828.0, 366.0], 104.0, 2),
    (CarKind::Lorry, [900.0, 371.0], 86.0, 1),
    (CarKind::Saloon, [950.0, 354.0], 300.0, 0),
    // In the town.
    (CarKind::Saloon, [500.0, 372.2], 92.0, 0),
    (CarKind::Van, [554.0, 364.5], 3.0, 1),
    (CarKind::Hatchback, [512.0, 380.6], 84.0, 2),
    (CarKind::Lorry, [523.5, 402.0], 32.0, 0),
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
