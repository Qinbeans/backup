//! Small models out of boxes, until the voxel editor makes real ones.

use backup_sim::level::Cell;

pub use super::Shade;
use super::{MeshArrays, Tile, mesh, shaded};

/// From and up to, in voxels: x to the right, y up, and z towards the viewer.
pub type Part = (Cell, Cell, Shade);

/// What is in a cell. Later parts replace earlier ones.
pub fn at(parts: &[Part], [x, y, z]: Cell) -> Option<Shade> {
    let inside = |(low, high, _): &&Part| {
        (low[0]..high[0]).contains(&x)
            && (low[1]..high[1]).contains(&y)
            && (low[2]..high[2]).contains(&z)
    };
    parts.iter().rev().find(inside).map(|&(_, _, shade)| shade)
}

/// The mesh of a model whose voxels are `voxel` metres wide. It has no back: these stand
/// against a wall or point away, and it would be a good part of the mesh.
pub fn arrays(parts: &[Part], voxel: f32) -> MeshArrays {
    around(parts, voxel, [0.0; 3])
}

/// The same, with the origin at `centre`, in voxels.
pub fn around(parts: &[Part], voxel: f32, centre: [f32; 3]) -> MeshArrays {
    seen(parts, voxel, centre, |tile| tile.normal[2] >= 0)
}

/// The same with its back, for what can be turned any way.
pub fn closed(parts: &[Part], voxel: f32) -> MeshArrays {
    seen(parts, voxel, [0.0; 3], |_| true)
}

fn seen(
    parts: &[Part],
    voxel: f32,
    centre: [f32; 3],
    is_seen: fn(&Tile<Shade>) -> bool,
) -> MeshArrays {
    let low = std::array::from_fn(|i| parts.iter().map(|part| part.0[i]).min().unwrap_or(0));
    let high = std::array::from_fn(|i| parts.iter().map(|part| part.1[i]).max().unwrap_or(0));
    let tiles = mesh(low, high, |cell| at(parts, cell));
    shaded(tiles.into_iter().filter(is_seen), voxel, centre)
}
