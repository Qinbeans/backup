//! Lorries and cars that never got out of the pit, or never got in.

use super::lay::RIM;
use super::{Land, Spot, between, cell, ground, middle};
use crate::level::{Car, CarKind};
use crate::utils::angle::Turn;

const CARS: [(CarKind, Spot, f32, u8); 19] = [
    // On the bottom.
    (CarKind::Lorry, [148.0, 146.0], 20.0, 0),
    (CarKind::Lorry, [176.0, 172.0], 62.0, 1),
    (CarKind::Van, [140.0, 172.0], 130.0, 2),
    // Around the pit.
    (CarKind::Lorry, [158.0, 270.5], 92.0, 0),
    (CarKind::Lorry, [258.0, 219.0], 70.0, 2),
    (CarKind::Saloon, [55.0, 104.0], 8.0, 1),
    (CarKind::Hatchback, [60.5, 104.0], 355.0, 0),
    (CarKind::Van, [34.0, 45.0], 60.0, 1),
    (CarKind::Saloon, [288.0, 66.0], 200.0, 2),
    (CarKind::Lorry, [70.0, 285.0], 84.0, 1),
    (CarKind::Van, [48.0, 232.0], 10.0, 0),
    (CarKind::Hatchback, [226.0, 262.0], 40.0, 2),
    (CarKind::Van, [242.0, 34.0], 5.0, 2),
    // On the roads down, the first of each beside where it begins.
    (CarKind::Lorry, [87.0, 107.5], 48.0, 2),
    (CarKind::Van, [181.0, 77.5], 100.0, 0),
    (CarKind::Lorry, [230.5, 150.0], 176.0, 0),
    (CarKind::Lorry, [101.0, 196.0], 325.0, 1),
    (CarKind::Saloon, [210.0, 140.0], 170.0, 1),
    (CarKind::Van, [126.0, 211.0], 300.0, 0),
];

/// How far around it the ground has to be even.
fn around(kind: CarKind) -> f32 {
    let [wide, long] = kind.size();
    (wide * wide + long * long).sqrt() / 2.0 + 0.3
}

/// Make the ground even below each, but for what is much higher or lower there.
pub fn level_off(high: &mut [i32]) {
    for (kind, spot, ..) in CARS {
        let (wide, at) = (around(kind), cell(spot));
        let level = high[ground::index(at)];
        let far = (wide * 2.0) as i32 + 1;
        let near = (-far..=far).flat_map(|dz| (-far..=far).map(move |dx| [dx, dz]));
        for [dx, dz] in near {
            let column = [at[0] + dx, at[1] + dz];
            let here = &mut high[ground::index(column)];
            if between(middle(column), spot) < wide && (*here - level).abs() <= 2 {
                *here = level;
            }
        }
    }
}

pub fn build(land: &mut Land) {
    for (kind, spot, degrees, paint) in CARS {
        let at = land.ground.stand(cell(spot));
        land.level.park(Car {
            kind,
            at,
            facing: Turn::from_degrees(degrees),
            paint,
        });
        // One gets past those on the roads down.
        let is_up = land.ground.high(cell(spot)) >= RIM - 2;
        land.keep(spot, around(kind) + if is_up { 0.3 } else { 1.6 });
    }
}
