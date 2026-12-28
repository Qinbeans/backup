//! Building on even ground, in blocks from a corner of whatever is built.

use crate::level::{BLOCK_SIZE, Block, Cell, Container, Level};
use crate::utils::angle::Turn;
use crate::utils::vec3::Vec3;

pub struct Site<'a> {
    pub level: &'a mut Level,
    pub at: Cell,
}

impl Site<'_> {
    /// Blocks from a corner on, so many along x, up and along z.
    pub fn fill(&mut self, from: Cell, size: Cell, block: Block) {
        let from = [0, 1, 2].map(|i| self.at[i] + from[i]);
        let to = [0, 1, 2].map(|i| from[i] + size[i]);
        self.level.fill(from, to, block);
    }

    /// Four walls one block thick, with air between them.
    pub fn walls(&mut self, from: Cell, [wide, high, deep]: Cell, block: Block) {
        self.fill(from, [wide, high, deep], block);
        let [x, y, z] = from;
        self.fill([x + 1, y, z + 1], [wide - 2, high, deep - 2], Block::Air);
    }

    /// Where somebody goes in, 2 m high and so wide along x and z.
    pub fn door(&mut self, from: Cell, [wide, deep]: [i32; 2]) {
        self.fill(from, [wide, 4, deep], Block::Air);
    }

    /// From a metre above the floor on, a metre high.
    pub fn window(&mut self, [x, y, z]: Cell, [wide, deep]: [i32; 2]) {
        self.fill([x, y + 2, z], [wide, 2, deep], Block::Air);
    }

    /// Up along z from the first step to so many blocks above it, towards the smaller z.
    pub fn stairs(&mut self, [x, y, z]: Cell, [wide, high]: [i32; 2], block: Block) {
        for i in 0..high {
            self.fill([x, y, z - i], [wide, i + 1, 1], block);
        }
    }

    /// Something to be searched, as large as its blocks.
    pub fn search(&mut self, kind: &'static str, from: Cell, size: Cell, block: Block) {
        self.fill(from, size, block);
        let [wide, _, deep] = size;
        let middle = [
            (self.at[0] + from[0]) as f32 + wide as f32 / 2.0,
            (self.at[1] + from[1]) as f32,
            (self.at[2] + from[2]) as f32 + deep as f32 / 2.0,
        ];
        let [x, y, z] = middle.map(|n| n * BLOCK_SIZE);
        let along_x = wide > deep;
        let measures = [wide.min(deep), wide.max(deep)].map(|n| n as f32 * BLOCK_SIZE);
        let facing = Turn::from_degrees(if along_x { 90.0 } else { 0.0 });
        let one = Container::new(kind, Vec3::new(x, y, z), measures, facing);
        self.level.containers.push(one);
    }

    /// A sign so many blocks above the ground, on the front of a wall that looks south, and a frame
    /// around it. Its picture is 8 blocks wide and 2 high, and lies as [`Self::sign_at`] says.
    pub fn sign(&mut self, [x, y, z]: Cell, block: Block, frame: Block) {
        self.fill([x - 1, y - 1, z], [10, 4, 1], frame);
        self.fill([x, y, z], [8, 2, 1], block);
    }

    /// The place nearest to one, going up and to larger x, where the picture of a sign begins.
    pub fn sign_at(&self, [x, y, z]: Cell) -> Cell {
        let x = x + (-(self.at[0] + x)).rem_euclid(8);
        let y = y + (self.at[1] + y + 1).rem_euclid(2);
        [x, y, z]
    }
}
