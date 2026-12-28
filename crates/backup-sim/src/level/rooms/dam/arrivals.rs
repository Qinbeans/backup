//! Where enemies come from: over the road from both ends, along the beaches, and from below.

use super::ground::Ground;
use super::{DECK, GALLERY, HALL, ROAD, TUNNEL, place, shore};
use crate::level::{Arrivals, Cell, Level};

/// Enemies come from no nearer than this to the player, and by ways no longer than this, in
/// metres.
const NEAR: f32 = 17.0;
const FAR: f32 = 62.0;
const LOOKS_AROUND: f32 = 24.0;

const PLACES: [Cell; 21] = [
    // The ends of the road, and the towers.
    [18, ROAD, 49],
    [18, ROAD, 54],
    [238, ROAD, 49],
    [238, ROAD, 54],
    [66, ROAD, 66],
    [190, ROAD, 66],
    [135, ROAD, 33],
    // The galleries, from the bars at their ends and from between them.
    [62, GALLERY, 45],
    [194, GALLERY, 45],
    [114, GALLERY, 50],
    [144, GALLERY, 50],
    [126, GALLERY, 32],
    [108, TUNNEL, 52],
    [148, TUNNEL, 52],
    // The hall and the rooms beside it.
    [106, DECK, 80],
    [94, DECK, 80],
    [163, DECK, 64],
    [100, HALL, 77],
    [154, HALL, 80],
    [147, HALL, 86],
    [106, HALL, 86],
];
/// The corners on the beaches.
const BEACHES: [[i32; 2]; 4] = [[14, 34], [45, 36], [242, 34], [211, 36]];

pub fn build(level: &mut Level, ground: &Ground) {
    let beaches = BEACHES.map(|at| shore::stand(ground, at));
    level.arrivals = Arrivals {
        places: PLACES.map(place).into_iter().chain(beaches).collect(),
        near: NEAR,
        far: FAR,
        around: Some(LOOKS_AROUND),
    };
}
