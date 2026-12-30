//! The player's own figure, seen closely.

use anyhow::Result;
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Color, Mesh3D, Scene, Vector3};

use super::boxes::Area;
use super::turning::Turning;
use crate::content::outfit::Outfit;
use crate::logging::events;
use crate::render::body::{Body, Dress, POSES, swinging};
use crate::render::shaders::CloseShader;
use crate::render::voxel::{self, MeshArrays};
use crate::stage::Stage;
use crate::utils::rotation::Rotation;

/// How large the figure is, so that all of it is seen from 1 m away: this much of life.
const SCALE: f32 = 0.25;
/// From the middle of the figure down to its feet, and up to where one looks to see its head, in
/// metres.
const FEET: f32 = 0.232;
pub const HEAD: f32 = 0.172;
/// How long its clips take, in seconds.
const BREATH: f32 = 3.2;

pub struct Portrait {
    name: String,
    camera: Camera3D,
    shader: CloseShader,
    /// What the body has on, and that itself. There is none if something in the pack is broken.
    worn: Option<Outfit>,
    body: Option<Body>,
    stage: Stage,
}

impl Portrait {
    /// `name` tells it from others. On an old computer it is `glass`, from 0, not at all, to 1,
    /// only in the green of that.
    pub fn new(name: &str, scene: &Scene, stage: &Stage, glass: f32) -> Result<Self> {
        let ahead = Vector3::new(0.0, 0.0, -1.0);
        let camera = Camera3D::new(name, Vector3::default(), ahead);
        camera.set_clear_depth(true);
        camera.set_active(false);
        scene.add(&camera);
        let shader = CloseShader::new()?;
        shader.behind_glass(glass);
        Ok(Self {
            name: name.into(),
            camera,
            shader,
            worn: None,
            body: None,
            stage: stage.clone(),
        })
    }

    pub fn clear(&self) {
        self.camera.set_active(false);
    }

    fn wear(&mut self, outfit: &Outfit) -> Result<()> {
        if self.worn.as_ref() == Some(outfit) {
            return Ok(());
        }
        self.worn = Some(outfit.clone());
        // Before the new ones come, as they have the same names.
        let mut held = None;
        if let Some(mut body) = self.body.take() {
            held = body.hand_over(outfit.gun.as_ref());
            for mesh in body.meshes() {
                self.camera.remove(mesh);
            }
        }
        let add = |key: String, arrays: &MeshArrays| -> Result<Mesh3D> {
            let node = voxel::node(&key, arrays.upload()?, &self.stage.manager)?;
            node.set_shader(&self.shader.shader);
            self.camera.add(&node);
            Ok(node)
        };
        let dress = Dress::of(outfit, &self.name, SCALE)?;
        self.body = Some(Body::new(dress, held, &add)?);
        Ok(())
    }

    /// Show the figure in this area of a picture this wide. `time` is in seconds.
    pub fn show(&mut self, outfit: &Outfit, turning: &Turning, area: Area, width: f32, time: f32) {
        self.clear();
        if let Err(error) = self.wear(outfit) {
            tracing::warn!(
                event = events::DETAILS_MISSING,
                error = format!("{error:#}")
            );
        }
        let Some(body) = &self.body else { return };
        let seconds = (time % BREATH * POSES).floor() / POSES;
        let mut moved = body.moved(outfit.clip(), seconds);
        let held = swinging::ready(0.0);
        // Only what is not a gun is held like that.
        let grasped = body.swing(&mut moved, &held, 1.0);
        outfit.turn_goggles(&body.shape, &mut moved, false);
        let feet = Vec3::new(0.0, -FEET, 0.0);
        let stance = body.stance(&moved, feet, Rotation::NONE).with_haft(grasped);
        body.show(&stance, &|_, _| Color::rgb(255, 255, 255), &|_| true);
        turning.aim(&self.camera, &self.shader, area, width);
        self.camera.set_active(true);
    }
}
