//! A level as meshes: one for each chunk and material.

mod light;
mod marks;
mod material;

use anyhow::Result;
use backup_sim::level::{BLOCK_SIZE, Cell, Level};
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Manager, Mesh3D, Vector3};

pub use light::{Lights, to_color};
pub use marks::Marks;
use material::Material;

use super::shaders::WorldShader;
use super::textures;
use super::voxel::{MeshArrays, Tile, mesh};

/// The edge of a chunk, in blocks. Even a checkerboard of this size, 2,048 blocks with
/// all six sides showing, fits in one mesh.
const CHUNK: i32 = 16;

/// Add the whole level to `camera`.
///
/// `name` tells its meshes from those of other levels: beam keeps them, and takes a name it
/// knows for the same mesh.
pub fn show(
    name: &str,
    level: &Level,
    lights: &Lights,
    camera: &Camera3D,
    shader: &WorldShader,
    manager: &Manager,
) -> Result<()> {
    for material in Material::ALL {
        textures::load(manager, material.texture())?;
    }
    for corner in chunks(level.size()) {
        for (material, arrays) in chunk(level, lights, corner) {
            // Not after the texture, which two materials may share: beam would take the
            // second mesh of a name for the first, and draw that twice.
            let name = format!("{name} {material:?}{corner:?}");
            // The corners are already where they belong in the world. Moving the node
            // instead would round differently in each chunk, and open cracks between.
            let node = Mesh3D::new(manager, &name, &name, arrays.upload()?, Vector3::default());
            node.set_texture(manager, material.texture())?;
            node.set_shader(&shader.shader);
            camera.add(&node);
        }
    }
    Ok(())
}

fn chunks(size: Cell) -> impl Iterator<Item = Cell> {
    let steps = move |axis: usize| (0..size[axis]).step_by(CHUNK as usize);
    steps(0).flat_map(move |x| steps(1).flat_map(move |y| steps(2).map(move |z| [x, y, z])))
}

fn chunk(level: &Level, lights: &Lights, low: Cell) -> Vec<(Material, MeshArrays)> {
    let high = std::array::from_fn(|axis| (low[axis] + CHUNK).min(level.size()[axis]));
    let tiles = mesh(low, high, |cell| Material::of(level.block(cell)));
    let mut meshes = Vec::new();
    for material in Material::ALL {
        let mut arrays = MeshArrays::default();
        for tile in tiles.iter().filter(|tile| tile.material == material) {
            push(&mut arrays, tile, lights);
        }
        if !arrays.indices.is_empty() {
            meshes.push((material, arrays));
        }
    }
    meshes
}

fn push(arrays: &mut MeshArrays, tile: &Tile<Material>, lights: &Lights) {
    let normal = tile.normal.map(|n| n as f32);
    let corners = tile
        .corners
        .map(|corner| corner.map(|n| n as f32 * BLOCK_SIZE));
    let colors = std::array::from_fn(|i| {
        if let Some(glow) = tile.material.glow() {
            return glow;
        }
        let [x, y, z] = corners[i];
        let [nx, ny, nz] = normal;
        let light = lights.at(Vec3::new(x, y, z), Vec3::new(nx, ny, nz));
        let open = [0.45, 0.65, 0.85, 1.0][usize::from(tile.openness[i])];
        light.map(|channel| to_color(channel * open))
    });
    let uv = corners.map(|corner| tile.material.texcoord(corner, tile.normal));
    arrays.push(tile, corners, uv, colors);
}

#[cfg(test)]
mod tests {
    use backup_sim::level::Block;
    use backup_sim::level::rooms::test_room;

    use super::*;
    use crate::content::pack::Air;

    #[test]
    fn chunks_hold_every_tile_once() {
        let level = test_room(1);
        let whole = mesh([0; 3], level.size(), |c| Material::of(level.block(c)));
        let lights = Lights::of(&level, &Air::default());
        let parts: usize = chunks(level.size())
            .flat_map(|corner| chunk(&level, &lights, corner))
            .map(|(_, arrays)| arrays.indices.len() / 6)
            .sum();
        assert_eq!(parts, whole.len());
    }

    #[test]
    fn the_worst_chunk_fits_in_a_mesh() {
        let mut level = Level::filled([CHUNK; 3], Block::Air);
        for x in 0..CHUNK {
            for y in 0..CHUNK {
                for z in (0..CHUNK).filter(|z| (x + y + z) % 2 == 0) {
                    level.set([x, y, z], Block::Crate);
                }
            }
        }
        let meshes = chunk(&level, &Lights::of(&level, &Air::default()), [0; 3]);
        assert!(meshes[0].1.vertices.len() / 3 > 40_000);
    }
}
