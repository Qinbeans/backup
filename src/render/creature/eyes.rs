//! Eyes that glow, of somebody whose model has the points `eye_left` and `eye_right`. No fog hides
//! them, so they are seen when the rest of the body is not. Whoever is dead has none.

use anyhow::Result;
use backup_sim::level::Level;
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Color, Manager, Mesh3D};

use crate::content::models::{Placed, Shape};
use crate::render::shaders::WorldShader;
use crate::render::view::vector;
use crate::render::voxel::boxes::{self, Part};

const POINTS: [&str; 2] = ["eye_left", "eye_right"];
const CUBE: [Part; 1] = [([-1, -1, -1], [1, 1, 1], [255; 3])];
/// How large one is, in metres.
const LARGE: f32 = 0.045;
/// How large one is at least, and how far they are apart, as parts of the height of the picture. Or
/// they would be lost between its lines from afar.
const SEEN: f32 = 0.0055;
const APART: f32 = 0.0105;
/// They are drawn no further off than this, in metres, and as large as they are seen.
const FURTHEST: f32 = 80.0;
/// From how far to the side they are seen at all, and in full: the cosines.
const ASIDE: [f32; 2] = [0.1, 0.45];
const RED: [f32; 3] = [255.0, 26.0, 16.0];
/// The shader sees by this that something shines by itself, and through the fog.
const PIERCES: u8 = 240;

pub struct Eyes {
    /// The piece that each is on, and where, in voxels of the whole.
    pub spots: [(usize, Vec3); 2],
    lights: [Mesh3D; 2],
}

impl Eyes {
    /// None if the model has none.
    pub fn new(
        who: &str,
        shape: &Shape,
        camera: &Camera3D,
        shader: &WorldShader,
        manager: &Manager,
    ) -> Result<Option<Self>> {
        let spot = |name| {
            let [x, y, z] = shape.point(name)?;
            Some((shape.piece_with(name)?, Vec3::new(x, y, z)))
        };
        let [Some(left), Some(right)] = POINTS.map(spot) else {
            return Ok(None);
        };
        let light = |name: &str| -> Result<Mesh3D> {
            let name = format!("{name} of {who}");
            let mesh = boxes::closed(&CUBE, 0.5).upload()?;
            let mesh = Mesh3D::new(manager, &name, &name, mesh, vector(Vec3::ZERO));
            mesh.set_shader(&shader.shader);
            mesh.set_active(false);
            camera.add(&mesh);
            Ok(mesh)
        };
        Ok(Some(Self {
            spots: [left, right],
            lights: [light(POINTS[0])?, light(POINTS[1])?],
        }))
    }

    /// Show them where they are, if nothing is between them and `eye`. `field` is how much one sees from
    /// the top to the bottom, in degrees.
    pub fn show(&self, placed: [Placed; 2], level: &Level, eye: Vec3, field: f32) {
        let [left, right] = placed.map(|placed| placed.by);
        let middle = (left + right) * 0.5;
        let away = middle - eye;
        let far = away.length().max(0.01);
        let ahead = placed[0].turn.turn(Vec3::new(0.0, 0.0, -1.0));
        let [least, most] = ASIDE;
        let faces = -ahead.dot(away) / far;
        let bright = ((faces - least) / (most - least)).clamp(0.0, 1.0);
        if bright <= 0.0 || !level.is_seen(eye, middle) {
            return self.hide();
        }
        let high = 2.0 * far * (field.to_radians() / 2.0).tan();
        // From the side they are nearer to each other.
        let own = right - left;
        let wider = (high * APART * faces / own.length().max(0.001)).max(1.0);
        let nearer = (FURTHEST / far).min(1.0);
        let large = LARGE.max(high * SEEN) * nearer;
        let [r, g, b] = RED.map(|much| (much * (0.35 + 0.65 * bright)) as u8);
        for (light, side) in self.lights.iter().zip([-0.5, 0.5]) {
            let at = middle + own * (wider * side);
            light.set_position(vector(eye + (at - eye) * nearer));
            light.set_scale(vector(Vec3::new(large, large, large)));
            light.set_tint(Color::new(r, g, b, PIERCES));
            light.set_active(true);
        }
    }

    pub fn hide(&self) {
        self.lights.iter().for_each(|light| light.set_active(false));
    }
}
