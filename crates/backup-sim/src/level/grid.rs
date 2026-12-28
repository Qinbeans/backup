use super::Block;
use crate::utils::vec3::Vec3;

/// The edge of a block, in metres. A power of two, so corners have exact coordinates.
pub const BLOCK_SIZE: f32 = 0.5;

/// A block's place in a level, along x, y (up) and z.
pub type Cell = [i32; 3];

/// Where enemies come from.
#[derive(Clone, Debug, PartialEq)]
pub struct Arrivals {
    /// The places for it, on the ground. Without any, they come from everywhere.
    pub places: Vec<Vec3>,
    /// How far at least from the player, in metres.
    pub near: f32,
    /// How far at most they should have to walk to get there.
    pub far: f32,
}

impl Default for Arrivals {
    fn default() -> Self {
        Self {
            places: Vec::new(),
            near: 5.0,
            far: 45.0,
        }
    }
}

/// A level: a box of blocks with one corner at the origin.
#[derive(Clone, Debug, PartialEq)]
pub struct Level {
    size: Cell,
    blocks: Vec<Block>,
    /// Where a player's feet start.
    pub spawn: Vec3,
    pub arrivals: Arrivals,
}

impl Level {
    /// A level of nothing but `block`.
    pub fn filled(size: Cell, block: Block) -> Self {
        assert!(
            size.iter().all(|&n| n > 0),
            "a level needs a size: {size:?}"
        );
        let count = size.iter().map(|&n| n as usize).product();
        Self {
            size,
            blocks: vec![block; count],
            spawn: Vec3::ZERO,
            arrivals: Arrivals::default(),
        }
    }

    pub fn size(&self) -> Cell {
        self.size
    }

    fn index(&self, [x, y, z]: Cell) -> Option<usize> {
        let [sx, sy, sz] = self.size;
        let inside = (0..sx).contains(&x) && (0..sy).contains(&y) && (0..sz).contains(&z);
        inside.then(|| ((y * sz + z) * sx + x) as usize)
    }

    /// The block in a cell. Around the level there is solid concrete.
    pub fn block(&self, cell: Cell) -> Block {
        self.index(cell).map_or(Block::Concrete, |i| self.blocks[i])
    }

    /// The block around a place, in metres.
    pub fn block_at(&self, at: Vec3) -> Block {
        self.block([0, 1, 2].map(|axis| (at[axis] / BLOCK_SIZE).floor() as i32))
    }

    /// # Panics
    /// If the cell is outside the level.
    pub fn set(&mut self, cell: Cell, block: Block) {
        let index = self.index(cell);
        self.blocks[index.unwrap_or_else(|| panic!("{cell:?} is outside the level"))] = block;
    }

    /// Fill the cells from `low` up to, but not including, `high`.
    pub fn fill(&mut self, low: Cell, high: Cell, block: Block) {
        for cell in cells(low, high) {
            self.set(cell, block);
        }
    }

    /// Every cell and what is in it.
    pub fn blocks(&self) -> impl Iterator<Item = (Cell, Block)> + '_ {
        cells([0; 3], self.size).map(|cell| (cell, self.block(cell)))
    }
}

/// The cells from `low` up to, but not including, `high`.
fn cells(low: Cell, high: Cell) -> impl Iterator<Item = Cell> {
    (low[1]..high[1]).flat_map(move |y| {
        (low[2]..high[2]).flat_map(move |z| (low[0]..high[0]).map(move |x| [x, y, z]))
    })
}
