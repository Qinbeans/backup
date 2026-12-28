//! Which corners have room for a body, by height.

use super::net::Place;
use super::{BESIDE_IT, Body};
use crate::level::{BLOCK_SIZE, Cell, Level};
use crate::utils::vec3::Vec3;

pub struct Grounds<'a> {
    level: &'a Level,
    /// Which blocks are solid, a bit for each, column by column from the bottom up.
    solid: Vec<u64>,
    /// How many numbers a column takes.
    words: usize,
    /// Blocks that it needs above its feet.
    high: i32,
    /// How much room it needs beside its middle, in metres.
    wide: f32,
}

impl<'a> Grounds<'a> {
    pub fn new(level: &'a Level, body: Body) -> Self {
        let high = (body.height / BLOCK_SIZE).floor() as i32 + 1;
        let wide = body.half_width + BESIDE_IT;
        let [sx, sy, sz] = level.size();
        let words = (sy as usize).div_ceil(64);
        let mut solid = vec![0; (sx * sz) as usize * words];
        for (low, end, same) in level.cubes() {
            if same.is_some_and(|block| !block.is_solid()) {
                continue;
            }
            for (z, x) in (low[2]..end[2]).flat_map(|z| (low[0]..end[0]).map(move |x| (z, x))) {
                let mut bits = 0u64;
                for y in low[1]..end[1] {
                    let is_solid = same.is_some() || level.block([x, y, z]).is_solid();
                    bits |= u64::from(is_solid) << (y % 64);
                }
                solid[(z * sx + x) as usize * words + low[1] as usize / 64] |= bits;
            }
        }
        Self {
            level,
            solid,
            words,
            high,
            wide,
        }
    }

    fn is_block(&self, [x, y, z]: Cell) -> bool {
        let [sx, sy, sz] = self.level.size();
        if !(0..sx).contains(&x) || !(0..sy).contains(&y) || !(0..sz).contains(&z) {
            return self.level.block([x, y, z]).is_solid();
        }
        let column = (z * sx + x) as usize * self.words;
        self.solid[column + y as usize / 64] >> (y % 64) & 1 == 1
    }

    /// Whether any of the four blocks around a corner is solid, or a tree is too near.
    fn is_solid(&self, (x, z): (i32, i32), y: i32) -> bool {
        let around = [(x - 1, z - 1), (x, z - 1), (x - 1, z), (x, z)];
        let mut around = around.into_iter();
        around.any(|(x, z)| self.is_block([x, y, z])) || {
            let at = Vec3::new(x as f32, y as f32, z as f32) * BLOCK_SIZE;
            self.level.uprights.near(at).iter().any(|tree| {
                let (out, apart) = (tree.out_to(at), tree.thick + self.wide);
                // Half way to the next corner, across a block, one is nearer to it than at both.
                let nearer = BLOCK_SIZE * BLOCK_SIZE / 2.0;
                tree.is_beside(at.y, at.y) && out.dot(out) < apart * apart + nearer
            })
        }
    }

    pub fn is_free(&self, corner: (i32, i32), feet: i32) -> bool {
        (feet..feet + self.high).all(|y| !self.is_solid(corner, y))
    }

    pub fn places(&self, (x, z): (i32, i32)) -> impl Iterator<Item = Place> {
        let top = self.level.size()[1];
        let mut free = if self.is_solid((x, z), top) {
            0
        } else {
            self.high
        };
        let mut all = Vec::new();
        // From the top down, counting how much room there is above.
        for y in (-1..top).rev() {
            if !self.is_solid((x, z), y) {
                free += 1;
                continue;
            }
            if free >= self.high {
                all.push(Place {
                    x: x as i16,
                    y: (y + 1) as i16,
                    z: z as i16,
                });
            }
            free = 0;
        }
        all.into_iter().rev()
    }
}
