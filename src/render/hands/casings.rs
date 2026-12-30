//! Empty casings, thrown out of the gun and past the eye.

use anyhow::Result;
use backup_sim::utils::rng::Rng;
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Color, Manager, Mesh3D};

use super::plan::VOXEL;
use crate::render::shaders::WorldShader;
use crate::render::view::vector;
use crate::render::voxel::Shade;
use crate::render::voxel::boxes::{self, Part};
use crate::utils::rotation::Rotation;

const BRASS: Shade = [214, 164, 70];
const MOUTH: Shade = [70, 48, 24];
/// Lying across the view, as it leaves the gun: 9 mm across and 19 long.
const CASING: [Part; 3] = [
    ([-4, -2, -1], [4, 2, 1], BRASS),
    ([-4, -1, -2], [4, 1, 2], BRASS),
    ([3, -1, -1], [4, 1, 2], MOUTH),
];

const RED: Shade = [168, 44, 30];
/// 20 mm across and 65 long, with its brass to the right.
pub const SHELL: [Part; 4] = [
    ([-13, -4, -3], [6, 4, 3], RED),
    ([-13, -3, -4], [6, 3, 4], RED),
    ([6, -4, -3], [12, 4, 3], BRASS),
    ([6, -3, -4], [12, 3, 4], BRASS),
];

/// A round for a launcher: 40 mm across and 100 long.
pub const BIG: [Part; 6] = [
    ([-22, -6, -4], [-12, 6, 4], BRASS),
    ([-22, -4, -6], [-12, 4, 6], BRASS),
    ([-12, -8, -6], [2, 8, 6], GOLD),
    ([-12, -6, -8], [2, 6, 8], GOLD),
    ([2, -8, -6], [18, 8, 6], ALLOY),
    ([2, -6, -8], [18, 6, 8], ALLOY),
];
const GOLD: Shade = [150, 118, 44];
const ALLOY: Shade = [150, 152, 150];

/// As many as can be in the air at a time: an automatic throws out fifteen in a second.
const MOST: usize = 14;
/// Seconds until it is out of sight.
const FLIES: f32 = 0.9;
/// In metres a second: to the right, up, and towards the eye.
const THROWN: Vec3 = Vec3::new(0.75, 1.05, 0.12);
/// Stronger than it is, because it is so near.
const FALLS: f32 = 5.0;
/// Turns in a second, held at 12 poses as everything animated is.
const SPINS: f32 = 3.0;
const POSES: f32 = 12.0;

struct Casing {
    mesh: Mesh3D,
    /// Seconds since it was thrown, if it is in the air.
    age: Option<f32>,
    at: Vec3,
    speed: Vec3,
    /// How it was turned to begin with, in degrees.
    turned: f32,
}

pub struct Casings {
    all: Vec<Casing>,
    next: usize,
}

impl Casings {
    pub fn new(
        gun: &str,
        shells: bool,
        camera: &Camera3D,
        shader: &WorldShader,
        manager: &Manager,
    ) -> Result<Self> {
        let (parts, key) = match shells {
            true => (&SHELL[..], "shell"),
            false => (&CASING[..], "casing"),
        };
        let casing = |i| {
            let mesh = boxes::closed(parts, VOXEL).upload()?;
            let name = format!("casing {i} of {gun}");
            let mesh = Mesh3D::new(manager, &name, key, mesh, vector(Vec3::ZERO));
            mesh.set_shader(&shader.shader);
            mesh.set_active(false);
            camera.add(&mesh);
            Ok(Casing {
                mesh,
                age: None,
                at: Vec3::ZERO,
                speed: Vec3::ZERO,
                turned: 0.0,
            })
        };
        Ok(Self {
            all: (0..MOST).map(casing).collect::<Result<_>>()?,
            next: 0,
        })
    }

    pub fn nodes(&self) -> impl Iterator<Item = &Mesh3D> {
        self.all.iter().map(|casing| &casing.mesh)
    }

    /// Every shot throws its own a little differently.
    pub fn throw(&mut self, from: Vec3, shot: u32) {
        let mut rng = Rng::new(shot.into());
        let mut about = |much: f32| (rng.below(1001) as f32 / 500.0 - 1.0) * much;
        let casing = &mut self.all[self.next];
        self.next = (self.next + 1) % MOST;
        casing.age = Some(0.0);
        casing.at = from;
        casing.speed = THROWN + Vec3::new(about(0.12), about(0.15), about(0.08));
        casing.turned = about(40.0);
    }

    pub fn update(&mut self, delta: f32) {
        for casing in &mut self.all {
            let Some(age) = &mut casing.age else { continue };
            *age += delta;
            casing.at += casing.speed * delta;
            casing.speed.y -= FALLS * delta;
            if *age > FLIES {
                casing.age = None;
            }
        }
    }

    pub fn show(&self, tint: Color) {
        for casing in &self.all {
            casing.mesh.set_active(casing.age.is_some());
            let Some(age) = casing.age else { continue };
            let spun = (age * POSES).floor() / POSES * SPINS * 360.0;
            let turn =
                Rotation::about(2, casing.turned - spun).then(Rotation::about(1, spun * 0.4));
            let [x, y, z] = turn.euler();
            casing.mesh.set_position(vector(casing.at));
            casing.mesh.set_euler(x, y, z);
            casing.mesh.set_tint(tint);
        }
    }

    pub fn hide(&self) {
        for casing in &self.all {
            casing.mesh.set_active(false);
        }
    }
}
