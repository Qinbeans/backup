use backup_sim::level::{BLOCK_SIZE, Block, Cell, Level};
use backup_sim::utils::vec3::Vec3;

use super::super::Material;
use super::faces::{Faces, Lit};

/// Half as thick as posts and rails are, in metres.
const POST: f32 = 0.06;
const RAIL: f32 = 0.035;
/// How high the rails are.
const RAILS: [f32; 2] = [0.42, 0.86];

/// Whether the lower one of the blocks of a fence is here.
fn is_foot(level: &Level, [x, y, z]: Cell) -> bool {
    level.block([x, y, z]) == Block::Fence && level.block([x, y - 1, z]) != Block::Fence
}

pub fn add(faces: &mut Faces, level: &Level, cell: Cell) {
    if !is_foot(level, cell) {
        return;
    }
    let [x, y, z] = cell;
    let foot = |[x, y, z]: Cell| Vec3::new(x as f32 + 0.5, y as f32, z as f32 + 0.5) * BLOCK_SIZE;
    let beside = |dx: i32, dz: i32| {
        let near = [y, y + 1, y - 1].map(|y| [x + dx, y, z + dz]);
        near.into_iter().find(|cell| is_foot(level, *cell))
    };
    let at = foot(cell);
    let ways = [(1, 0), (-1, 0), (0, 1), (0, -1)].map(|(dx, dz)| beside(dx, dz));
    let is_end = ways.iter().flatten().count() != 2;
    if is_end || (x + z) % 4 == 0 {
        let up = Vec3::new(0.0, 1.0, 0.0);
        bar(faces, at - up * 0.3, at + up * 1.02, POST);
    }
    // Every piece between two of them once.
    for next in [ways[0], ways[2]].into_iter().flatten() {
        for up in RAILS {
            let up = Vec3::new(0.0, up, 0.0);
            bar(faces, at + up, foot(next) + up, RAIL);
        }
    }
}

/// A square bar between two places.
fn bar(faces: &mut Faces, from: Vec3, to: Vec3, half: f32) {
    let along = to - from;
    let (a, b) = if along.y.abs() > along.x.abs() + along.z.abs() {
        (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0))
    } else {
        let aside = Vec3::new(along.z, 0.0, along.x).normalized();
        (Vec3::new(0.0, 1.0, 0.0), aside)
    };
    let long = along.length();
    for (out, side) in [(a, b), (a * -1.0, b), (b, a), (b * -1.0, a)] {
        let (out, side) = (out * half, side * half);
        let corners = [
            from + out - side,
            to + out - side,
            to + out + side,
            from + out + side,
        ];
        let wide = half * 2.0;
        let uv = [[0.0, 0.0], [0.0, long], [wide, long], [wide, 0.0]];
        faces.quad(Material::Planks, corners, Some(uv), out, Lit::Shadowed);
    }
    if a.y == 0.0 {
        let (a, b) = (a * half, b * half);
        let top = [to - a - b, to + a - b, to + a + b, to - a + b];
        faces.quad(Material::Planks, top, None, along, Lit::Shadowed);
    }
}
