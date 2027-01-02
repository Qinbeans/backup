//! The meshes of one chunk.

use backup_sim::level::Cell;

use super::Material;
use crate::render::voxel::{Corner, MeshArrays, Tile};

/// As many for each material as it takes, since each has room for so much only.
#[derive(Default)]
pub struct Meshes(pub Vec<(Material, MeshArrays)>);

impl Meshes {
    /// Add a tile with its corners at `at`. See [`MeshArrays::push`].
    pub fn push<M>(
        &mut self,
        material: Material,
        tile: &Tile<M>,
        at: [[f32; 3]; 4],
        uv: [[f32; 2]; 4],
        colors: [impl Into<Corner>; 4],
    ) -> &mut MeshArrays {
        let room = self.room(material);
        room.push(tile, at, uv, colors);
        room
    }

    /// Add a triangle. See [`MeshArrays::triangle`].
    pub fn triangle(
        &mut self,
        material: Material,
        at: [[f32; 3]; 3],
        uv: [[f32; 2]; 3],
        colors: [impl Into<Corner>; 3],
    ) {
        self.room(material).triangle(at, uv, colors);
    }

    /// Add a square, anticlockwise. See [`MeshArrays::square`].
    pub fn square(
        &mut self,
        material: Material,
        at: [[f32; 3]; 4],
        uv: [[f32; 2]; 4],
        colors: [impl Into<Corner>; 4],
    ) {
        self.room(material).square(at, uv, colors);
    }

    /// One of that material that is not full.
    fn room(&mut self, material: Material) -> &mut MeshArrays {
        let mut all = self.0.iter();
        let room = all.position(|(one, arrays)| *one == material && !arrays.is_full());
        let room = room.unwrap_or_else(|| {
            self.0.push((material, MeshArrays::default()));
            self.0.len() - 1
        });
        &mut self.0[room].1
    }

    /// The same once nothing more is added. See [`MeshArrays::joined`].
    pub fn joined(self) -> Self {
        let all = self.0.into_iter();
        Self(
            all.map(|(material, one)| (material, one.joined()))
                .collect(),
        )
    }

    /// The lowest and the highest corner of all of them, in metres.
    pub fn bounds(&self) -> [[f32; 3]; 2] {
        let mut bounds = [[f32::INFINITY; 3], [f32::NEG_INFINITY; 3]];
        for (_, arrays) in &self.0 {
            for at in arrays.vertices.chunks_exact(3) {
                for i in 0..3 {
                    bounds[0][i] = bounds[0][i].min(at[i]);
                    bounds[1][i] = bounds[1][i].max(at[i]);
                }
            }
        }
        bounds
    }
}

/// The tiles of the blocks from `low` up to `high`, given what they are made of. What is
/// behind something with holes in it is drawn too.
pub fn tiles(
    low: Cell,
    high: Cell,
    material: impl Fn(Cell) -> Option<Material>,
) -> Vec<Tile<Material>> {
    let closed = |cell| material(cell).filter(|one| !one.has_holes());
    let holed = |cell| material(cell).filter(|one| one.has_holes());
    let mut tiles = crate::render::voxel::mesh(low, high, closed);
    let mut with_holes = crate::render::voxel::mesh(low, high, holed);
    with_holes.retain(|tile| {
        let beside: Cell = std::array::from_fn(|i| tile.cell[i] + tile.normal[i]);
        closed(beside).is_none()
    });
    tiles.append(&mut with_holes);
    tiles
}
