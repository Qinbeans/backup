//! What lies beyond a level that ends in the open: it goes on about as it is at its edge, until the
//! fog hides it. Nobody gets there.

use backup_sim::level::{BLOCK_SIZE, Block, Level, Tree, TreeKind};
use backup_sim::utils::rng::Rng;
use backup_sim::utils::vec3::Vec3;

use super::super::meshes::Meshes;
use super::super::{Lights, Material};
use super::faces::{Faces, Lit};
use super::ground::{height, is_top, material, sheet};
use super::trees;

/// How far it goes on, in metres, and in how many steps, as light is only at corners.
const FAR: f32 = 56.0;
const STEPS: i32 = 14;
/// The ground becomes this much higher and lower there, in metres, within so many.
const UNEVEN: f32 = 1.3;
const WITHIN: f32 = 7.0;
/// Pines stand up to so far out, about so many blocks apart. Beyond that nobody sees them.
const WOODED: i32 = 76;
const PINES: i32 = 6;
/// So many columns are in one group of meshes.
const TOGETHER: i32 = 64;

/// To the north and to the south of a level with a lake. To its other sides there are rocks.
pub fn beyond(level: &Level, lights: &Lights) -> Vec<Meshes> {
    let [wide, _, long] = level.size();
    if level.lake.is_none() {
        return Vec::new();
    }
    let sides = [(0, 0.0, -1.0), (long - 1, long as f32 * BLOCK_SIZE, 1.0)];
    let groups = (0..wide).step_by(TOGETHER as usize);
    let all = sides
        .into_iter()
        .flat_map(|side| groups.clone().map(move |x| (side, x)));
    let part = |((row, edge, way), from): ((i32, f32, f32), i32)| {
        let mut meshes = Meshes::default();
        let faces = &mut Faces {
            lights,
            meshes: &mut meshes,
        };
        let mut before = None;
        for x in (from - 1).max(0)..(from + TOGETHER).min(wide) {
            let here = Edge::of(level, x, row, way);
            if x >= from {
                here.go_on(faces, x, [edge, way], before);
            }
            before = Some(here);
        }
        let mut rng = Rng::new(((row as u64) << 32) + from as u64);
        for x in (from..(from + TOGETHER).min(wide)).step_by(PINES as usize) {
            for out in (3..WOODED).step_by(PINES as usize) {
                let [x, out] = [x, out].map(|n| n + rng.below(PINES as u32) as i32);
                let (size, chance) = (12 + rng.below(8) as i32, rng.below(100));
                let here = Edge::of(level, x.min(wide - 1), row, way);
                if here.cover == Material::Water || chance > 60 {
                    continue;
                }
                let z = row + out * way as i32;
                let far = z as f32 * BLOCK_SIZE;
                let high = here.high[0] + here.uneven(x as f32 * BLOCK_SIZE, far, edge);
                let foot = [x, (high / BLOCK_SIZE).floor() as i32, z];
                let kind = TreeKind::Pine;
                trees::add(faces, &Tree { kind, foot, size });
            }
        }
        meshes.joined()
    };
    all.map(part).collect()
}

/// How a level ends at one column.
#[derive(Clone, Copy)]
struct Edge {
    cover: Material,
    /// To the west and to the east.
    high: [f32; 2],
}

impl Edge {
    fn of(level: &Level, x: i32, z: i32, way: f32) -> Self {
        // Nothing that was built counts, only the ground.
        let tops = (0..level.size()[1]).rev().map(|y| [x, y, z]);
        let top = tops.into_iter().find(|cell| is_top(level, *cell));
        let top = top.unwrap_or([x, 0, z]);
        let block = level.block(top);
        let full = (top[1] + 1) as f32 * BLOCK_SIZE;
        if matches!(block, Block::Lake | Block::Water) {
            return Self {
                cover: Material::Water,
                high: [sheet(level, full); 2],
            };
        }
        Self {
            cover: material(block),
            high: [-1, 1].map(|sx| height(level, top, sx, way as i32)),
        }
    }

    /// How much higher the ground is at a place than at the edge. It is the same for two columns
    /// that meet there.
    fn uneven(&self, x: f32, z: f32, edge: f32) -> f32 {
        if self.cover == Material::Water {
            return 0.0;
        }
        let bumps = (x * 0.41 + z * 0.23).sin() + 0.7 * (x * 0.83 - z * 0.57).sin();
        bumps * UNEVEN * ((z - edge).abs() / WITHIN).min(1.0)
    }

    fn go_on(&self, faces: &mut Faces, x: i32, [edge, way]: [f32; 2], before: Option<Self>) {
        let [west, east] = [x, x + 1].map(|x| x as f32 * BLOCK_SIZE);
        let far = |step: i32| edge + way * FAR * step as f32 / STEPS as f32;
        let up = Vec3::new(0.0, 1.0, 0.0);
        for (near, far) in (0..STEPS).map(|step| (far(step), far(step + 1))) {
            let [low, high] = self.high;
            let at = |x: f32, y: f32, z: f32| Vec3::new(x, y + self.uneven(x, z, edge), z);
            let top = [
                at(west, low, near),
                at(east, high, near),
                at(east, high, far),
                at(west, low, far),
            ];
            faces.quad(self.cover, top, None, up, Lit::Part([1.0; 3]));
            let Some(before) = before.filter(|before| before.high[1] != low) else {
                continue;
            };
            // A step between it and the one to its west, which faces the lower one.
            let other = before.high[1];
            let (cover, out) = match other > low {
                true => (before.cover, 1.0),
                false => (self.cover, -1.0),
            };
            let cover = match cover {
                Material::Grass | Material::Water | Material::Gravel => Material::Rock,
                cover => cover,
            };
            let side = [(low, near), (low, far), (other, far), (other, near)];
            let side = [0, 1, 2, 3].map(|i| {
                let (y, z) = side[i];
                let of = if i < 2 { self } else { &before };
                Vec3::new(west, y + of.uneven(west, z, edge), z)
            });
            let out = Vec3::new(out, 0.0, 0.0);
            faces.quad(cover, side, None, out, Lit::Part([1.0; 3]));
        }
    }
}
