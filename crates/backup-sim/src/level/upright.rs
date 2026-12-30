//! What bodies run into that is finer than blocks: trunks and spruces, which are round, and cars,
//! which are oblong and stand any way around.

use super::tree::{Tree, TreeKind};
use super::{BLOCK_SIZE, Cell};
use crate::utils::angle::Turn;
use crate::utils::vec3::Vec3;

/// A spruce is dense down to the ground. One can push its outermost twigs aside.
const SPRUCE: f32 = 0.75;

/// Something that stands upright. It is as thick all the way up, or whoever falls down
/// beside it would land on it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Upright {
    /// Its middle, at its foot.
    pub foot: Vec3,
    pub top: f32,
    /// How far it reaches to every side of what is inside it: a line down its middle if it is
    /// round, or an oblong.
    pub thick: f32,
    pub oblong: Option<Oblong>,
}

/// A rectangle on the ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Oblong {
    /// Half as wide, and half as long.
    pub half: [f32; 2],
    /// Which way it is long, one long.
    pub ahead: Vec3,
}

impl Oblong {
    /// The place in it that is the nearest to one so far from its middle, seen from there.
    fn nearest(&self, away: Vec3) -> Vec3 {
        let right = Vec3::new(-self.ahead.z, 0.0, self.ahead.x);
        let [wide, long] = self.half;
        let aside = away.dot(right).clamp(-wide, wide);
        let along = away.dot(self.ahead).clamp(-long, long);
        right * aside + self.ahead * along
    }
}

impl Upright {
    /// An oblong of this width and length that is long in the direction of a turn.
    pub fn oblong(foot: Vec3, top: f32, [wide, long]: [f32; 2], facing: Turn) -> Self {
        let (sin, cos) = facing.sin_cos();
        let oblong = Oblong {
            half: [wide / 2.0, long / 2.0],
            ahead: Vec3::new(sin, 0.0, -cos),
        };
        Self {
            foot,
            top,
            thick: 0.0,
            oblong: Some(oblong),
        }
    }

    /// Whether it is as high up as something from `low` to `high`.
    pub fn is_beside(&self, low: f32, high: f32) -> bool {
        low < self.top && high >= self.foot.y
    }

    /// From what is inside it to a place, along the ground. For something round that is a line
    /// down its middle.
    pub fn out_to(&self, at: Vec3) -> Vec3 {
        let away = Vec3::new(at.x - self.foot.x, 0.0, at.z - self.foot.z);
        match &self.oblong {
            Some(oblong) => away - oblong.nearest(away),
            None => away,
        }
    }

    /// The place inside it that a body there runs into, at its foot.
    pub fn nearest(&self, at: Vec3) -> Vec3 {
        let Some(oblong) = &self.oblong else {
            return self.foot;
        };
        let away = Vec3::new(at.x - self.foot.x, 0.0, at.z - self.foot.z);
        self.foot + oblong.nearest(away)
    }

    /// Whether somebody there stands on it, as far as their feet reach.
    pub fn is_over(&self, at: Vec3) -> bool {
        self.out_to(at).length() <= self.thick + WIDEST
    }

    /// How far it reaches from its middle at most, in metres.
    fn reach(&self) -> f32 {
        let corner = self.oblong.map_or(0.0, |oblong| {
            let [wide, long] = oblong.half;
            (wide * wide + long * long).sqrt()
        });
        self.thick + corner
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
        let reach = one.reach() + WIDEST;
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
            oblong: None,
        };
        // As thick as it is drawn where it comes out of the ground.
        let trunk = BLOCK_SIZE / 2.0;
        match self.kind {
            TreeKind::Log { .. } => Vec::new(),
            TreeKind::Spruce | TreeKind::Bush => vec![part(0, self.size, SPRUCE)],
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
