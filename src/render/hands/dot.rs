//! The light in a red dot sight. It is drawn here and not modelled, because it is no thing:
//! it hangs in front of the gun, very far away, and is only seen through the glass.

use anyhow::Result;
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Color, Manager, Mesh3D};

use super::plan::VOXEL;
use crate::content::pack;
use crate::render::shaders::WorldShader;
use crate::render::view::vector;
use crate::render::voxel::boxes::{self, Part};
use crate::render::voxel::{Model, Shade};

/// What the glass is painted with in the model. One cannot see through voxels.
const GLASS: Shade = [200, 134, 58];
/// How large it looks: its width for each metre away.
const SIZE: f32 = 0.011;
/// The same for one of the pieces that a ring is made of, and how many of them there are from
/// its middle to its inside and to its outside.
const PIECE: f32 = 0.0045;
const RING: (f32, f32) = (5.4, 6.6);
/// Marks at its top, bottom and sides reach out this far.
const MARKS: i32 = 9;

pub struct Dot {
    light: Mesh3D,
    away: f32,
    /// Half of the glass, in metres.
    half: [f32; 2],
}

/// A dot, and a ring with four marks around it, in pieces.
fn ring(light: Shade) -> Vec<Part> {
    let mut parts = vec![([-1, -1, 0], [1, 1, 1], light)];
    for (x, y) in (-MARKS..MARKS).flat_map(|x| (-MARKS..MARKS).map(move |y| (x, y))) {
        let out = (x as f32 + 0.5).hypot(y as f32 + 0.5);
        let is_mark = out > RING.0 && ((-1..1).contains(&x) || (-1..1).contains(&y));
        if (RING.0..RING.1).contains(&out) || is_mark {
            parts.push(([x, y, 0], [x + 1, y + 1, 1], light));
        }
    }
    parts
}

impl Dot {
    /// `away` is how far the glass is from the eye, in metres.
    pub fn new(
        gun: &str,
        dot: pack::Dot,
        away: f32,
        camera: &Camera3D,
        shader: &WorldShader,
        manager: &Manager,
    ) -> Result<Self> {
        let mesh = if dot.ring {
            boxes::around(&ring(dot.light), PIECE * away, [0.0; 3])
        } else {
            let cube = [([0, 0, 0], [1, 1, 1], dot.light)];
            boxes::around(&cube, SIZE * away, [0.5; 3])
        };
        let name = format!("dot on {gun}");
        let light = crate::render::voxel::node(&name, mesh.upload()?, manager)?;
        light.set_shader(&shader.shader);
        light.set_tint(Color::rgb(255, 255, 255));
        light.set_active(false);
        camera.add(&light);
        let half = dot.glass.map(|size| size / 2.0 * VOXEL);
        Ok(Self { light, away, half })
    }

    pub fn node(&self) -> &Mesh3D {
        &self.light
    }

    pub fn away(&self) -> f32 {
        self.away
    }

    /// `glass` is where it is, and `ahead` where the gun points, both seen from the eye. The
    /// light is there too, but only if one sees that through the glass.
    pub fn show(&self, glass: Vec3, ahead: Vec3) {
        let away = (-glass.z).max(0.05);
        let light = ahead * (away / (-ahead.z).max(0.01));
        let seen = ahead.z < -0.5
            && (light.x - glass.x).abs() < self.half[0]
            && (light.y - glass.y).abs() < self.half[1];
        self.light.set_active(seen);
        self.light.set_position(vector(light));
    }

    pub fn hide(&self) {
        self.light.set_active(false);
    }
}

pub fn without_glass(model: &Model) -> Model {
    model.without(GLASS)
}
