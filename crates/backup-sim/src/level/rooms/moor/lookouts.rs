//! Heights to watch from: along the ridges and on the knolls, wherever one sees far to several
//! sides, and on two roofs of the town.

use super::arrivals::is_open;
use super::ground::{Ground, is_within};
use super::lay::{RIDGES, TOWN};
use super::{Spot, cell, place};
use crate::level::Level;
use crate::player::EYE_HEIGHT;
use crate::utils::angle::Turn;
use crate::utils::vec3::Vec3;

/// So far along a ridge there is one, in metres, and so far from each other at least.
const EVERY: f32 = 24.0;
const APART: f32 = 19.0;
/// How far around that the highest is looked for, in blocks.
const AROUND: i32 = 7;
/// To so many of these sides one has to see so far, in metres, a little downwards.
const SIDES: u16 = 16;
const OPEN: usize = 5;
const FAR: f32 = 85.0;
const DOWN: f32 = -0.05;
/// The roofs of the police station and the grocery, from the middle of the town: along x and z in
/// metres, and up in blocks.
const ROOFS: [(Spot, i32); 2] = [([-20.0, -11.0], 14), ([12.0, -13.0], 8)];

pub fn build(level: &mut Level, ground: &Ground) {
    let mut found: Vec<Vec3> = Vec::new();
    for (off, up) in ROOFS {
        let [x, z] = cell([TOWN[0] + off[0], TOWN[1] + off[1]]);
        let y = ground.high(cell(TOWN)) + up;
        found.push(place([x, y, z]));
    }
    for spot in along_the_ridges() {
        let [x, z] = cell(spot);
        let around = (-AROUND..=AROUND).flat_map(|dz| (-AROUND..=AROUND).map(move |dx| [dx, dz]));
        let columns = around.map(|[dx, dz]| [x + dx, z + dz]);
        let free = columns.filter(|at| is_within(*at) && is_open(level, ground, *at));
        let Some(top) = free.max_by_key(|at| ground.high(*at)) else {
            continue;
        };
        let at = ground.stand(top);
        let is_apart = found.iter().all(|one| (*one - at).length() > APART);
        if is_apart && sees_far(level, at) {
            found.push(at);
        }
    }
    level.lookouts = found;
}

fn along_the_ridges() -> impl Iterator<Item = Spot> {
    let parts = RIDGES.iter().flat_map(|ridge| ridge.line.windows(2));
    parts.flat_map(|two| {
        let ([ax, az], [bx, bz]) = (two[0], two[1]);
        let long = super::between(two[0], two[1]);
        let steps = (long / EVERY).ceil().max(1.0) as u32;
        (0..=steps).map(move |i| {
            let share = i as f32 / steps as f32;
            [ax + (bx - ax) * share, az + (bz - az) * share]
        })
    })
}

fn sees_far(level: &Level, at: Vec3) -> bool {
    let eye = at + Vec3::new(0.0, EYE_HEIGHT, 0.0);
    let ways = (0..SIDES).map(|i| Turn(i * (u16::MAX / SIDES + 1)).sin_cos());
    let open = ways.filter(|(sin, cos)| {
        let way = Vec3::new(*sin, DOWN, -*cos).normalized();
        (level.first_hit(eye, way).at - eye).length() > FAR
    });
    open.count() >= OPEN
}
