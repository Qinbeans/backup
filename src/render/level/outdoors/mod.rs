//! What is not made of straight blocks: the ground with its slopes, trees, fences and rocks.
//! It is drawn from the same blocks that stop bodies and shots, and stays within about a
//! third of a metre of them. Shots and sight are stopped by trees exactly as they are drawn.

mod around;
mod beyond;
mod faces;
mod fences;
mod ground;
#[cfg(test)]
mod holes;
pub(super) mod land;
mod sky;
mod tracks;
mod trees;

use backup_sim::level::{BLOCK_SIZE, Level};

use super::meshes::Meshes;
use super::{Lights, chunk_of, is_large};
pub(super) use around::around;
pub(super) use beyond::beyond;
use faces::Faces;
pub use ground::{lift, lift_by, lifts, sheet};
pub use sky::Sky;

/// Add all of it that is in one chunk, from the ground to the sky. `x` and `z` are its lowest. The
/// ground of a large level is not a part of it.
pub(super) fn add(meshes: &mut Meshes, level: &Level, lights: &Lights, [x, z]: [i32; 2]) {
    let mut faces = Faces { lights, meshes };
    let [wide, high, long] = level.size();
    let [along_x, _, along_z] = chunk_of(level);
    for z in z..(z + along_z).min(long) {
        for x in x..(x + along_x).min(wide) {
            if is_large(level) {
                continue;
            }
            for y in 0..high {
                ground::add(&mut faces, level, [x, y, z]);
                fences::add(&mut faces, level, [x, y, z]);
            }
        }
    }
    let mine = |n: i32, from: i32, long: i32| (from..from + long).contains(&n);
    for piece in &level.tracks {
        let [x_at, z_at] = [piece[0].x, piece[0].z].map(|n| (n / BLOCK_SIZE).floor() as i32);
        if mine(x_at, x, along_x) && mine(z_at, z, along_z) {
            tracks::add(&mut faces, level, *piece);
        }
    }
    for tree in &level.trees {
        if mine(tree.foot[0], x, along_x) && mine(tree.foot[2], z, along_z) {
            trees::add(&mut faces, tree);
        }
    }
}

#[cfg(test)]
mod tests {
    use backup_sim::level::rooms::forest;
    use backup_sim::level::{BLOCK_SIZE, Block};
    use backup_sim::utils::vec3::Vec3;

    use super::super::{CHUNK, Material};
    use super::*;
    use crate::content::pack::Air;

    /// What is seen is solid, and what is solid is seen, give or take a third of a metre.
    #[test]
    fn what_is_seen_is_near_what_stops_shots() {
        let level = forest(3);
        let lights = Lights::of(&level, &Air::default());
        for corner in [[80, 96], [128, 48], [144, 128]] {
            let mut meshes = Meshes::default();
            add(&mut meshes, &level, &lights, corner);
            let needles = |cell: [i32; 3]| {
                let middle = cell.map(|n| (n as f32 + 0.5) * BLOCK_SIZE);
                let middle = Vec3::new(middle[0], middle[1], middle[2]);
                let mut drawn = meshes.0.iter();
                let (_, drawn) = drawn.find(|(one, _)| *one == Material::Needles).unwrap();
                let mut corners = drawn.vertices.chunks_exact(3);
                corners.any(|at| (Vec3::new(at[0], at[1], at[2]) - middle).length() < 0.9)
            };
            let trees = level.trees.iter().filter(|tree| {
                let inside = |i: usize, low| (low..low + CHUNK).contains(&tree.foot[i]);
                inside(0, corner[0]) && inside(2, corner[1])
            });
            for (cell, block) in trees.flat_map(|tree| tree.blocks()) {
                assert!(
                    block != Block::Needles || needles(cell),
                    "{cell:?} is not seen"
                );
            }
            for (material, arrays) in meshes.0 {
                assert!(arrays.vertices.len() / 3 < 1 << 16, "{material:?}");
                if matches!(material, Material::Water | Material::Planks) {
                    continue; // Water is seen above its bed, and rails are thin.
                }
                for at in arrays.vertices.chunks_exact(3) {
                    let at = Vec3::new(at[0], at[1], at[2]);
                    let near = [-0.36, 0.0, 0.36].map(|n| n);
                    let is_near = near.iter().any(|x| {
                        near.iter().any(|y| {
                            near.iter()
                                .any(|z| level.block_at(at + Vec3::new(*x, *y, *z)).is_solid())
                        })
                    });
                    assert!(is_near, "{material:?} at {at:?}");
                }
            }
        }
    }

    /// Whoever stands below a roof does not see the sky through it.
    #[test]
    fn a_roof_is_seen_from_below() {
        let level = forest(1);
        let lights = Lights::of(&level, &Air::default());
        let mut below = 0;
        // Around the watchtower.
        for corner in [[128, 128], [144, 128], [128, 144], [144, 144]] {
            let mut meshes = Meshes::default();
            add(&mut meshes, &level, &lights, corner);
            let boards = meshes.0.iter().find(|(one, _)| *one == Material::Planks);
            let seen = |at: Vec3| {
                boards.is_some_and(|(_, arrays)| {
                    let mut all = arrays.vertices.chunks_exact(3);
                    all.any(|v| (Vec3::new(v[0], v[1], v[2]) - at).length() < 0.01)
                })
            };
            let [from_x, from_z] = corner;
            let columns = (from_x..from_x + CHUNK)
                .flat_map(|x| (from_z..from_z + CHUNK).map(move |z| [x, z]));
            for ([x, z], y) in columns.flat_map(|at| (1..level.size()[1]).map(move |y| (at, y))) {
                let is = |y| level.block([x, y, z]);
                if is(y) == Block::Roof && is(y - 1) == Block::Air {
                    let at = [x, y, z].map(|n| n as f32 * BLOCK_SIZE);
                    assert!(seen(Vec3::new(at[0], at[1], at[2])), "{x} {y} {z}");
                    below += 1;
                }
            }
        }
        assert!(below > 50, "{below}");
    }
}
