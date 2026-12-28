//! What rises from a way out where there are several, so that they are found from afar: shards of
//! green light on their way up.

use anyhow::Result;
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Color, Manager, Mesh3D};

use crate::render::shaders::WorldShader;
use crate::render::view::vector;
use crate::render::voxel::Shade;
use crate::render::voxel::boxes::{self, Part};

/// The edge of its voxels, in metres.
const VOXEL: f32 = 0.1;
/// The shards come again after so many voxels, and so often.
const AGAIN: i32 = 70;
const TIMES: i32 = 8;
/// How fast they rise, in metres a second.
const RISES: f32 = 2.2;
/// How far above the ground they begin, in metres.
const FROM: f32 = 2.6;
/// Further away than this, in metres, it is drawn as large as it is seen, but no further off than
/// the second of these: the fog would hide it.
const FAR: f32 = 35.0;
const FURTHEST: f32 = 260.0;
/// It shines by itself, which the shader sees by this.
const SHINES: u8 = 250;

const GREEN: Shade = [70, 200, 60];
/// From where to where up, and half as wide as they are, in voxels.
const SHARDS: [(i32, i32, i32); 5] = [
    (0, 22, 2),
    (27, 39, 1),
    (42, 46, 2),
    (50, 61, 1),
    (64, 67, 1),
];

pub struct Shaft(Mesh3D);

fn shards() -> Vec<Part> {
    let all = (0..TIMES).flat_map(|i| SHARDS.map(|shard| (i * AGAIN, shard)));
    let parts = all.map(|(up, (from, to, half))| {
        let half = half + i32::from(up == 0);
        ([-half, up + from, -half], [half, up + to, half], GREEN)
    });
    parts.collect()
}

impl Shaft {
    pub fn new(
        name: &str,
        camera: &Camera3D,
        shader: &WorldShader,
        manager: &Manager,
    ) -> Result<Self> {
        let mesh = boxes::closed(&shards(), VOXEL).upload()?;
        let mesh = Mesh3D::new(manager, name, name, mesh, vector(Vec3::ZERO));
        mesh.set_shader(&shader.shader);
        mesh.set_active(false);
        camera.add(&mesh);
        Ok(Self(mesh))
    }

    pub fn hide(&self) {
        self.0.set_active(false);
    }

    /// Over a place on the ground, so many seconds after it opened, and so bright. `eye` is where
    /// it is seen from.
    pub fn show(&self, foot: Vec3, eye: Vec3, since: f32, bright: f32) {
        let up = (since * RISES) % (AGAIN as f32 * VOXEL);
        let away = foot + Vec3::new(0.0, FROM + up, 0.0) - eye;
        let nearer = (FURTHEST / away.length().max(1.0)).min(1.0);
        let wide = (away.length() / FAR).max(1.0) * nearer;
        self.0.set_position(vector(eye + away * nearer));
        self.0.set_scale(vector(Vec3::new(wide, nearer, wide)));
        let much = |part: f32| (part * bright * 255.0).clamp(0.0, 255.0) as u8;
        let color = Color::new(much(0.35), much(1.0), much(0.45), SHINES);
        self.0.set_tint(color);
        self.0.set_active(bright > 0.02);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_high_and_the_same_after_each_time() {
        let parts = shards();
        let top = parts.iter().map(|part| part.1[1]).max().unwrap_or(0);
        assert!(top as f32 * VOXEL > 50.0);
        assert!(SHARDS.iter().all(|(from, to, _)| from < to && *to <= AGAIN));
        assert!(SHARDS.windows(2).all(|two| two[0].1 < two[1].0));
    }
}
