//! The picture of the region, which hangs on the wall beside the lockers.

use anyhow::{Context, Result};
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Color, Mesh3D};

use super::FIELD_OF_VIEW;
use crate::config::paths;
use crate::menus::region::SIZE;
use crate::render::view::vector;
use crate::render::voxel::MeshArrays;
use crate::stage::Stage;

const NAME: &str = "region";
/// Its middle, just off the wall, and how high it is, in metres.
const MIDDLE: Vec3 = Vec3::new(3.62, 4.4, 11.97);
const HIGH: f32 = 0.9;
/// Where the eye is so that it fills the picture from the top to the bottom: this is half of
/// it over the tangent of half the field of view.
pub const BEFORE: Vec3 = Vec3::new(MIDDLE.x, MIDDLE.y, MIDDLE.z - HIGH / 2.0 / 0.520_567);
/// Columns and rows of the pieces it is made of, or its texture would swim too far.
const PIECES: (u16, u16) = (16, 8);
/// How bright it is from afar, where 128 is as it is painted, and by how much more before it.
const AFAR: f32 = 70.0;
const NEAR: f32 = 58.0;

fn arrays() -> MeshArrays {
    let mut arrays = MeshArrays::default();
    let (wide, high) = PIECES;
    for (x, y) in (0..=high).flat_map(|y| (0..=wide).map(move |x| (x, y))) {
        let (u, v) = (
            f32::from(x) / f32::from(wide),
            f32::from(y) / f32::from(high),
        );
        // It faces -z, so its left is at +x.
        let across = (0.5 - u) * HIGH * SIZE.0 / SIZE.1;
        arrays.vertices.extend([across, (0.5 - v) * HIGH, 0.0]);
        arrays.texcoords.extend([u, v]);
        arrays.colors.extend([255; 4]);
    }
    for (x, y) in (0..high).flat_map(|y| (0..wide).map(move |x| (x, y))) {
        let a = y * (wide + 1) + x;
        let below = a + wide + 1;
        arrays
            .indices
            .extend([a, below, a + 1, a + 1, below, below + 1]);
    }
    arrays
}

pub fn add(camera: &Camera3D, stage: &Stage) -> Result<Mesh3D> {
    debug_assert!(((FIELD_OF_VIEW / 2.0).to_radians().tan() - 0.520_567).abs() < 1e-4);
    let manager = &stage.manager;
    if !manager.has_asset(NAME) {
        let path = paths::core_pack()?.join("maps/region.png");
        let texture = beam::load_texture(&path.to_string_lossy())
            .with_context(|| format!("could not load the picture {}", path.display()))?;
        manager.set_asset(NAME, texture)?;
    }
    let node = Mesh3D::new(manager, NAME, NAME, arrays().upload()?, vector(MIDDLE));
    node.set_texture(manager, NAME)?;
    node.set_shader(&stage.shader.shader);
    camera.add(&node);
    Ok(node)
}

/// Light it for somebody whose eye is there: whoever stands before it sees it well.
pub fn light(map: &Mesh3D, eye: Vec3) {
    let near = (1.6 - (eye - BEFORE).length()).clamp(0.0, 1.0);
    let bright = (AFAR + NEAR * near) as u8;
    // From afar in the light of the lamp.
    let blue = (AFAR * 0.6 + (NEAR + AFAR * 0.4) * near) as u8;
    map.set_tint(Color::rgb(bright, bright, blue));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_left_is_on_the_left_of_whoever_looks() {
        let arrays = arrays();
        assert_eq!(arrays.texcoords[..2], [0.0, 0.0]);
        // Looking along +z, left is +x.
        assert!(arrays.vertices[0] > 0.0 && arrays.vertices[1] > 0.0);
    }
}
