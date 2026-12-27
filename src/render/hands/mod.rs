//! What the player holds, drawn by a camera of its own on top of the world, so that a
//! gun never sticks into a wall.

mod pistol;

use anyhow::Result;
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Color, Manager, Mesh3D, Vector3};

use super::level::{Lights, to_color};
use super::shaders::WorldShader;
use super::textures;
use super::view::vector;

/// Where the gun is held, seen from the eye, in metres.
const HELD: Vec3 = Vec3::new(0.085, -0.085, -0.30);
const FIELD_OF_VIEW: f32 = 50.0;
/// Metres walked to one full swing, two steps long.
const SWING: f32 = 3.0;

pub struct Hands {
    camera: Camera3D,
    gun: Mesh3D,
}

impl Hands {
    pub fn new(shader: &WorldShader, manager: &Manager) -> Result<Self> {
        textures::load(manager, pistol::TEXTURE)?;
        let mesh = pistol::arrays().upload()?;
        let gun = Mesh3D::new(manager, "gun", "gun", mesh, vector(HELD));
        gun.set_texture(manager, pistol::TEXTURE)?;
        gun.set_shader(&shader.shader);
        let ahead = Vector3::new(0.0, 0.0, -1.0);
        let camera = Camera3D::new("hands", Vector3::default(), ahead);
        camera.set_fovy(FIELD_OF_VIEW);
        camera.set_clear_depth(true);
        camera.add(&gun);
        Ok(Self { camera, gun })
    }

    /// To be added to the scene after the world's camera.
    pub fn camera(&self) -> &Camera3D {
        &self.camera
    }

    /// Swing with the steps, and take on the light around the eye. `speed` is a share of
    /// walking speed.
    pub fn update(&self, eye: Vec3, walked: f32, speed: f32, lights: &Lights) {
        let (side, _) = (walked / SWING * std::f32::consts::TAU).sin_cos();
        let swing = Vec3::new(side * 0.006, -(side * side) * 0.005, 0.0) * speed;
        self.gun.set_position(vector(HELD + swing));
        let light = lights.at(eye, Vec3::new(0.0, 1.0, 0.0));
        // A little more than there is, or the gun is a black shape in dark corners.
        let [r, g, b] = light.map(|channel| to_color(channel * 1.4));
        self.gun.set_tint(Color::rgb(r, g, b));
    }
}
