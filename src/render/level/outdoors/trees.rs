//! Trees, as few cones and prisms as will do.

use std::f32::consts::TAU;

use backup_sim::level::{BLOCK_SIZE, Tree, TreeKind};
use backup_sim::utils::rng::Rng;
use backup_sim::utils::vec3::Vec3;

use super::super::Material;
use super::faces::{Faces, Lit};

/// Sides of a trunk, and tips around each tier of branches.
const SIDES: usize = 7;
const TIPS: usize = 8;
/// How far a trunk goes into the ground, in metres, as that may slope down beside it.
const ROOTS: f32 = 0.5;

/// The way around, from 0 to 1.
fn turn(part: f32) -> Vec3 {
    let (sin, cos) = (part * TAU).sin_cos();
    Vec3::new(sin, 0.0, cos)
}

const UP: Vec3 = Vec3::new(0.0, 1.0, 0.0);

/// What is by chance about this tree, and is the same whenever it is drawn.
fn chance(tree: &Tree) -> Rng {
    let [x, y, z] = tree.foot.map(|n| n as u64);
    Rng::new(x << 40 | y << 20 | z)
}

pub fn add(faces: &mut Faces, tree: &Tree) {
    let [x, y, z] = tree.foot.map(|n| n as f32);
    if let TreeKind::Log { along_x, thick } = tree.kind {
        let half = thick as f32 / 2.0;
        let long = tree.size as f32;
        let (from, along) = match along_x {
            true => (Vec3::new(x, y + half, z + half), Vec3::new(long, 0.0, 0.0)),
            false => (Vec3::new(x + half, y + half, z), Vec3::new(0.0, 0.0, long)),
        };
        let (from, along) = (from * BLOCK_SIZE, along * BLOCK_SIZE);
        return prism(faces, from, along, [half * BLOCK_SIZE; 2], true);
    }
    let foot = Vec3::new(x + 0.5, y, z + 0.5) * BLOCK_SIZE;
    let high = tree.size as f32 * BLOCK_SIZE;
    let mut rng = chance(tree);
    let mut any = move || rng.below(1000) as f32 / 1000.0;
    let root = foot - UP * ROOTS;
    if tree.kind == TreeKind::Post {
        return prism(faces, root, UP * (high + ROOTS), [0.25, 0.22], true);
    }
    let Some((crown, _)) = tree.crown() else {
        // Broken off, with some stumps of branches.
        let thin = if high > 1.5 { 0.13 } else { 0.25 };
        prism(faces, root, UP * (high + ROOTS), [0.27, thin], true);
        for i in 0..tree.size / 3 {
            let from = foot + UP * (1.7 + i as f32 * 0.62);
            if from.y < foot.y + high - 0.2 {
                let out = turn(any()) * (0.35 + 0.3 * any()) + UP * 0.12;
                prism(faces, from, out, [0.05, 0.02], false);
            }
        }
        return;
    };
    let from = crown as f32 * BLOCK_SIZE;
    if from > 0.0 {
        prism(faces, root, UP * (from + ROOTS + 0.6), [0.27, 0.17], false);
    }
    let tiers = ((high - from) / 0.95).round().max(2.0) as usize;
    let each = (high - from) / tiers as f32;
    for i in 0..tiers {
        let low = from + each * i as f32;
        // Each reaches into the one above it.
        let top = (low + each * 1.75).min(high + 0.1);
        let wide = (tree.reach(low / BLOCK_SIZE) + 0.35) * BLOCK_SIZE;
        let near = low / high;
        tier(faces, foot, [low, top], wide, any(), 0.55 + 0.45 * near);
    }
}

/// A trunk or a branch, `thick` at its two ends.
fn prism(faces: &mut Faces, from: Vec3, along: Vec3, thick: [f32; 2], has_ends: bool) {
    let ahead = along.normalized();
    let (a, b) = if ahead.y > 0.9 {
        (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0))
    } else {
        (Vec3::new(ahead.z, 0.0, -ahead.x).normalized(), UP)
    };
    let around = |i: usize| {
        let turn = turn(i as f32 / SIDES as f32);
        a * turn.x + b * turn.z
    };
    let long = along.length();
    let wraps = (thick[0] * 4.0).round().max(1.0);
    for i in 0..SIDES {
        let (one, two) = (around(i), around(i + 1));
        let corners = [
            from + one * thick[0],
            from + two * thick[0],
            from + along + two * thick[1],
            from + along + one * thick[1],
        ];
        let [left, right] = [i, i + 1].map(|i| i as f32 / SIDES as f32 * wraps);
        let uv = [[left, long], [right, long], [right, 0.0], [left, 0.0]];
        // What is thinner than its block would be in its own shadow.
        let lit = Lit::Part([1.1; 3]);
        faces.quad(Material::Bark, corners, Some(uv), one + two, lit);
    }
    if !has_ends {
        return;
    }
    for (end, thick, out) in [
        (from, thick[0], ahead * -1.0),
        (from + along, thick[1], ahead),
    ] {
        for i in 0..SIDES {
            let corners = [end, end + around(i) * thick, end + around(i + 1) * thick];
            let ring = |i: usize| {
                let turn = turn(i as f32 / SIDES as f32);
                [0.5 + turn.x * 0.49, 0.5 + turn.z * 0.49]
            };
            let uv = [[0.5, 0.5], ring(i), ring(i + 1)];
            faces.triangle(Material::Stump, corners, Some(uv), out, Lit::Part([1.0; 3]));
        }
    }
}

/// One tier of branches: a cone whose rim goes out and down to its tips, and in between.
fn tier(faces: &mut Faces, foot: Vec3, [low, top]: [f32; 2], wide: f32, turned: f32, light: f32) {
    let rim = |i: usize| {
        let (out, up) = if i % 2 == 0 {
            (1.0, -0.12)
        } else {
            (0.72, 0.12)
        };
        let around = (i % (TIPS * 2)) as f32 / (TIPS * 2) as f32 + turned;
        foot + turn(around) * (wide * out) + UP * (low + up)
    };
    let (peak, inner) = (foot + UP * top, foot + UP * (low + 0.3));
    let slope = (top - low).max(wide);
    for i in 0..TIPS * 2 {
        let (one, two) = (rim(i), rim(i + 1));
        let out = one + two - (foot + UP * low) * 2.0 + UP;
        let [left, right] = [i, i + 1].map(|i| i as f32 / 8.0);
        let uv = [[(left + right) / 2.0, 0.0], [left, slope], [right, slope]];
        let rims = [i, i + 1].map(|i| if i % 2 == 0 { 1.15 } else { 0.7 });
        let lit = Lit::Part([light * 0.55, light * rims[0], light * rims[1]]);
        faces.triangle(Material::Needles, [peak, one, two], Some(uv), out, lit);
        // From below, it is nearly black.
        let lit = Lit::Part([0.25, 0.5, 0.5]);
        faces.triangle(
            Material::Needles,
            [inner, one, two],
            Some(uv),
            UP * -1.0,
            lit,
        );
    }
}
