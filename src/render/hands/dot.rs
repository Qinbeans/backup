//! The light in a red dot sight. It is drawn here and not modelled, because it is no thing:
//! it hangs in front of the gun, very far away, and is only seen through the glass.

use anyhow::Result;
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Color, Manager, Mesh3D};

use super::plan::VOXEL;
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

    /// `glass` is where it is, and `ahead` where the gun points, both seen from the eye. The
    /// light is there too, but only if one sees that through the glass.
    pub fn show(&self, glass: Vec3, ahead: Vec3) {
        let away = (-glass.z).max(0.05);
        let light = ahead * (away / (-ahead.z).max(0.01));
        let seen = ahead.z < -0.5
            && (light.x - glass.x).abs() < HALF[0]
            && (light.y - glass.y).abs() < HALF[1];
        self.light.set_active(seen);
        self.light.set_position(vector(light));
    }

    pub fn hide(&self) {
        self.light.set_active(false);
    }
}

pub fn without_glass(model: &Model) -> Model {
    model.without(GLASS)
}
