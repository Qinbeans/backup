//! From voxels to meshes.

mod arrays;
pub mod boxes;
mod mesher;
mod model;
#[cfg(feature = "window")]
mod node;
mod shaded;

pub use arrays::{Corner, MeshArrays, NO_SKY};
pub use mesher::{Tile, mesh};
pub use model::{Fit, Model};
#[cfg(feature = "window")]
pub use node::{node, nothing};
pub use shaded::{Shade, shaded};

/// The edge of a voxel, in metres: the scale of all guns.
pub const VOXEL: f32 = 0.0025;
