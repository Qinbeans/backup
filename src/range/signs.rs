//! How far away the boards are, in large numbers on plates by the walls.

use anyhow::Result;
use beam::{Camera3D, Manager, Mesh3D};

use super::lane;
use crate::content::pack::Board;
use crate::menus::stash::digits;
use crate::render::shaders::WorldShader;
use crate::render::view::vector;
use crate::render::voxel::Shade;
use crate::render::voxel::boxes::{self, Part};

const PAINT: Shade = [214, 208, 190];
const PLATE: Shade = [40, 46, 44];
/// How large a voxel is of one at no distance, and how much more for each metre. From afar they
/// would be too small to read.
const VOXEL: f32 = 0.07;
const GROWS: f32 = 0.002;
/// Larger ones would hide those behind them.
const LARGEST: f32 = 0.3;
/// The size of a digit, and from one to the next.
const HIGH: i32 = 5;
const NEXT: i32 = 4;

pub struct Signs {
    _all: Vec<Mesh3D>,
}

/// How many voxels the plate of a number is wide.
fn wide(number: u16) -> i32 {
    number.to_string().len() as i32 * NEXT + 1
}

/// A number as one sees it who looks along x: to the right is z.
fn parts(number: u16) -> Vec<Part> {
    let digits: Vec<u8> = number
        .to_string()
        .bytes()
        .map(|digit| digit - b'0')
        .collect();
    let wide = wide(number);
    let mut parts: Vec<Part> = vec![([1, 0, 0], [2, HIGH + 2, wide], PLATE)];
    for (digit, at) in digits.into_iter().zip(0..) {
        for part in digits::shape(digit) {
            let [z, y, wide, high] = part.map(i32::from);
            let (z, top) = (at * NEXT + 1 + z, 1 + HIGH - y);
            parts.push(([0, top - high, z], [2, top, z + wide], PAINT));
        }
    }
    parts
}

impl Signs {
    pub fn new(
        boards: &[Board],
        camera: &Camera3D,
        shader: &WorldShader,
        manager: &Manager,
    ) -> Result<Self> {
        let one = |(i, board): (usize, &Board)| {
            let number = board.away.round() as u16;
            let name = format!("sign {number}");
            let voxel = (VOXEL + board.away * GROWS).min(LARGEST);
            let mesh = boxes::closed(&parts(number), voxel).upload()?;
            let size = [wide(number), HIGH + 2].map(|n| n as f32 * voxel);
            // By turns, so that one sees each of them past the others.
            let at = lane::by_wall(board, i % 2 == 1, size);
            let mesh = Mesh3D::new(manager, &name, &name, mesh, vector(at));
            mesh.set_shader(&shader.shader);
            camera.add(&mesh);
            Ok(mesh)
        };
        let all = boards.iter().enumerate().map(one).collect::<Result<_>>()?;
        Ok(Self { _all: all })
    }
}
