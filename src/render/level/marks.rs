//! What shots leave on the level.

use anyhow::Result;
use backup_sim::level::{Block, Hit, Level};
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Color, Manager, Mesh3D};

use super::light::{Lights, to_color};
use super::outdoors;
use crate::render::shaders::WorldShader;
use crate::render::view::vector;
use crate::render::voxel::Shade;
use crate::render::voxel::boxes::{self, Part};
use crate::utils::rotation::Rotation;

/// The oldest go first. One shot can leave nine.
const MOST: usize = 160;
/// Larger than life, or they could not be seen across a room 240 lines high.
const VOXEL: f32 = 0.018;
/// Seconds for which a new one glows.
const GLOWS: f32 = 0.09;

const HOLE: Shade = [10, 9, 8];

/// Flat on the wall, facing +z: a hole, and what broke off around it.
const fn mark(chipped: Shade) -> [Part; 4] {
    [
        ([-2, -1, 0], [1, 2, 1], chipped),
        ([-1, -2, 0], [2, 1, 1], chipped),
        ([-1, -1, 0], [1, 1, 1], HOLE),
        ([0, 0, 0], [1, 2, 1], HOLE),
    ]
}

/// How a block breaks, and the name of the mesh for it.
fn chipped(block: Block) -> (&'static str, Shade) {
    match block {
        Block::Rust | Block::Machine | Block::Pipe | Block::Hazard => ("steel", [196, 196, 190]),
        Block::Crate | Block::Planks | Block::Bark | Block::Roof | Block::Fence => {
            ("wood", [216, 170, 104])
        }
        Block::Earth | Block::Grass | Block::Gravel | Block::Water | Block::Needles => {
            ("earth", [58, 46, 34])
        }
        Block::SodiumLamp | Block::GreenLamp | Block::DyingLamp | Block::DeadLamp => {
            ("glass", [40, 42, 40])
        }
        _ => ("stone", [205, 202, 190]),
    }
}

const BREAKING: [Block; 5] = [
    Block::Concrete,
    Block::Rust,
    Block::Crate,
    Block::GreenLamp,
    Block::Earth,
];

struct Mark {
    mesh: Mesh3D,
    lit: Color,
    /// Seconds for which it still glows.
    glows: f32,
}

pub struct Marks {
    all: Vec<Mark>,
    next: usize,
}

impl Marks {
    /// All of them are made here, because nodes cannot be added easily later.
    pub fn new(camera: &Camera3D, shader: &WorldShader, manager: &Manager) -> Result<Self> {
        let mut all = Vec::new();
        for i in 0..MOST {
            let (kind, shade) = chipped(BREAKING[i % BREAKING.len()]);
            // Those of a kind share the mesh of the first.
            let mesh = boxes::around(&mark(shade), VOXEL, [0.0, 0.0, 0.7]).upload()?;
            let (name, key) = (format!("mark {i}"), format!("mark on {kind}"));
            let mesh = Mesh3D::new(manager, &name, &key, mesh, vector(Vec3::ZERO));
            mesh.set_shader(&shader.shader);
            mesh.set_active(false);
            camera.add(&mesh);
            all.push(Mark {
                mesh,
                lit: Color::rgb(0, 0, 0),
                glows: 0.0,
            });
        }
        Ok(Self { all, next: 0 })
    }

    pub fn add(
        &mut self,
        hit: &Hit,
        level: &Level,
        lights: &Lights,
        manager: &Manager,
    ) -> Result<()> {
        let mark = &mut self.all[self.next];
        let around = self.next % 4 * 90;
        self.next = (self.next + 1) % MOST;
        let (kind, _) = chipped(hit.block);
        mark.mesh.use_mesh(manager, &format!("mark on {kind}"))?;
        let lift = outdoors::lift(level, hit.at) * hit.normal.y.max(0.0);
        mark.mesh
            .set_position(vector(hit.at + Vec3::new(0.0, lift, 0.0)));
        // No two beside each other look the same.
        let turn = Rotation::about(2, around as f32).then(facing(hit.normal));
        let [x, y, z] = turn.euler();
        mark.mesh.set_euler(x, y, z);
        let [r, g, b] = lights.at(hit.at, hit.normal).map(to_color);
        mark.lit = Color::rgb(r, g, b);
        mark.glows = GLOWS;
        mark.mesh.set_active(true);
        Ok(())
    }

    pub fn update(&mut self, delta: f32) {
        for mark in &mut self.all {
            // It starts out as a spark.
            let color = if mark.glows > 0.0 {
                Color::rgb(255, 214, 150)
            } else {
                mark.lit
            };
            mark.mesh.set_tint(color);
            mark.glows -= delta;
        }
    }
}

/// Turns what faces +z to face along one of the axes.
fn facing(normal: Vec3) -> Rotation {
    if normal.y != 0.0 {
        Rotation::about(0, -90.0 * normal.y)
    } else if normal.x != 0.0 {
        Rotation::about(1, 90.0 * normal.x)
    } else {
        Rotation::about(1, if normal.z < 0.0 { 180.0 } else { 0.0 })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_face_away_from_the_wall() {
        for axis in 0..3 {
            for side in [-1.0, 1.0] {
                let mut normal = Vec3::ZERO;
                normal[axis] = side;
                let out = facing(normal).turn(Vec3::new(0.0, 0.0, 1.0));
                assert!((out - normal).length() < 1e-5, "{normal:?}: {out:?}");
            }
        }
    }
}
