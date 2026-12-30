//! Rails on the ground. They are drawn on it wherever it goes up or down, and not as blocks: those are
//! wider than a sleeper is long, and would cut through a slope.

use backup_sim::level::Level;
use backup_sim::utils::vec3::Vec3;

use super::super::Material;
use super::faces::{Faces, Lit};
use super::lift;

/// Half as long and half as wide as a sleeper is, and how far it stands out of the ground, in metres.
const SLEEPER: [f32; 3] = [0.55, 0.1, 0.06];
/// How far a rail is from the middle, half as wide as it is, and how high it ends.
const RAIL: [f32; 3] = [0.36, 0.03, 0.14];
/// How far all of it goes on below the ground, as that is not even.
const BELOW: f32 = 0.1;

pub fn add(faces: &mut Faces, level: &Level, piece: [Vec3; 2]) {
    let up = |high: f32| Vec3::new(0.0, high, 0.0);
    let [from, to] = piece.map(|at| at + up(lift(level, at)));
    let along = to - from;
    let flat = Vec3::new(along.x, 0.0, along.z).normalized();
    let aside = Vec3::new(-flat.z, 0.0, flat.x);
    let [long, wide, high] = SLEEPER;
    let ends = [aside * -long, aside * long].map(|end| from + end + up(high));
    bar(faces, Material::Planks, ends, wide, high + BELOW);
    let [off, wide, high] = RAIL;
    for side in [-off, off] {
        let ends = [from, to].map(|end| end + aside * side + up(high));
        bar(faces, Material::Rust, ends, wide, high + BELOW);
    }
}

/// A bar whose top goes from one place to another, without what is below it.
fn bar(faces: &mut Faces, material: Material, [from, to]: [Vec3; 2], half: f32, deep: f32) {
    let along = to - from;
    let long = along.length();
    let flat = Vec3::new(along.x, 0.0, along.z).normalized();
    let aside = Vec3::new(-flat.z, 0.0, flat.x);
    let up = Vec3::new(0.0, 1.0, 0.0);
    let wide = half * 2.0;
    let mut face = |corners: [Vec3; 4], [u, v]: [f32; 2], out: Vec3| {
        let uv = [[0.0, 0.0], [0.0, v], [u, v], [u, 0.0]];
        faces.quad(material, corners, Some(uv), out, Lit::Shadowed);
    };
    let [a, b] = [aside * -half, aside * half];
    face([from + a, to + a, to + b, from + b], [wide, long], up);
    let down = up * -deep;
    for side in [a, b] {
        let [one, two] = [from + side, to + side];
        face([one, two, two + down, one + down], [deep, long], side);
    }
    for (end, out) in [(from, flat * -1.0), (to, flat)] {
        face(
            [end + a, end + b, end + b + down, end + a + down],
            [deep, wide],
            out,
        );
    }
}
