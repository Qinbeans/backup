//! Where enemies come from: all over the quarry, on the land around it, on the roads down, on the
//! bottom and out of the mines.

use super::ground::{Ground, is_within};
use super::mines::{KNOTS, MOUTHS};
use super::pit::Part;
use super::{BLOCK_SIZE, SIZE, cell, place};
use crate::level::{Arrivals, Cell, Level};
use crate::utils::vec3::Vec3;

/// Enemies come from no nearer than this to the player, and by ways no longer than this, in
/// metres.
const NEAR: f32 = 22.0;
const FAR: f32 = 85.0;
const LOOKS_AROUND: f32 = 26.0;
/// There is a place for it in every square this wide, in blocks.
const APART: i32 = 20;
/// How far around the middle of it one is looked for.
const AROUND: i32 = 8;

pub fn build(level: &mut Level, ground: &Ground) {
    let squares = |long: i32| (APART..long - APART / 2).step_by(APART as usize);
    let middles = squares(SIZE[2]).flat_map(|z| squares(SIZE[0]).map(move |x| [x, z]));
    let outside = middles.filter_map(|middle| {
        near(
            middle,
            |[x, z]| {
                (is_within([x, z])
                    && is_below_the_sky(level, [x, ground.high([x, z]), z])
                    && ground.part([x, z]) != Part::Face)
                    .then(|| [x, ground.high([x, z]), z])
            },
            level,
        )
    });
    // In each hall and wherever galleries meet.
    let below = KNOTS[MOUTHS..KNOTS.len() - 1].iter();
    let below = below.filter_map(|(spot, y)| near(cell(*spot), |[x, z]| Some([x, *y, z]), level));
    let places: Vec<Vec3> = outside.chain(below).map(stand).collect();
    level.arrivals = Arrivals {
        places,
        near: NEAR,
        far: FAR,
        around: Some(LOOKS_AROUND),
    };
}

/// Whoever is large does not get out of a house.
fn is_below_the_sky(level: &Level, [x, y, z]: Cell) -> bool {
    (y..SIZE[1]).all(|y| !level.block([x, y, z]).is_solid())
}

fn stand(at: Cell) -> Vec3 {
    place(at) + Vec3::new(0.25, 0.0, 0.25)
}

/// The first open one around a column.
fn near([x, z]: [i32; 2], at: impl Fn([i32; 2]) -> Option<Cell>, level: &Level) -> Option<Cell> {
    let off = |n: i32| if n % 2 == 0 { n / 2 } else { -(n + 1) / 2 };
    let around = (0..AROUND).flat_map(|dz| (0..AROUND).map(move |dx| [off(dx), off(dz)]));
    let mut columns = around.filter_map(|[dx, dz]| at([x + dx, z + dz]));
    columns.find(|at| is_open(level, *at))
}

/// Whether somebody large can stand there and walk away: a floor for a metre around, with room above.
fn is_open(level: &Level, [x, y, z]: Cell) -> bool {
    let is_air = |x, y, z| !level.block([x, y, z]).is_solid();
    let mut around = (-2..=2).flat_map(|dz: i32| (-2..=2).map(move |dx: i32| (dx, dz)));
    let free = around.all(|(dx, dz)| {
        let lift = i32::from(dx.abs().max(dz.abs()) > 1);
        let is_floor = (y - 1 - lift..=y - 1 + lift).any(|y| !is_air(x + dx, y, z + dz));
        is_floor && (y + lift..y + 4).all(|y| is_air(x + dx, y, z + dz))
    });
    let at = stand([x, y, z]);
    free && level.uprights.near(at).iter().all(|one| {
        let out: Vec3 = one.out_to(at);
        out.length() > one.thick + BLOCK_SIZE * 2.0
    })
}
