//! What is above the trees: a dome that goes where the eye goes.

use std::f32::consts::{FRAC_PI_2, TAU};

use anyhow::Result;
use backup_sim::utils::rng::Rng;
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Color, Manager, Mesh3D};

use super::faces::cross;
use crate::content::pack::Air;
use crate::render::shaders::WorldShader;
use crate::render::view::vector;
use crate::render::voxel::{MeshArrays, node};

/// Metres to it, at least: it is beyond all that is drawn.
const FAR: f32 = 220.0;
const BEYOND: f32 = 1.3;
/// How high its rings are, in degrees. It goes down below the ground, which hides that.
const RINGS: [f32; 11] = [
    -12.0, 0.0, 4.0, 8.0, 13.0, 19.0, 27.0, 38.0, 52.0, 70.0, 90.0,
];
const AROUND: usize = 32;
/// Where the fog ends and where the sky has its own colour, in degrees.
const HAZE: [f32; 2] = [3.0, 42.0];
/// The nearest part of the dome that is before all of its flat sides.
const BEFORE: f32 = 0.97;
/// How large stars and the moon look, in degrees.
const STAR: f32 = 0.22;
const MOON: f32 = 3.2;

/// By this the shader knows that no fog is before it.
const IS_SKY: u8 = 254;

pub struct Sky {
    dome: Mesh3D,
}

impl Sky {
    /// None if nothing is seen of it.
    pub fn new(
        name: &str,
        air: &Air,
        camera: &Camera3D,
        shader: &WorldShader,
        manager: &Manager,
    ) -> Result<Option<Self>> {
        if air.sky.is_none() {
            return Ok(None);
        }
        let name = format!("{name} sky");
        let mesh = arrays(air).upload()?;
        // It has a shader that knows of no fog: the engine's own.
        let dome = node(&name, mesh, manager)?;
        // But for one that has clouds before it.
        if air.clouds.is_some() {
            dome.set_shader(&shader.shader);
            dome.set_tint(Color::new(128, 128, 128, IS_SKY));
        }
        camera.add(&dome);
        Ok(Some(Self { dome }))
    }

    pub fn follow(&self, eye: Vec3) {
        self.dome.set_position(vector(eye));
    }
}

fn at(up: f32, around: f32) -> Vec3 {
    let ((up, flat), (sin, cos)) = (up.to_radians().sin_cos(), around.sin_cos());
    Vec3::new(sin * flat, up, cos * flat)
}

/// The colour of the sky in a direction.
fn color(air: &Air, way: Vec3) -> [u8; 3] {
    let top = air.sky.map_or(air.fog.color, |sky| sky.top);
    let up = way.y.clamp(-1.0, 1.0).asin().to_degrees();
    let part = ((up - HAZE[0]) / (HAZE[1] - HAZE[0])).clamp(0.0, 1.0);
    let part = part * part * (3.0 - 2.0 * part);
    let shine = air.moon.map_or([0.0; 3], |moon| {
        let near = moon.towards().dot(way).max(0.0);
        moon.color
            .map(|n| n * (near.powi(24) * 46.0 + near.powi(5) * 14.0) * part)
    });
    std::array::from_fn(|i| {
        let (low, high) = (f32::from(air.fog.color[i]), f32::from(top[i]));
        (low + (high - low) * part + shine[i]).clamp(0.0, 255.0) as u8
    })
}

fn arrays(air: &Air) -> MeshArrays {
    let far = FAR.max(air.fog.to * BEYOND);
    let mut arrays = MeshArrays::default();
    let mut add = |mut corners: [Vec3; 3], mut colors: [[u8; 3]; 3]| {
        // Seen from inside.
        if cross(corners[1] - corners[0], corners[2] - corners[0]).dot(corners[0]) > 0.0 {
            corners.swap(1, 2);
            colors.swap(1, 2);
        }
        let corners = corners.map(|at| [at.x, at.y, at.z]);
        arrays.triangle(corners, [[0.0; 2]; 3], colors);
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
                let colors = part.map(|i| color(air, ways[i]));
                add(part.map(|i| ways[i] * far), colors);
            }
        }
    }
    let mut disc = |way: Vec3, near: f32, degrees: f32, sides: usize, color: [u8; 3]| {
        let side = cross(way, Vec3::new(0.0, 1.0, 0.0)).normalized();
        let up = cross(side, way);
        let far = far * near;
        let half = far * (degrees / 2.0).to_radians();
        let rim = |i: usize| {
            let (sin, cos) = (i as f32 / sides as f32 * TAU).sin_cos();
            way * far + side * (sin * half) + up * (cos * half)
        };
        for i in 0..sides {
            add([way * far, rim(i), rim(i + 1)], [color; 3]);
        }
    };
    let mut rng = Rng::new(0x5354_4152);
    let mut any = move || rng.below(10_000) as f32 / 10_000.0;
    for _ in 0..air.sky.map_or(0, |sky| sky.stars) {
        let up = (0.2 + any() * (FRAC_PI_2 - 0.3)).to_degrees();
        let (way, bright) = (at(up, any() * TAU), any() * any());
        // Those further down are dimmed by the haze.
        let clear = ((up - 10.0) / 40.0).clamp(0.0, 1.0);
        let light = (30.0 + bright * 150.0) * clear;
        let color = color(air, way).map(|n| (f32::from(n) + light).min(235.0) as u8);
        disc(way, BEFORE, STAR * (0.8 + bright), 4, color);
    }
    if let Some(moon) = &air.moon {
        let brightest = moon.color.iter().copied().fold(0.01, f32::max);
        let face = moon.color.map(|n| (n / brightest * 120.0 + 110.0) as u8);
        disc(moon.towards(), BEFORE, MOON, 14, face);
        let dark = face.map(|n| n - 26);
        for (aside, up, wide) in [(-0.4, 0.45, 1.0), (0.5, 0.1, 0.8), (-0.3, -0.6, 0.6)] {
            let to = moon.towards() + Vec3::new(aside, up, aside) * 0.02;
            disc(to.normalized(), BEFORE - 0.01, wide, 7, dark);
        }
    }
    arrays
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::maps;

    #[test]
    fn the_sky_ends_in_the_fog() {
        for map in maps::open().unwrap() {
            if map.air.sky.is_some() {
                assert_eq!(color(&map.air, at(0.0, 1.0)), map.air.fog.color);
                assert_ne!(color(&map.air, at(80.0, 1.0)), map.air.fog.color);
                assert!(arrays(&map.air).vertices.len() / 3 < 1 << 16);
            }
        }
    }
}
