//! What is above the trees: a dome that goes where the eye goes.

use std::f32::consts::{FRAC_PI_2, TAU};

use anyhow::{Context, Result};
use backup_sim::utils::rng::Rng;
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Manager, Mesh3D, Shader};

use super::faces::cross;
use crate::content::pack::Air;
use crate::render::shaders::{Clouds, CloudsAt, Haze, Hazes, with_clouds};
use crate::render::view::vector;
use crate::render::vision::{Told, Vision, whole};
use crate::render::voxel::{MeshArrays, node};

/// Metres to it, at least: it is beyond all that is drawn.
const FAR: f32 = 220.0;
const BEYOND: f32 = 1.3;
/// How high its rings are, in degrees. It goes down below the ground, which hides that.
const RINGS: [f32; 11] = [
    -12.0, 0.0, 4.0, 8.0, 13.0, 19.0, 27.0, 38.0, 52.0, 70.0, 90.0,
];
const AROUND: usize = 32;
/// The nearest part of the dome that is before all of its flat sides.
const BEFORE: f32 = 0.97;
/// How large stars and the moon look, in degrees.
const STAR: f32 = 0.22;
const MOON: f32 = 3.2;
/// What a corner can belong to.
const DOME: f32 = 0.0;
const STARS: f32 = 1.0;
const SHINES: f32 = 2.0;

pub struct Sky {
    dome: Mesh3D,
    shader: Shader,
    told: Told,
    low: i32,
    top: i32,
    stars: i32,
    shines: i32,
    towards: i32,
    is_sun: i32,
    fog_range: i32,
    clouds: Clouds,
    hazes: Hazes,
}

impl Sky {
    /// None if nothing is seen of it.
    pub fn new(
        name: &str,
        air: &Air,
        camera: &Camera3D,
        manager: &Manager,
    ) -> Result<Option<Self>> {
        if air.day.is_none() {
            return Ok(None);
        }
        let shader = beam::load_shader_from_memory(
            Some(include_str!("sky.vert")),
            Some(&with_clouds(&whole(include_str!("sky.frag")))),
        )
        .context("the shader of the sky did not compile")?;
        let name = format!("{name} sky");
        let dome = node(&name, arrays(air).upload()?, manager)?;
        dome.set_shader(&shader);
        camera.add(&dome);
        Ok(Some(Self {
            told: Told::of(&shader),
            dome,
            low: shader.get_location("low"),
            top: shader.get_location("top"),
            stars: shader.get_location("stars"),
            shines: shader.get_location("shines"),
            towards: shader.get_location("towards"),
            is_sun: shader.get_location("isSun"),
            fog_range: shader.get_location("fogRange"),
            clouds: Clouds::of(&shader),
            hazes: Hazes::of(&shader),
            shader,
        }))
    }

    /// Draw it as it is seen through this. `time` is in seconds.
    pub fn see(&self, vision: &Vision, time: f32) {
        self.told.tell(&self.shader, vision, time);
    }

    /// Have dust hang before it. It stays so.
    pub fn hazes(&self, hazes: &[Haze]) {
        self.hazes.set(&self.shader, hazes);
    }

    /// Show it from there, as it is now, behind those clouds.
    pub fn show(&self, eye: Vec3, air: &Air, clouds: Option<CloudsAt>) {
        self.dome.set_position(vector(eye));
        let (Some(sky), Some(shines)) = (air.sky, air.shines) else {
            return;
        };
        for (place, color) in [(self.low, air.fog.color), (self.top, sky.top)] {
            let [r, g, b] = color.map(|channel| f32::from(channel) / 255.0);
            self.shader.set_vec3(place, r, g, b);
        }
        self.shader
            .set_vec2(self.fog_range, air.fog.from, air.fog.to);
        self.clouds.set(&self.shader, clouds, eye);
        self.shader.set_float(self.stars, sky.stars);
        let [r, g, b] = shines.color;
        self.shader.set_vec3(self.shines, r, g, b);
        let Vec3 { x, y, z } = shines.towards;
        self.shader.set_vec3(self.towards, x, y, z);
        let is_sun = if shines.is_sun { 1.0 } else { 0.0 };
        self.shader.set_float(self.is_sun, is_sun);
    }
}

fn at(up: f32, around: f32) -> Vec3 {
    let ((up, flat), (sin, cos)) = (up.to_radians().sin_cos(), around.sin_cos());
    Vec3::new(sin * flat, up, cos * flat)
}

/// All of it, for `sky.vert` to colour and to put where it is now. The first number where a texture
/// would be says what a corner belongs to.
fn arrays(air: &Air) -> MeshArrays {
    let far = FAR.max(air.furthest() * BEYOND);
    let mut arrays = MeshArrays::default();
    let mut add = |of: f32, mut corners: [Vec3; 3], colors: [[u8; 3]; 3]| {
        // Seen from inside.
        if cross(corners[1] - corners[0], corners[2] - corners[0]).dot(corners[0]) > 0.0 {
            corners.swap(1, 2);
        }
        let corners = corners.map(|at| [at.x, at.y, at.z]);
        arrays.triangle(corners, [[of, 0.0]; 3], colors);
    };
    for rings in RINGS.windows(2) {
        for i in 0..AROUND {
            let [left, right] = [i, i + 1].map(|i| i as f32 / AROUND as f32 * TAU);
            let ways = [
                at(rings[0], left),
                at(rings[0], right),
                at(rings[1], right),
                at(rings[1], left),
            ];
            for part in [[0, 1, 2], [0, 2, 3]] {
                add(DOME, part.map(|i| ways[i] * far), [[0; 3]; 3]);
            }
        }
    }
    let mut disc = |of: f32, way: Vec3, near: f32, degrees: f32, sides: usize, color: [u8; 3]| {
        let side = cross(way, Vec3::new(0.0, 1.0, 0.0)).normalized();
        let up = cross(side, way);
        let far = far * near;
        let half = far * (degrees / 2.0).to_radians();
        let rim = |i: usize| {
            let (sin, cos) = (i as f32 / sides as f32 * TAU).sin_cos();
            way * far + side * (sin * half) + up * (cos * half)
        };
        for i in 0..sides {
            add(of, [way * far, rim(i), rim(i + 1)], [color; 3]);
        }
    };
    let mut rng = Rng::new(0x5354_4152);
    let mut any = move || rng.below(10_000) as f32 / 10_000.0;
    for _ in 0..air.day.map_or(0, |day| day.stars) {
        let up = (0.2 + any() * (FRAC_PI_2 - 0.3)).to_degrees();
        let (way, bright) = (at(up, any() * TAU), any() * any());
        // Those further down are dimmed by the haze.
        let clear = ((up - 10.0) / 40.0).clamp(0.0, 1.0);
        let light = ((30.0 + bright * 150.0) * clear) as u8;
        disc(STARS, way, BEFORE, STAR * (0.8 + bright), 4, [light; 3]);
    }
    // The sun or the moon, straight ahead: the shader turns it to where it is.
    let ahead = Vec3::new(0.0, 0.0, -1.0);
    disc(SHINES, ahead, BEFORE, MOON, 14, [255; 3]);
    for (aside, up, wide) in [(-0.4, 0.45, 1.0), (0.5, 0.1, 0.8), (-0.3, -0.6, 0.6)] {
        let to = ahead + Vec3::new(aside, up, 0.0) * 0.02;
        disc(SHINES, to.normalized(), BEFORE - 0.01, wide, 7, [0; 3]);
    }
    arrays
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::maps;

    #[test]
    fn the_sky_is_beyond_the_fog() {
        for map in maps::open().unwrap() {
            if map.air.day.is_some() {
                let arrays = arrays(&map.air);
                assert!(arrays.vertices.len() / 3 < 1 << 16);
                let away = arrays.vertices.chunks_exact(3);
                let mut away = away.map(|at| Vec3::new(at[0], at[1], at[2]).length());
                assert!(away.all(|away| away > map.air.furthest()));
            }
        }
    }
}
