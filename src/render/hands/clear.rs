//! How far ahead of the eye a gun has to be, so that nothing of it in view is nearer than the picture
//! begins. What is nearer is cut away, and one would see into it.

use backup_sim::utils::vec3::Vec3;

use super::FIELD_OF_VIEW;
use super::plan::{Planned, VOXEL};
use crate::content::models::Placed;

/// Where the picture begins, in metres from the eye. The engine has it so.
pub const BEGINS: f32 = 0.05;
/// A little more than that, since a hand is never still.
const SPARE: f32 = 0.005;
/// How wide the picture is, by its height, on the widest of the usual screens.
const WIDEST: f32 = 1.8;
/// How far a gun is moved at a time, and at most.
const STEP: f32 = 0.002;
const MOST: f32 = 0.16;

/// The voxels on the outside of a part that are not further than this from a place, all in metres from
/// the grip.
pub fn outside(part: &Planned, place: Vec3, far: f32) -> Vec<Vec3> {
    const SIDES: [[i32; 3]; 6] = [
        [1, 0, 0],
        [-1, 0, 0],
        [0, 1, 0],
        [0, -1, 0],
        [0, 0, 1],
        [0, 0, -1],
    ];
    let is_there = |cell: [i32; 3]| part.model.at(cell).is_some();
    let is_out = |[x, y, z]: [i32; 3]| {
        let mut sides = SIDES.iter();
        sides.any(|[a, b, c]| !is_there([x + a, y + b, z + c]))
    };
    let [wide, high, long] = part.model.size();
    let cells = (0..long).flat_map(|z| (0..high).map(move |y| (y, z)));
    let cells = cells.flat_map(|(y, z)| (0..wide).map(move |x| [x, y, z]));
    let from_grip = |cell: [i32; 3]| {
        let [x, y, z] = std::array::from_fn(|i| cell[i] as f32 + 0.5 - part.origin[i]);
        Vec3::new(x, y, z) * VOXEL
    };
    let cells = cells.filter(|cell| (from_grip(*cell) - place).length() < far);
    let cells = cells.filter(|cell| is_there(*cell) && is_out(*cell));
    cells.map(from_grip).collect()
}

/// How much of a detour is made at a part of the way: nothing at both ends, and all in the middle.
pub fn arc(part: f32) -> f32 {
    (part * std::f32::consts::PI).sin()
}

/// Whether something this far from the eye would be seen, if the picture did not begin behind it.
/// `half` is half of the picture's height, a metre away.
pub fn is_cut(at: Vec3, half: f32, begins: f32) -> bool {
    let away = -at.z;
    let edge = away * half;
    (0.0..begins).contains(&away)
        && at.y.abs() < edge + VOXEL / 2.0
        && at.x.abs() < edge * WIDEST + VOXEL / 2.0
}

/// Straight ahead, and for a moment in which nobody looks through a sight also down.
pub const AHEAD: Vec3 = Vec3::new(0.0, 0.0, -1.0);
pub const DETOURS: [Vec3; 3] = [AHEAD, Vec3::new(0.0, -0.8, -0.6), Vec3::new(0.0, -1.0, 0.0)];

/// How far a gun has to be moved this way at the eye, in metres. `parts` are the voxels of each, and
/// how that part is held. `thrown` is how far back a shot throws it.
pub fn further(parts: &[(&[Vec3], Placed)], way: Vec3, thrown: f32) -> f32 {
    let half = (FIELD_OF_VIEW[1] / 2.0).to_radians().tan();
    let begins = BEGINS + SPARE + thrown;
    let reach = begins * half;
    // Whatever is far from the middle of the view never matters.
    let is_near = |at: &Vec3| {
        (-reach - VOXEL..reach + VOXEL + MOST).contains(&at.y)
            && at.x.abs() < reach * WIDEST + VOXEL
            && (-MOST..begins).contains(&-at.z)
    };
    let near: Vec<Vec3> = (parts.iter())
        .flat_map(|(cells, held)| cells.iter().map(|cell| held.put(*cell)))
        .filter(is_near)
        .collect();
    let is_clear = |by: &f32| {
        let mut near = near.iter();
        !near.any(|at| is_cut(*at + way * *by, half, begins))
    };
    let mut ways = (0..=(MOST / STEP) as usize).map(|n| n as f32 * STEP);
    ways.find(is_clear).unwrap_or(MOST)
}
