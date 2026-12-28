//! Which of the things that stand around in a level are near a line across it.

use super::{BLOCK_SIZE, Cell};
use crate::utils::vec3::Vec3;

/// How wide the squares are by which they are found, in metres.
const SQUARE: f32 = 8.0;

#[derive(Clone, Debug, PartialEq)]
pub struct Scattered {
    /// How many squares there are along x and z.
    size: [i32; 2],
    /// The numbers of those that reach into a square.
    squares: Vec<Vec<u16>>,
}

impl Scattered {
    pub fn new([x, _, z]: Cell) -> Self {
        let size = [x, z].map(|n| (n as f32 * BLOCK_SIZE / SQUARE) as i32 + 1);
        Self {
            size,
            squares: vec![Vec::new(); (size[0] * size[1]) as usize],
        }
    }

    /// One more, that reaches so far to every side.
    pub fn add(&mut self, number: u16, middle: Vec3, wide: f32) {
        let squares = |middle: f32, size: i32| {
            let [low, high] = [middle - wide, middle + wide].map(|n| (n / SQUARE).floor() as i32);
            low.clamp(0, size - 1)..=high.clamp(0, size - 1)
        };
        for z in squares(middle.z, self.size[1]) {
            for x in squares(middle.x, self.size[0]) {
                self.squares[(z * self.size[0] + x) as usize].push(number);
            }
        }
    }

    /// Those in each square on a straight way that has any, and how far from its start that is, one
    /// square after the other. Some are in more than one.
    pub fn along(&self, from: Vec3, direction: Vec3) -> impl Iterator<Item = (f32, &[u16])> + '_ {
        let [mut x, mut z] = [from.x, from.z].map(|n| (n / SQUARE).floor() as i32);
        let next = |at: i32, from: f32, way: f32| match way {
            0.0 => f32::INFINITY,
            _ => (((at + i32::from(way > 0.0)) as f32 * SQUARE - from) / way).max(0.0),
        };
        let mut away = 0.0;
        let [wide, long] = self.size;
        let mut is_over = false;
        std::iter::from_fn(move || {
            while !is_over {
                // Whoever has left them behind does not come back.
                let is_gone = |at: i32, size: i32, way: f32| {
                    (at < 0 && way <= 0.0) || (at >= size && way >= 0.0)
                };
                if is_gone(x, wide, direction.x) || is_gone(z, long, direction.z) {
                    return None;
                }
                let here = (0..wide).contains(&x) && (0..long).contains(&z);
                let here = here.then(|| &self.squares[(z * wide + x) as usize]);
                let began = away;
                let (at_x, at_z) = (next(x, from.x, direction.x), next(z, from.z, direction.z));
                away = at_x.min(at_z);
                is_over = !away.is_finite();
                if at_x < at_z {
                    x += if direction.x > 0.0 { 1 } else { -1 };
                } else {
                    z += if direction.z > 0.0 { 1 } else { -1 };
                }
                if let Some(here) = here.filter(|here| !here.is_empty()) {
                    return Some((began, here.as_slice()));
                }
            }
            None
        })
    }
}
