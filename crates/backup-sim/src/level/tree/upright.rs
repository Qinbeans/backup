//! What bodies run into: a trunk is round, and so is a spruce.

use super::{Tree, TreeKind};
use crate::level::{BLOCK_SIZE, Cell};
use crate::utils::vec3::Vec3;

/// A spruce is dense down to the ground. One can push its outermost twigs aside.
const SPRUCE: f32 = 0.75;

/// Something round that stands upright. It is as thick all the way up, or whoever falls down
/// beside it would land on it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Upright {
    /// Its middle, at its foot.
    pub foot: Vec3,
    pub top: f32,
    pub thick: f32,
}

impl Upright {
    /// Whether it is as high up as something from `low` to `high`.
    pub fn is_beside(&self, low: f32, high: f32) -> bool {
        low < self.top && high >= self.foot.y
    }

    /// From its middle to a place, along the ground.
    pub fn out_to(&self, at: Vec3) -> Vec3 {
        Vec3::new(at.x - self.foot.x, 0.0, at.z - self.foot.z)
    }
}

/// How wide the squares are by which they are found, in metres.
const SQUARE: f32 = 4.0;
/// The widest body, from its middle.
const WIDEST: f32 = BLOCK_SIZE;

/// All that stand in a level, by where they are.
#[derive(Clone, Debug, PartialEq)]
pub struct Uprights {
    /// How many squares there are along x.
    wide: usize,
    /// What a body with its middle in a square can touch.
    squares: Vec<Vec<Upright>>,
}

impl Uprights {
    pub fn new([x, _, z]: Cell) -> Self {
        let [wide, deep] = [x, z].map(|n| (n as f32 * BLOCK_SIZE / SQUARE) as usize + 1);
        Self {
            wide,
            squares: vec![Vec::new(); wide * deep],
        }
    }

    pub fn add(&mut self, one: Upright) {
        let reach = one.thick + WIDEST;
        let deep = self.squares.len() / self.wide;
        let from_to = |middle: f32, most: usize| {
            let [low, high] = [middle - reach, middle + reach].map(|n| (n / SQUARE) as usize);
            low..=high.min(most - 1)
        };
        for z in from_to(one.foot.z, deep) {
            for x in from_to(one.foot.x, self.wide) {
                self.squares[z * self.wide + x].push(one);
            }
        }
    }

    /// Those that a body there may touch.
    pub fn near(&self, at: Vec3) -> &[Upright] {
        let [x, z] = [at.x, at.z].map(|n| (n / SQUARE) as usize);
        let i = (x < self.wide).then_some(z * self.wide + x);
        i.and_then(|i| self.squares.get(i))
            .map_or(&[], Vec::as_slice)
    }
}

impl Tree {
    /// All of it that stands. A log has nothing that does, and keeps bodies out with its blocks.
    pub fn uprights(&self) -> Vec<Upright> {
        let [x, y, z] = self.foot.map(|n| n as f32);
        let part = |low: i32, high: i32, thick: f32| Upright {
            foot: Vec3::new(x + 0.5, y + low as f32, z + 0.5) * BLOCK_SIZE,
            top: (y + high as f32) * BLOCK_SIZE,
            thick,
        };
        // As thick as it is drawn where it comes out of the ground.
        let trunk = BLOCK_SIZE / 2.0;
        match self.kind {
            TreeKind::Log { .. } => Vec::new(),
            TreeKind::Spruce => vec![part(0, self.size, SPRUCE)],
            TreeKind::Dead | TreeKind::Post => vec![part(0, self.size, trunk)],
            TreeKind::Pine => {
                let crown = self.crown().map_or(self.size, |(from, _)| from);
                let branches = (crown..self.size).map(|up| {
                    let wide = self.reach(up as f32) * BLOCK_SIZE;
                    part(up, up + 1, wide.max(trunk))
                });
                std::iter::once(part(0, crown, trunk))
                    .chain(branches)
                    .collect()
            }
        }
    }
}
