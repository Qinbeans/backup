//! What torches and lasers on the player's gun do to the room.

use anyhow::Result;
use backup_sim::raid::Raid;
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Color, Manager, Mesh3D};

use super::hands::Beam;
use super::shaders::{Look, WorldShader};
use super::view::{Head, vector};
use super::voxel::boxes;
use crate::content::pack::Shine;

/// How bright a torch is, where 1.0 is as bright as things are painted.
const BRIGHT: f32 = 2.6;
/// A laser is set so that its dot is where the gun shoots at this many metres.
const SET_TO: f32 = 8.0;
/// The width of its dot, and by how much more it is with each metre, so that it
/// always has a few pixels.
const DOT: f32 = 0.008;
const WIDER: f32 = 0.015;

pub struct Beams {
    dot: Mesh3D,
    /// Of its own, as no torch and no fog changes the dot.
    shader: WorldShader,
}

impl Beams {
    pub fn new(camera: &Camera3D, manager: &Manager) -> Result<Self> {
        let shader = WorldShader::new()?;
        let name = "the dot of a laser";
        let cube = [([0, 0, 0], [1, 1, 1], [255; 3])];
        let mesh = boxes::around(&cube, 1.0, [0.5; 3]).upload()?;
        let dot = Mesh3D::new(manager, name, name, mesh, vector(Vec3::ZERO));
        dot.set_shader(&shader.shader);
        dot.set_active(false);
        camera.add(&dot);
        Ok(Self { dot, shader })
    }

    /// Show those that are on.
    pub fn show(
        &self,
        beams: &[Beam],
        head: Head,
        raid: &Raid,
        look: &Look,
        shader: &WorldShader,
        manager: &Manager,
    ) {
        let of = |kind| beams.iter().find(|beam| beam.shines.kind == kind);
        match of(Shine::Torch) {
            Some(torch) => {
                let light = torch.shines.light;
                let light = light.map(|channel| f32::from(channel) / 255.0 * BRIGHT);
                let at = head.eye + head.turn(torch.at);
                shader.torch(at, head.turn(torch.ahead), light);
            }
            None => shader.torch(Vec3::ZERO, Vec3::ZERO, [0.0; 3]),
        }
        let laser = of(Shine::Laser);
        self.dot.set_active(laser.is_some());
        let Some(laser) = laser else { return };
        let look = Look {
            fog_range: [1000.0, 2000.0],
            mist: [0.0; 3],
            ..*look
        };
        self.shader.apply(&look, manager);
        let (from, way) = aimed(laser, head);
        let met = raid.first_met(from, way);
        let away = (met - head.eye).length();
        let size = DOT + WIDER * away;
        // Out of the wall that it is on.
        self.dot
            .set_position(vector(met - way * (size * 0.5 + 0.03)));
        self.dot.set_scale(vector(Vec3::new(size, size, size)));
        let [r, g, b] = laser.shines.light;
        self.dot.set_tint(Color::rgb(r, g, b));
    }
}

/// Where a laser starts, and its direction.
fn aimed(laser: &Beam, head: Head) -> (Vec3, Vec3) {
    // Inside a wall that the gun is held into there is nothing to meet.
    let at = Vec3::new(laser.at.x, laser.at.y, laser.at.z.max(-0.25));
    let to = laser.ahead * SET_TO - at;
    (head.eye + head.turn(at), head.turn(to.normalized()))
}
