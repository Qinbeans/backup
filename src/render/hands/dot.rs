//! The light in a red dot sight. It is drawn here and not modelled, because it is no thing:
//! it hangs in front of the gun, very far away, and is only seen through the glass.

use anyhow::Result;
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Color, Manager, Mesh3D};

use super::gun::VOXEL;
use crate::render::shaders::WorldShader;
use crate::render::view::vector;
use crate::render::voxel::{Model, Shade, boxes};

/// What the glass is painted with in the model. One cannot see through voxels.
const GLASS: Shade = [200, 134, 58];
/// Half of the glass, in metres.
const HALF: [f32; 2] = [4.0 * VOXEL, 5.0 * VOXEL];
/// How large it looks: its width for each metre away.
const SIZE: f32 = 0.011;

pub struct Dot {
    light: Mesh3D,
    away: f32,
}

impl Dot {
    /// `away` is how far the glass is from the eye, in metres.
    pub fn new(
        gun: &str,
        away: f32,
        camera: &Camera3D,
        shader: &WorldShader,
        manager: &Manager,
    ) -> Result<Self> {
        let cube = [([0, 0, 0], [1, 1, 1], [255, 40, 24])];
        let mesh = boxes::around(&cube, SIZE * away, [0.5; 3]).upload()?;
        let name = format!("dot on {gun}");
        let light = Mesh3D::new(manager, &name, &name, mesh, vector(Vec3::ZERO));
        light.set_shader(&shader.shader);
        light.set_tint(Color::rgb(255, 255, 255));
        light.set_active(false);
        camera.add(&light);
        Ok(Self { light, away })
    }

    pub fn away(&self) -> f32 {
        self.away
    }

    /// `off` is how far the glass is from its place before the eye, and `up` how many
    /// degrees the gun points above the middle of the view. The light is where it points.
    pub fn show(&self, off: Vec3, up: f32) {
        let above = (self.away - off.z).max(0.05) * up.to_radians().tan();
        let seen = off.x.abs() < HALF[0] && (above - off.y).abs() < HALF[1];
        self.light.set_active(seen);
        let away = (self.away - off.z).max(0.05);
        self.light
            .set_position(vector(Vec3::new(0.0, above, -away)));
    }

    pub fn hide(&self) {
        self.light.set_active(false);
    }
}

pub fn without_glass(model: &Model) -> Model {
    model.without(GLASS)
}
