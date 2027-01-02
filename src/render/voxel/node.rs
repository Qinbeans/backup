//! Meshes that take the place of older ones.

use anyhow::Result;
use beam::{Manager, Mesh, Mesh3D, Vector3};

use super::boxes;

/// A node with a mesh of its own. Whatever had this name before may have looked different.
///
/// beam keeps the mesh of every name for as long as the game runs. So what is made again and
/// again needs names that come again, or more and more memory. The nodes that had them before
/// must be gone.
pub fn node(name: &str, mesh: Mesh, manager: &Manager) -> Result<Mesh3D> {
    let node = Mesh3D::new(manager, name, name, nothing()?, Vector3::default());
    node.set_mesh(manager, name, mesh)?;
    Ok(node)
}

/// A mesh too small to be seen, for where there has to be one.
pub fn nothing() -> Result<Mesh> {
    boxes::closed(&[([0; 3], [1; 3], [0; 3])], 0.001).upload()
}
