use super::car::Hull;
use super::cells::Cells;
use super::scattered::Scattered;
use super::{Block, Car, Clouds, Container, Shape, Surface, Tree, TreeKind, Upright, Uprights};
use crate::utils::vec3::Vec3;

/// The edge of a block, in metres. A power of two, so corners have exact coordinates.
pub const BLOCK_SIZE: f32 = 0.5;

/// How far the land around a level goes on for shots, in blocks.
const BEYOND: i32 = 60;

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
    /// Whoever knows of nobody looks around so near the player, or anywhere.
    pub around: Option<f32>,
}

impl Default for Arrivals {
    fn default() -> Self {
        Self {
            places: Vec::new(),
            near: 5.0,
            far: 45.0,
            around: None,
        }
    }
}

/// A level: a box of blocks with one corner at the origin.
#[derive(Clone, Debug, PartialEq)]
pub struct Level {
    cells: Cells<Block>,
    /// Where a player's feet start.
    pub spawn: Vec3,
    pub arrivals: Arrivals,
    /// A place that belongs to somebody, and how far around it no way out opens, in metres.
    pub guarded: Option<(Vec3, f32)>,
    /// Heights from which one sees far, to watch from.
    pub lookouts: Vec<Vec3>,
    /// Whether there is nothing above it. Around it, there still is.
    pub has_sky: bool,
    /// Whether the land goes on around it as it is at its edge. Otherwise it is walled in.
    pub goes_on: bool,
    /// What its blocks of bark and needles are parts of, to draw it.
    pub trees: Vec<Tree>,
    /// Pieces of rails on the ground, each from one sleeper to the next, to draw them. They are too low for
    /// anybody to notice.
    pub tracks: Vec<[Vec3; 2]>,
    /// Those that stand in it. They fill no blocks.
    pub cars: Vec<Car>,
    /// What can be searched. Each keeps its number.
    pub containers: Vec<Container>,
    /// How high the still water of a lake stands, in metres.
    pub lake: Option<f32>,
    /// What drifts over a mountain, where there is one.
    pub clouds: Option<Clouds>,
    /// What stops shots and sight in place of those blocks, for each tree.
    pub(super) shapes: Vec<Shape>,
    pub(super) scattered: Scattered,
    /// The same for each car.
    pub(super) hulls: Vec<Hull>,
    /// And what keeps bodies out in place of trees, but for logs, and of cars.
    pub(super) uprights: Uprights,
}

impl Level {
    /// A level of nothing but `block`.
    pub fn filled(size: Cell, block: Block) -> Self {
        assert!(
            size.iter().all(|&n| n > 0),
            "a level needs a size: {size:?}"
        );
        Self {
            cells: Cells::filled(size, block),
            spawn: Vec3::ZERO,
            arrivals: Arrivals::default(),
            guarded: None,
            lookouts: Vec::new(),
            has_sky: false,
            goes_on: false,
            trees: Vec::new(),
            tracks: Vec::new(),
            cars: Vec::new(),
            containers: Vec::new(),
            lake: None,
            clouds: None,
            shapes: Vec::new(),
            scattered: Scattered::new(size),
            hulls: Vec::new(),
            uprights: Uprights::new(size),
        }
    }

    /// Whether a place is near one that belongs to somebody.
    pub fn is_guarded(&self, at: Vec3) -> bool {
        self.guarded
            .is_some_and(|(middle, around)| (at - middle).length() < around)
    }

    pub fn size(&self) -> Cell {
        self.cells.size()
    }

    pub fn is_inside(&self, cell: Cell) -> bool {
        self.cells.is_inside(cell)
    }

    /// The block in a cell. Around the level there is solid concrete, but for the sky and for
    /// land that goes on.
    pub fn block(&self, cell: Cell) -> Block {
        self.cells.get(cell).unwrap_or_else(|| match cell {
            _ if self.is_sky(cell) => Block::Air,
            [x, y, z] if self.goes_on && y >= 0 => {
                let [sx, _, sz] = self.size();
                self.block([x.clamp(0, sx - 1), y, z.clamp(0, sz - 1)])
            }
            _ => Block::Concrete,
        })
    }

    /// Whether a cell is so far out on the land around it that nothing there matters.
    pub(super) fn is_beyond(&self, [x, _, z]: Cell) -> bool {
        let [sx, _, sz] = self.size();
        let out = |n: i32, size: i32| (-n).max(n - size) > BEYOND;
        self.goes_on && (out(x, sx) || out(z, sz))
    }

    /// Whether there is only sky from here on up.
    pub fn is_sky(&self, cell: Cell) -> bool {
        self.has_sky && cell[1] >= self.size()[1]
    }

    /// Put a tree where nothing else is.
    pub fn plant(&mut self, tree: Tree) {
        for (cell, block) in tree.blocks() {
            if self.cells.get(cell) == Some(Block::Air) {
                self.cells.set(cell, block);
            }
        }
        let shape = Shape::of(&tree);
        let (middle, wide) = shape.around();
        self.scattered.add(self.shapes.len() as u16, middle, wide);
        self.shapes.push(shape);
        for one in tree.uprights() {
            self.uprights.add(one);
        }
        self.trees.push(tree);
    }

    /// Leave a car there, which can be searched.
    pub fn park(&mut self, car: Car) {
        self.hulls.push(Hull::of(&car));
        for one in car.uprights() {
            self.uprights.add(one);
        }
        self.containers.push(Container::of_car(&car));
        self.cars.push(car);
    }

    /// What somebody steps on whose feet are a little above this place.
    pub fn surface(&self, under: Vec3) -> Surface {
        let block = self.block_at(under);
        let is_car = |one: &Upright| {
            one.oblong.is_some() && one.is_beside(under.y, under.y) && one.is_over(under)
        };
        match block {
            Block::Air if self.uprights.near(under).iter().any(is_car) => Surface::Metal,
            _ => block.surface(),
        }
    }

    /// Whether a cell is a part of a standing tree, which is round and does not fill it.
    pub(super) fn is_round(&self, cell: Cell) -> bool {
        let is_log = |tree: &Tree| {
            let TreeKind::Log { along_x, thick } = tree.kind else {
                return false;
            };
            let long = if along_x {
                [tree.size, thick, thick]
            } else {
                [thick, thick, tree.size]
            };
            (0..3).all(|i| (0..long[i]).contains(&(cell[i] - tree.foot[i])))
        };
        self.block(cell).is_tree() && !self.trees.iter().any(is_log)
    }

    /// The block around a place, in metres.
    pub fn block_at(&self, at: Vec3) -> Block {
        self.block([0, 1, 2].map(|axis| (at[axis] / BLOCK_SIZE).floor() as i32))
    }

    /// # Panics
    /// If the cell is outside the level.
    pub fn set(&mut self, cell: Cell, block: Block) {
        assert!(self.cells.set(cell, block), "{cell:?} is outside the level");
    }

    /// Fill the cells from `low` up to, but not including, `high`.
    ///
    /// # Panics
    /// If any is outside the level.
    pub fn fill(&mut self, low: Cell, high: Cell, block: Block) {
        let is_none = (0..3).any(|axis| low[axis] >= high[axis]);
        let is_inside = self.is_inside(low) && self.is_inside(high.map(|n| n - 1));
        assert!(
            is_none || is_inside,
            "{low:?} to {high:?} is outside the level"
        );
        self.cells.fill(low, high, block);
    }

    /// Every cell and what is in it.
    pub fn blocks(&self) -> impl Iterator<Item = (Cell, Block)> + '_ {
        cells([0; 3], self.size()).map(|cell| (cell, self.block(cell)))
    }

    /// The same without those of large cubes that are nothing but air, in some other order.
    pub fn filled_blocks(&self) -> impl Iterator<Item = (Cell, Block)> + '_ {
        let cubes = self.cells.cubes();
        let cubes = cubes.filter(|(_, _, same)| *same != Some(Block::Air));
        cubes.flat_map(|(low, end, _)| cells(low, end).map(|cell| (cell, self.block(cell))))
    }

    /// What is in the cube that begins at a cell, if that is the same all over.
    pub fn same(&self, corner: Cell) -> Option<Block> {
        self.cells.same(corner)
    }

    /// Cubes of cells from their lowest up to their end, and what is in each if that is the same
    /// all over.
    pub fn cubes(&self) -> impl Iterator<Item = (Cell, Cell, Option<Block>)> + '_ {
        self.cells.cubes()
    }
}

/// The cells from `low` up to, but not including, `high`.
fn cells(low: Cell, high: Cell) -> impl Iterator<Item = Cell> {
    (low[1]..high[1]).flat_map(move |y| {
        (low[2]..high[2]).flat_map(move |z| (low[0]..high[0]).map(move |x| [x, y, z]))
    })
}
