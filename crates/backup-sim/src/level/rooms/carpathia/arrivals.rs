//! Where enemies come from: all over the mountain, from its foot to its tops.

use super::ground::{Ground, is_within};
use super::{BLOCK_SIZE, SIZE};
use crate::level::{Arrivals, Level};
use crate::utils::vec3::Vec3;

/// Enemies come from no nearer than this to the player, and by ways no longer than this, in
/// metres.
const NEAR: f32 = 32.0;
const FAR: f32 = 130.0;
const LOOKS_AROUND: f32 = 30.0;
/// There is a place for it in every square this wide, in blocks.
const APART: i32 = 28;
/// How far around the middle of it one is looked for.
const AROUND: i32 = 10;

pub fn build(level: &mut Level, ground: &Ground) {
    let squares = |long: i32| (APART..long - APART / 2).step_by(APART as usize);
    let middles = squares(SIZE[2]).flat_map(|z| squares(SIZE[0]).map(move |x| [x, z]));
    let places = middles.filter_map(|[x, z]| {
        let around = (0..AROUND).flat_map(|dz| (0..AROUND).map(move |dx| [dx, dz]));
        let mut near = around.map(|[dx, dz]| [x + dx, z + dz]);
        let free = near.find(|at| is_within(*at) && is_open(level, ground, *at));
        let free = free.map(|at| ground.stand(at));
        free.filter(|at| !level.is_guarded(*at))
    });
    level.arrivals = Arrivals {
        places: places.collect(),
        near: NEAR,
        far: FAR,
        around: Some(LOOKS_AROUND),
    };
}

/// Whether somebody large can stand there and walk away.
pub fn is_open(level: &Level, ground: &Ground, [x, z]: [i32; 2]) -> bool {
    let high = ground.high([x, z]);
    // Not in a house.
    if (high..high + 20).any(|y| level.block([x, y, z]).is_solid()) {
        return false;
    }
    let mut around = (-3..=3).flat_map(|dz| (-3..=3).map(move |dx| [x + dx, z + dz]));
    around.all(|at| {
        let here = ground.high(at);
        let mut above = (here..here + 6).map(|y| level.block([at[0], y, at[1]]));
        let is_near = (at[0] - x).abs().max((at[1] - z).abs()) <= 1;
        (here - high).abs() <= if is_near { 0 } else { 2 } && above.all(|block| !block.is_solid())
    }) && level.uprights.near(ground.stand([x, z])).iter().all(|one| {
        let out: Vec3 = one.out_to(ground.stand([x, z]));
        out.length() > one.thick + BLOCK_SIZE * 2.0
    })
}
