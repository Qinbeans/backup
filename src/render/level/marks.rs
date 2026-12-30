//! What shots leave on the level.

use anyhow::Result;
use backup_sim::level::{BLOCK_SIZE, Block, Hit, Level};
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
        Block::Rust
        | Block::Machine
        | Block::Pipe
        | Block::Hazard
        | Block::PoliceSign
        | Block::GrocerySign => ("steel", [196, 196, 190]),
        Block::Crate | Block::Planks | Block::Bark | Block::Roof | Block::Fence => {
            ("wood", [216, 170, 104])
        }
        Block::Earth
        | Block::Grass
        | Block::Gravel
        | Block::Sand
        | Block::Water
        | Block::Lake
        | Block::Needles => ("earth", [58, 46, 34]),
        Block::SodiumLamp | Block::GreenLamp | Block::DyingLamp | Block::DeadLamp => {
            ("glass", [40, 42, 40])
        }
        _ => ("stone", [205, 202, 190]),
    }
}

/// The colour of what is thrown up where something goes off.
pub fn soil(block: Block) -> Shade {
    match block {
        Block::Earth => return [98, 78, 56],
        Block::Needles => return [88, 70, 46],
        Block::Grass => return [92, 84, 56],
        Block::Sand => return [186, 152, 100],
        Block::Gravel => return [152, 140, 120],
        Block::Brick => return [142, 88, 68],
        Block::Water | Block::Lake => return [166, 182, 188],
        _ => {}
    }
    match chipped(block) {
        ("steel", _) => [96, 92, 86],
        ("stone", _) => [138, 134, 124],
        (_, shade) => shade,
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
        // Water closes again.
        if hit.block == Block::Lake || is_edge_of_sky(level, hit) {
            return Ok(());
        }
        let mark = &mut self.all[self.next];
        let around = self.next % 4 * 90;
        self.next = (self.next + 1) % MOST;
        let (kind, _) = chipped(hit.block);
        mark.mesh.use_mesh(manager, &format!("mark on {kind}"))?;
        let lift = match hit.block.is_tree() {
            true => 0.0,
            false => outdoors::lift(level, hit.at) * hit.normal.y.max(0.0),
        };
        mark.mesh
            .set_position(vector(fitted(level, hit) + Vec3::new(0.0, lift, 0.0)));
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

/// Outdoors a level ends in the open, where a mark would hang in the air.
fn is_edge_of_sky(level: &Level, hit: &Hit) -> bool {
    let inside = hit.at - hit.normal * 0.1;
    level.has_sky
        && [0, 2].into_iter().any(|axis| {
            let cell = (inside[axis] / BLOCK_SIZE).floor();
            cell < 0.0 || cell >= level.size()[axis] as f32
        })
}

/// Where the middle of a mark goes. Beside the edge of a trunk it moves in, or a part of it would
/// stick out over that.
fn fitted(level: &Level, hit: &Hit) -> Vec3 {
    if hit.block != Block::Bark {
        return hit.at;
    }
    let half = VOXEL * 2.0;
    let aside = hit.normal.cross(Vec3::new(0.0, 1.0, 0.0)).normalized() * half;
    let is_over = |side: f32| {
        let from = hit.at + hit.normal * 0.05 + aside * side;
        let below = level.first_hit(from, hit.normal * -1.0);
        (below.at - from).length() > 0.05 + VOXEL / 2.0
    };
    let moves = match (is_over(-1.0), is_over(1.0)) {
        (true, false) => 1.0,
        (false, true) => -1.0,
        _ => 0.0,
    };
    hit.at + aside * moves
}

/// Turns what faces +z to face this way.
fn facing(normal: Vec3) -> Rotation {
    let up = normal.y.clamp(-1.0, 1.0).asin().to_degrees();
    let around = normal.x.atan2(normal.z).to_degrees();
    Rotation::about(0, -up).then(Rotation::about(1, around))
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
        // And from the sides of trees, which face anywhere.
        for (x, y, z) in [(1.0, 0.2, 0.4), (-0.3, 0.9, -1.0), (-2.0, -0.5, 0.1)] {
            let normal = Vec3::new(x, y, z).normalized();
            let out = facing(normal).turn(Vec3::new(0.0, 0.0, 1.0));
            assert!((out - normal).length() < 1e-5, "{normal:?}: {out:?}");
        }
    }

    #[test]
    fn marks_stay_on_a_trunk_and_out_of_the_sky() {
        use backup_sim::level::{Tree, TreeKind};
        let mut level = Level::filled([20, 8, 20], Block::Air);
        level.has_sky = true;
        level.plant(Tree {
            kind: TreeKind::Post,
            foot: [10, 0, 10],
            size: 8,
        });
        let ahead = Vec3::new(1.0, 0.0, 0.0);
        let shot = |aside: f32| level.first_hit(Vec3::new(1.0, 1.5, 5.25 + aside), ahead);
        for i in -20..=20 {
            let hit = shot(i as f32 / 100.0);
            assert_eq!(hit.block, Block::Bark);
            assert!(!is_edge_of_sky(&level, &hit));
            let at = fitted(&level, &hit);
            assert!((at - hit.at).length() < VOXEL * 2.0 + 1e-4);
            // Nowhere further out than the trunk is thick, with half of the mark on each side.
            let aside = hit.normal.cross(Vec3::new(0.0, 1.0, 0.0)).normalized();
            for side in [-1.5, 1.5] {
                let end = at + aside * (side * VOXEL) - Vec3::new(5.25, at.y, 5.25);
                assert!(end.length() < 0.26, "{i}: {}", end.length());
            }
        }
        assert!(is_edge_of_sky(&level, &shot(0.4)));
        let gone = shot(0.4);
        level.has_sky = false;
        assert!(!is_edge_of_sky(&level, &gone));
    }
}
