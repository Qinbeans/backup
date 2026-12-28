//! Trees, drawn from the shape that also stops shots.

use std::f32::consts::TAU;

use backup_sim::level::{BLOCK_SIZE, Prism, SIDES, Shape, TIPS, Tier, Tree};

use super::super::Material;
use super::faces::{Faces, Lit};

pub fn add(faces: &mut Faces, tree: &Tree) {
    let Shape { prisms, tiers, .. } = Shape::of(tree);
    for one in &prisms {
        prism(faces, one);
    }
    let high = tree.size as f32 * BLOCK_SIZE;
    for one in &tiers {
        tier(faces, one, 0.55 + 0.45 * one.low / high);
    }
}

fn prism(faces: &mut Faces, prism: &Prism) {
    let long = prism.along.length();
    let wraps = (prism.thick[0] * 4.0).round().max(1.0);
    for i in 0..SIDES {
        let (corners, out) = prism.side(i);
        let [left, right] = [i, i + 1].map(|i| i as f32 / SIDES as f32 * wraps);
        let uv = [[left, long], [right, long], [right, 0.0], [left, 0.0]];
        // What is thinner than its block would be in its own shadow.
        let lit = Lit::Part([1.1; 3]);
        faces.quad(Material::Bark, corners, Some(uv), out, lit);
    }
    for second in [false, true].into_iter().filter(|_| prism.has_ends) {
        for i in 0..SIDES {
            let (corners, out) = prism.end(second, i);
            let ring = |i: usize| {
                let (sin, cos) = (i as f32 / SIDES as f32 * TAU).sin_cos();
                [0.5 + sin * 0.49, 0.5 + cos * 0.49]
            };
            let uv = [[0.5, 0.5], ring(i), ring(i + 1)];
            faces.triangle(Material::Stump, corners, Some(uv), out, Lit::Part([1.0; 3]));
        }
    }
}

fn tier(faces: &mut Faces, tier: &Tier, light: f32) {
    let slope = (tier.top - tier.low).max(tier.wide);
    for i in 0..TIPS * 2 {
        let [left, right] = [i, i + 1].map(|i| i as f32 / 8.0);
        let uv = [[(left + right) / 2.0, 0.0], [left, slope], [right, slope]];
        let rims = [i, i + 1].map(|i| if i % 2 == 0 { 1.15 } else { 0.7 });
        let (corners, out) = tier.above(i);
        let lit = Lit::Part([light * 0.55, light * rims[0], light * rims[1]]);
        faces.triangle(Material::Needles, corners, Some(uv), out, lit);
        // From below, it is nearly black.
        let (corners, out) = tier.below(i);
        let lit = Lit::Part([0.25, 0.5, 0.5]);
        faces.triangle(Material::Needles, corners, Some(uv), out, lit);
    }
}
