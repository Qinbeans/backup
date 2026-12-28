use backup_sim::utils::vec3::Vec3;

use super::super::light::to_color;
use super::super::meshes::Meshes;
use super::super::{Lights, Material};
use crate::render::textures::TEXELS_PER_METRE;

/// Lights faces and collects them.
pub struct Faces<'a> {
    pub lights: &'a Lights,
    pub meshes: &'a mut Meshes,
}

/// How a face is lit.
#[derive(Clone, Copy)]
pub enum Lit {
    /// With the shadows of whatever stands between it and the moon.
    Shadowed,
    /// Without them, but only by so much of the light at each corner. For what would be in its
    /// own shadow.
    Part([f32; 3]),
}

impl Faces<'_> {
    /// Add a triangle that is seen from where `out` points. Without `uv`, its texture lies
    /// across the whole world.
    pub fn triangle(
        &mut self,
        material: Material,
        mut at: [Vec3; 3],
        uv: Option<[[f32; 2]; 3]>,
        out: Vec3,
        lit: Lit,
    ) {
        let mut normal = cross(at[1] - at[0], at[2] - at[0]);
        if normal.length() < 1e-6 {
            return;
        }
        normal = normal.normalized();
        let mut uv = uv.unwrap_or_else(|| at.map(|at| across(material, at, normal)));
        let mut parts = match lit {
            Lit::Part(parts) => parts,
            Lit::Shadowed => [1.0; 3],
        };
        if normal.dot(out) < 0.0 {
            at.swap(1, 2);
            uv.swap(1, 2);
            parts.swap(1, 2);
            normal = normal * -1.0;
        }
        let lights = self.lights;
        let colors: [[u8; 3]; 3] = std::array::from_fn(|i| {
            let light = match lit {
                Lit::Shadowed => lights.at(at[i], normal),
                Lit::Part(_) => lights.without_shadows(at[i], normal),
            };
            light.map(|channel| to_color(channel * parts[i]))
        });
        let at = at.map(|at| [at.x, at.y, at.z]);
        self.meshes.triangle(material, at, uv, colors);
    }

    /// A square of the ground, lit as if it were flat. Its two halves share what they can.
    pub fn slope(&mut self, material: Material, mut at: [Vec3; 4], out: Vec3) {
        let mut normal = cross(at[2] - at[0], at[3] - at[1]).normalized();
        if normal.dot(out) < 0.0 {
            at.swap(1, 3);
            normal = normal * -1.0;
        }
        let uv = at.map(|at| across(material, at, normal));
        let lights = self.lights;
        let colors = at.map(|at| lights.at(at, normal).map(to_color));
        self.meshes
            .square(material, at.map(|at| [at.x, at.y, at.z]), uv, colors);
    }

    /// The same with four corners, one after the other around it.
    pub fn quad(
        &mut self,
        material: Material,
        [a, b, c, d]: [Vec3; 4],
        uv: Option<[[f32; 2]; 4]>,
        out: Vec3,
        lit: Lit,
    ) {
        let one = uv.map(|[a, b, c, _]| [a, b, c]);
        let other = uv.map(|[a, _, c, d]| [a, c, d]);
        self.triangle(material, [a, b, c], one, out, lit);
        self.triangle(material, [a, c, d], other, out, lit);
    }
}

/// Where on its texture a place is that lies across the world.
fn across(material: Material, at: Vec3, normal: Vec3) -> [f32; 2] {
    let steep = [normal.x.abs(), normal.y.abs(), normal.z.abs()];
    let [u, v] = if steep[1] > 0.5 {
        [at.x, at.z]
    } else if steep[0] > steep[2] {
        [at.z, -at.y]
    } else {
        [at.x, -at.y]
    };
    [u, v].map(|metres| metres * TEXELS_PER_METRE / material.texels())
}

pub fn cross(a: Vec3, b: Vec3) -> Vec3 {
    Vec3::new(
        a.y * b.z - a.z * b.y,
        a.z * b.x - a.x * b.z,
        a.x * b.y - a.y * b.x,
    )
}
