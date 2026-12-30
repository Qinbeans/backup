//! The funnel of a torch: many thin slices of the air, one behind the other, so that whatever
//! stands in it hides what is further away.

use anyhow::Result;
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Manager, Mesh3D};

use super::Picture;
use super::shader::AirShader;
use crate::content::pack::{Air, Shines};
use crate::render::view::vector;
use crate::render::voxel::MeshArrays;

const SLICES: usize = 24;
/// From the nearest slice to the furthest, in metres.
const FROM: f32 = 0.3;
const TO: f32 = 13.0;

pub struct Funnel {
    slices: Mesh3D,
    shader: AirShader,
    start: i32,
    shines: i32,
    ends: i32,
    /// The eye's right, up and ahead.
    sides: [i32; 3],
}

impl Funnel {
    pub fn new(name: &str, air: &Air, camera: &Camera3D, manager: &Manager) -> Result<Self> {
        let (vertex, fragment) = (include_str!("funnel.vert"), include_str!("funnel.frag"));
        let shader = AirShader::new(vertex, fragment, air)?;
        let of = |name| shader.shader.get_location(name);
        let each = (TO / FROM).powf(1.0 / (SLICES - 1) as f32);
        shader.shader.set_vec2(of("slices"), FROM, each);
        let slices = Mesh3D::new(manager, name, name, slices().upload()?, vector(Vec3::ZERO));
        slices.set_shader(&shader.shader);
        slices.set_active(false);
        camera.add(&slices);
        Ok(Self {
            slices,
            start: of("start"),
            shines: of("shines"),
            ends: of("ends"),
            sides: [of("right"), of("up"), of("ahead")],
            shader,
        })
    }

    /// From `start` in a direction, which is one long, up to `reach` at most, in metres.
    pub fn show(&self, [start, shines]: [Vec3; 2], reach: f32, torch: &Shines, picture: &Picture) {
        self.slices.set_active(true);
        self.shader.apply(torch, picture);
        self.shader.set(self.start, start);
        self.shader.set(self.shines, shines);
        self.shader.shader.set_float(self.ends, reach.min(TO));
        let [right, up] = picture.half;
        let sides = [
            Vec3::new(right, 0.0, 0.0),
            Vec3::new(0.0, up, 0.0),
            Vec3::new(0.0, 0.0, -1.0),
        ];
        for (location, side) in self.sides.into_iter().zip(sides) {
            self.shader.set(location, picture.head.turn(side));
        }
    }

    pub fn node(&self) -> &Mesh3D {
        &self.slices
    }

    pub fn hide(&self) {
        self.slices.set_active(false);
    }
}

/// Each as large as the picture, with its number as z. The furthest is first, so that every
/// one is drawn on top of those behind it.
fn slices() -> MeshArrays {
    let mut arrays = MeshArrays::default();
    for z in (0..SLICES).rev().map(|i| i as f32) {
        let [a, b, c, d] = [
            [-1.0, -1.0, z],
            [1.0, -1.0, z],
            [1.0, 1.0, z],
            [-1.0, 1.0, z],
        ];
        for corners in [[a, b, c], [a, c, d]] {
            arrays.triangle(corners, [[0.0; 2]; 3], [[255; 3]; 3]);
        }
    }
    arrays
}
