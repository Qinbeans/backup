//! What the player holds, drawn by a camera of its own on top of the world, so that a
//! gun never sticks into a wall. How each gun is held is in `content::handling`.

mod dot;
mod gun;

use anyhow::Result;
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Color, Manager, Vector3};

use super::level::to_color;
use super::shaders::{Look, WorldShader};
use gun::{Gun, Pose};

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
        red_dot: bool,
        manager: &Manager,
    ) -> Result<Self> {
        let ahead = Vector3::new(0.0, 0.0, -1.0);
        let camera = Camera3D::new("hands", Vector3::default(), ahead);
        camera.set_clear_depth(true);
        let shader = WorldShader::new()?;
        let gun = |folder| Gun::new(folder, red_dot, &camera, &shader, manager);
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

    /// `light` is the light around the eye.
    pub fn show(&self, holding: Holding, light: [f32; 3], look: &Look, manager: &Manager) {
        let Holding {
            out,
            raised,
            aimed,
            walked,
            swing,
        } = holding;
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
            let Some(gun) = gun else { continue };
            if i != out {
                gun.hide();
                continue;
            }
            let (side, _) = (walked / SWING * std::f32::consts::TAU).sin_cos();
            let swing = swing * (1.0 + (SWING_AIMED - 1.0) * aimed);
            let swing = Vec3::new(side * 0.006, -(side * side) * 0.005, 0.0) * swing;
            let lowered = Vec3::new(0.0, (1.0 - raised).powi(2) * AWAY, 0.0);
            gun.show(Pose {
                aimed,
                moved: swing - lowered,
                tint: tint(light),
            });
        }
    }
}

/// Dark metal under coloured lamps would take on all of their colour. The shader's colours
/// are half as bright as they are drawn.
fn tint(light: [f32; 3]) -> Color {
    let grey = light.iter().sum::<f32>() / 3.0;
    let [r, g, b] = light.map(|channel| to_color((channel * 0.45 + grey * 0.55) * 0.95));
    Color::rgb(r, g, b)
}
