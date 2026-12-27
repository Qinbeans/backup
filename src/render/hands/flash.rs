//! The fire at the muzzle.

use anyhow::Result;
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Color, Manager, Mesh3D};

use crate::render::shaders::WorldShader;
use crate::render::view::vector;
use crate::render::voxel::Shade;
use crate::render::voxel::boxes::{self, Part};
use crate::utils::rotation::Rotation;

/// In the player's own hands.
pub const NEAR: f32 = 0.006;
const WHITE: Shade = [255, 250, 214];
const YELLOW: Shade = [255, 196, 84];
const ORANGE: Shade = [236, 112, 32];

/// A star with a tongue ahead, which is -z here.
const FIRE: [Part; 6] = [
    ([-5, -1, 0], [5, 1, 2], ORANGE),
    ([-1, -5, 0], [1, 5, 2], ORANGE),
    ([-3, -3, 0], [3, 3, 3], YELLOW),
    ([-2, -2, -5], [2, 2, 0], YELLOW),
    ([-1, -1, -9], [1, 1, -5], ORANGE),
    ([-2, -2, 1], [2, 2, 4], WHITE),
];

pub struct Flash(Mesh3D);

impl Flash {
    pub fn new(
        gun: &str,
        voxel: f32,
        camera: &Camera3D,
        shader: &WorldShader,
        manager: &Manager,
    ) -> Result<Self> {
        let mesh = boxes::closed(&FIRE, voxel).upload()?;
        let name = format!("flash on {gun}");
        let fire = Mesh3D::new(manager, &name, &name, mesh, vector(Vec3::ZERO));
        fire.set_shader(&shader.shader);
        fire.set_tint(Color::rgb(255, 255, 255));
        fire.set_active(false);
        camera.add(&fire);
        Ok(Self(fire))
    }

    pub fn node(&self) -> &Mesh3D {
        &self.0
    }

    /// `turned` is how the gun is held. No two shots in a row look the same.
    pub fn show(&self, shot: Option<u32>, muzzle: Vec3, turned: Rotation) {
        self.0.set_active(shot.is_some());
        let around = shot.unwrap_or(0).wrapping_mul(37) % 90;
        let turn = Rotation::about(2, around as f32).then(turned);
        let [x, y, z] = turn.euler();
        self.0.set_position(vector(muzzle));
        self.0.set_euler(x, y, z);
    }

    pub fn hide(&self) {
        self.0.set_active(false);
    }
}
