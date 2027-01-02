//! The line of a laser, from the device to its dot.

use anyhow::Result;
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Manager, Mesh3D};

use super::Picture;
use super::shader::AirShader;
use crate::content::pack::{Air, Shines};
use crate::render::view::vector;
use crate::render::voxel::MeshArrays;

/// How wide it is, in pixels of the small picture. With less than one it would have gaps.
const WIDE: f32 = 1.5;
/// How much is seen of it at least through goggles that leave only edges, however clear the air is.
const CLEAR: f32 = 0.8;

pub struct Laser {
    ribbon: Mesh3D,
    shader: AirShader,
    start: i32,
    end: i32,
    wide: i32,
    clear: i32,
}

impl Laser {
    pub fn new(name: &str, air: &Air, camera: &Camera3D, manager: &Manager) -> Result<Self> {
        let (vertex, fragment) = (include_str!("laser.vert"), include_str!("laser.frag"));
        let shader = AirShader::new(vertex, fragment, air)?;
        let mesh = ribbon().upload()?;
        let ribbon = Mesh3D::new(manager, name, name, mesh, vector(Vec3::ZERO));
        ribbon.set_shader(&shader.shader);
        ribbon.set_active(false);
        camera.add(&ribbon);
        Ok(Self {
            ribbon,
            start: shader.shader.get_location("start"),
            end: shader.shader.get_location("end"),
            wide: shader.shader.get_location("wide"),
            clear: shader.shader.get_location("clear"),
            shader,
        })
    }

    pub fn show(&self, [start, end]: [Vec3; 2], shines: &Shines, picture: &Picture) {
        self.ribbon.set_active(true);
        self.shader.apply(shines, picture);
        self.shader.set(self.start, start);
        self.shader.set(self.end, end);
        self.shader
            .shader
            .set_float(self.wide, WIDE * picture.pixel);
        let clear = if picture.vision.marks_lasers() {
            CLEAR
        } else {
            0.0
        };
        self.shader.shader.set_float(self.clear, clear);
    }

    pub fn node(&self) -> &Mesh3D {
        &self.ribbon
    }

    pub fn hide(&self) {
        self.ribbon.set_active(false);
    }
}

/// From 0 to 1 along x and with its sides at -1 and 1 along y, seen from both.
fn ribbon() -> MeshArrays {
    let mut arrays = MeshArrays::default();
    let [a, b, c, d] = [
        [0.0, -1.0, 0.0],
        [1.0, -1.0, 0.0],
        [1.0, 1.0, 0.0],
        [0.0, 1.0, 0.0],
    ];
    for corners in [[a, b, c], [a, c, d], [c, b, a], [d, c, a]] {
        arrays.triangle(corners, [[0.0; 2]; 3], [[255; 3]; 3]);
    }
    arrays
}
