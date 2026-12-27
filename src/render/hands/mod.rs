//! What the player holds, drawn by a camera of its own on top of the world, so that a
//! gun never sticks into a wall. How each gun is held is in `content::handling`.

mod casings;
mod dot;
mod flash;
mod gun;
mod motion;

use anyhow::Result;
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Color, Manager, Vector3};

use super::level::to_color;
use super::shaders::{Look, WorldShader};
pub use gun::Fitted;
use gun::{Gun, Pose};
pub use motion::Motion;

/// At the hip and at the eye.
const FIELD_OF_VIEW: [f32; 2] = [50.0, 38.0];
/// Metres walked to one full swing, two steps long.
const SWING: f32 = 3.0;
/// How much of the swing is left while aiming.
const SWING_AIMED: f32 = 0.08;
/// How far down a gun is put away, in metres.
const AWAY: f32 = 0.30;

/// What there is to show at a moment.
#[derive(Clone, Copy, Debug)]
pub struct Holding {
    /// Which of the two weapons is out.
    pub out: usize,
    /// How far it has been taken out, and how far it is up to the eye, from 0 to 1.
    pub raised: f32,
    pub aimed: f32,
    /// Metres walked in all, and how much the steps swing the gun, from 0 to 1.
    pub walked: f32,
    pub swing: f32,
    /// How much of a shot's jump is left, from 1 to 0, and how many degrees above the middle
    /// of the view the gun still points.
    pub thrown: f32,
    pub above: f32,
    /// How far the gun is held up to be worked on, from 0 to 1.
    pub working: f32,
    /// How much is left of something snapping into place, from 1 to 0.
    pub nudged: f32,
    pub motion: Motion,
    /// The number of the shot that still flashes.
    pub flash: Option<u32>,
}

pub struct Hands {
    camera: Camera3D,
    /// Of their own, because sights must not wobble.
    shader: WorldShader,
    guns: [Option<Gun>; 2],
}

impl Hands {
    /// With the guns in these folders of the core pack. All of it is loaded here, so that
    /// changing weapons is not held up later.
    pub fn new(
        folders: [Option<&'static str>; 2],
        fitted: Fitted,
        manager: &Manager,
    ) -> Result<Self> {
        let ahead = Vector3::new(0.0, 0.0, -1.0);
        let camera = Camera3D::new("hands", Vector3::default(), ahead);
        camera.set_clear_depth(true);
        let shader = WorldShader::new()?;
        let gun = |folder| Gun::new(folder, fitted, &camera, &shader, manager);
        let [first, second] = folders.map(|folder| folder.map(gun).transpose());
        Ok(Self {
            guns: [first?, second?],
            camera,
            shader,
        })
    }

    /// To be added to the scene after the world's camera.
    pub fn camera(&self) -> &Camera3D {
        &self.camera
    }

    /// Throw a casing out of the gun as it is held.
    pub fn eject(&mut self, holding: Holding, shot: u32) {
        let pose = pose(holding, [0.0; 3]);
        if let Some(Some(gun)) = self.guns.get_mut(holding.out) {
            gun.eject(&pose, shot);
        }
    }

    /// Let what has left the guns fly on for `delta` seconds.
    pub fn update(&mut self, delta: f32) {
        for gun in self.guns.iter_mut().flatten() {
            gun.update(delta);
        }
    }

    /// `light` is the light around the eye.
    pub fn show(&self, holding: Holding, light: [f32; 3], look: &Look, manager: &Manager) {
        let aimed = holding.aimed;
        self.shader.apply(
            &Look {
                wobble: look.wobble * (1.0 - aimed),
                ..*look
            },
            manager,
        );
        let [hip, eye] = FIELD_OF_VIEW;
        self.camera.set_fovy(hip + (eye - hip) * aimed);
        for (i, gun) in self.guns.iter().enumerate() {
            match gun {
                Some(gun) if i == holding.out => gun.show(pose(holding, light)),
                Some(gun) => gun.hide(),
                None => {}
            }
        }
    }
}

fn pose(holding: Holding, light: [f32; 3]) -> Pose {
    let Holding {
        aimed,
        thrown,
        above,
        working,
        nudged,
        motion,
        flash,
        ..
    } = holding;
    let (side, _) = (holding.walked / SWING * std::f32::consts::TAU).sin_cos();
    let swing = holding.swing * (1.0 + (SWING_AIMED - 1.0) * aimed);
    let swing = Vec3::new(side * 0.006, -(side * side) * 0.005, 0.0) * swing;
    let lowered = Vec3::new(0.0, (1.0 - holding.raised).powi(2) * AWAY, 0.0);
    Pose {
        aimed,
        moved: swing - lowered,
        thrown,
        above,
        working,
        nudged,
        motion,
        flash,
        tint: tint(light),
    }
}

/// Dark metal under coloured lamps would take on all of their colour. The shader's colours
/// are half as bright as they are drawn.
fn tint(light: [f32; 3]) -> Color {
    let grey = light.iter().sum::<f32>() / 3.0;
    let [r, g, b] = light.map(|channel| to_color((channel * 0.45 + grey * 0.55) * 0.95));
    Color::rgb(r, g, b)
}
