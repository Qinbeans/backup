//! Places to watch from. There are few of them, and all of them are above the clouds: whoever stays
//! within or below those is safe from long guns, and whoever comes out at the top is not.

use super::arrivals::is_open;
use super::ground::{Ground, is_within};
use super::lay::TOPS;
use super::{Spot, between, cell};
use crate::level::Level;
use crate::level::clouds::{HALF, MIDDLE, RISES, TOP};
use crate::utils::vec3::Vec3;

/// So far along the tops there is one, in metres, and so far from each other at least.
const EVERY: f32 = 9.0;
const APART: f32 = 15.0;
/// How far around that the highest is looked for, in blocks.
const AROUND: i32 = 9;

pub fn build(level: &mut Level, ground: &Ground) {
    let clear = MIDDLE + RISES + HALF + TOP;
    let mut found: Vec<Vec3> = Vec::new();
    for spot in along_the_tops() {
        let [x, z] = cell(spot);
        let around = (-AROUND..=AROUND).flat_map(|dz| (-AROUND..=AROUND).map(move |dx| [dx, dz]));
        let columns = around.map(|[dx, dz]| [x + dx, z + dz]);
        let free = columns.filter(|at| is_within(*at) && is_open(level, ground, *at));
        let Some(top) = free.max_by_key(|at| ground.high(*at)) else {
            continue;
        };
        let at = ground.stand(top);
        let is_apart = found.iter().all(|one| (*one - at).length() > APART);
        if is_apart && at.y > clear - RISES / 2.0 {
            found.push(at);
        }
    }
    level.lookouts = found;
}

fn along_the_tops() -> impl Iterator<Item = Spot> {
    TOPS.windows(2).flat_map(|two| {
        let ([ax, az], [bx, bz]) = (two[0], two[1]);
        let steps = (between(two[0], two[1]) / EVERY).ceil().max(1.0) as u32;
        (0..=steps).map(move |i| {
            let share = i as f32 / steps as f32;
            [ax + (bx - ax) * share, az + (bz - az) * share]
        })
    })
}
