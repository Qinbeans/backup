use anyhow::Result;
use backup_sim::health::Wound;
use backup_sim::utils::rng::Rng;
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Color, Manager, Mesh3D};

use crate::render::level::{Lights, to_color};
use crate::render::shaders::WorldShader;
use crate::render::view::vector;
use crate::render::voxel::Shade;
use crate::render::voxel::boxes;

/// The oldest go first. A shotgun sends out nine pellets at once.
const MOST: usize = 72;
const EACH: u32 = 4;
/// In metres. Larger than life, to be seen at 240 lines.
const VOXEL: f32 = 0.024;
/// Seconds until one is gone, unless it is on the floor before.
const FLIES: f32 = 0.7;
const FALLS: f32 = 9.0;
const BLOOD: Shade = [122, 14, 12];
const SCRAP: Shade = [92, 90, 86];
const SPARK: Color = Color::rgb(255, 206, 130);

/// Blood, sparks, and pieces of a machine, one after another.
const KINDS: usize = 3;
const SPARKS: usize = 1;

struct Drop {
    mesh: Mesh3D,
    at: Vec3,
    speed: Vec3,
    age: Option<f32>,
    /// Sparks light themselves.
    lit: Option<Color>,
}

/// What flies off where somebody is hit: blood, or sparks where armour is. Machines have no blood.
pub struct Splashes {
    all: Vec<Drop>,
    next: usize,
    rng: Rng,
}

impl Splashes {
    pub fn new(camera: &Camera3D, shader: &WorldShader, manager: &Manager) -> Result<Self> {
        let drop = |i| {
            let (key, shade) = match i % KINDS {
                0 => ("blood", BLOOD),
                1 => ("spark", [230, 220, 200]),
                _ => ("scrap", SCRAP),
            };
            let mesh = boxes::closed(&[([0; 3], [1; 3], shade)], VOXEL).upload()?;
            let mesh = Mesh3D::new(
                manager,
                &format!("{key} {i}"),
                key,
                mesh,
                vector(Vec3::ZERO),
            );
            mesh.set_shader(&shader.shader);
            mesh.set_active(false);
            camera.add(&mesh);
            Ok(Drop {
                mesh,
                at: Vec3::ZERO,
                speed: Vec3::ZERO,
                age: None,
                lit: None,
            })
        };
        Ok(Self {
            all: (0..MOST).map(drop).collect::<Result<_>>()?,
            next: 0,
            rng: Rng::new(0x51_1a57),
        })
    }

    /// Somebody was hit at `at`, by somebody at `from`.
    pub fn add(&mut self, at: Vec3, from: Vec3, wound: &Wound, lights: &Lights, is_machine: bool) {
        let back = (from - at).normalized();
        let inside = if is_machine { 2 } else { 0 };
        let is_sparking = wound.stopped > 0 || (is_machine && wound.damage > 0);
        for (kind, flies) in [(inside, wound.damage > 0), (SPARKS, is_sparking)] {
            for _ in 0..if flies { EACH } else { 0 } {
                let mut about = |much: f32| (self.rng.below(1001) as f32 / 500.0 - 1.0) * much;
                let speed = Vec3::new(about(1.3), 1.0 + about(1.1), about(1.3));
                // The next one of the right kind.
                self.next = (self.next + 1) % MOST;
                while self.next % KINDS != kind {
                    self.next = (self.next + 1) % MOST;
                }
                let drop = &mut self.all[self.next];
                let [r, g, b] = lights.at(at, back).map(to_color);
                drop.lit = Some(if kind == SPARKS {
                    SPARK
                } else {
                    Color::rgb(r, g, b)
                });
                (drop.at, drop.speed) = (at, speed + back * 1.2);
                drop.age = Some(0.0);
            }
        }
    }

    pub fn update(&mut self, delta: f32) {
        for drop in &mut self.all {
            let age = drop.age.map(|age| age + delta);
            drop.age = age.filter(|age| *age < FLIES && drop.at.y > 0.0);
            drop.mesh.set_active(drop.age.is_some());
            drop.at += drop.speed * delta;
            drop.speed.y -= FALLS * delta;
            drop.mesh.set_position(vector(drop.at));
            if let Some(lit) = drop.lit {
                drop.mesh.set_tint(lit);
            }
        }
    }
}
