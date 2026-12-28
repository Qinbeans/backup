//! What is not made of straight blocks: the ground with its slopes, trees, fences and rocks.
//! It is drawn from the same blocks that stop bodies and shots, and stays within about a
//! third of a metre of them. Shots and sight are stopped by trees exactly as they are drawn.

mod faces;
mod fences;
mod ground;
mod sky;
mod trees;

use backup_sim::level::Level;

use super::meshes::Meshes;
use super::{CHUNK, Lights};
use faces::Faces;
pub use ground::lift;
pub use sky::Sky;

/// Add all of it that is in one chunk, from the ground to the sky. `x` and `z` are its lowest.
pub(super) fn add(meshes: &mut Meshes, level: &Level, lights: &Lights, [x, z]: [i32; 2]) {
    let mut faces = Faces { lights, meshes };
    let [wide, high, long] = level.size();
    for z in z..(z + CHUNK).min(long) {
        for x in x..(x + CHUNK).min(wide) {
            for y in 0..high {
                ground::add(&mut faces, level, [x, y, z]);
                fences::add(&mut faces, level, [x, y, z]);
            }
        }
    }
    let mine = |n: i32, from: i32| (from..from + CHUNK).contains(&n);
    for tree in &level.trees {
        if mine(tree.foot[0], x) && mine(tree.foot[2], z) {
            trees::add(&mut faces, tree);
        }
    }
}

#[cfg(test)]
mod tests {
    use backup_sim::level::rooms::woods;
    use backup_sim::level::{BLOCK_SIZE, Block};
    use backup_sim::utils::vec3::Vec3;

    use super::super::Material;
    use super::*;
    use crate::content::pack::Air;

    /// What is seen is solid, and what is solid is seen, give or take a third of a metre.
    #[test]
    fn what_is_seen_is_near_what_stops_shots() {
        let level = woods(3);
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
}
