//! How much of the light outdoors gets into rooms. It gets around corners, but not far.

use backup_sim::level::{BLOCK_SIZE, Cell, Level};
use backup_sim::utils::vec3::Vec3;

/// So many blocks from the open it is still as bright as there, and so many from it there is
/// nothing left.
const NEAR: i32 = 3;
const FAR: i32 = 18;

pub struct Daylight {
    size: Cell,
    /// For each cell, from 0 to 255. Where nobody can see through, there is none.
    cells: Vec<u8>,
}

impl Daylight {
    pub fn of(level: &Level) -> Self {
        let size = level.size();
        let [wide, high, long] = size;
        let mut all = Self {
            size,
            cells: vec![0; level.blocks().count()],
        };
        let is_open = |cell: Cell| {
            let block = level.block(cell);
            level.is_inside(cell) && (block.is_tree() || !block.stops_sight())
        };
        let mut edge = Vec::new();
        for (x, z) in (0..wide).flat_map(|x| (0..long).map(move |z| (x, z))) {
            for y in (0..high).rev().take_while(|y| is_open([x, *y, z])) {
                all.set([x, y, z], 255);
                edge.push([x, y, z]);
            }
        }
        // From there on, one block further each time.
        for step in 1..FAR {
            let left = (FAR - step.max(NEAR)) * 255 / (FAR - NEAR);
            let mut next = Vec::new();
            for [x, y, z] in edge {
                for [dx, dy, dz] in [
                    [1, 0, 0],
                    [-1, 0, 0],
                    [0, 1, 0],
                    [0, -1, 0],
                    [0, 0, 1],
                    [0, 0, -1],
                ] {
                    let cell = [x + dx, y + dy, z + dz];
                    if is_open(cell) && all.get(cell) == Some(0) {
                        all.set(cell, left as u8);
                        next.push(cell);
                    }
                }
            }
            edge = next;
        }
        all
    }

    fn index(&self, [x, y, z]: Cell) -> Option<usize> {
        let [wide, high, long] = self.size;
        let inside = (0..wide).contains(&x) && (0..high).contains(&y) && (0..long).contains(&z);
        inside.then(|| ((y * long + z) * wide + x) as usize)
    }

    fn get(&self, cell: Cell) -> Option<u8> {
        self.cells.get(self.index(cell)?).copied()
    }

    fn set(&mut self, cell: Cell, much: u8) {
        if let Some(index) = self.index(cell) {
            self.cells[index] = much;
        }
    }

    /// How much there is at a place, from 0 to 1. On a wall it is that of the room before it.
    pub fn at(&self, point: Vec3) -> f32 {
        let at = [0, 1, 2].map(|axis| point[axis] / BLOCK_SIZE - 0.5);
        let low = at.map(|n| n.floor() as i32);
        let (mut sum, mut share) = (0.0, 0.0);
        for corner in 0..8 {
            let away = [corner & 1, corner >> 1 & 1, corner >> 2];
            let cell: Cell = std::array::from_fn(|i| low[i] + away[i]);
            let near = |i: usize| 1.0 - (at[i] - cell[i] as f32).abs();
            let much = near(0) * near(1) * near(2);
            // Beyond the level it is as bright as outdoors.
            let light = f32::from(self.get(cell).unwrap_or(255));
            if light > 0.0 {
                sum += light * much;
                share += much;
            }
        }
        // Where there is no light at all there is nothing to share.
        let dark = 1.0 - share;
        let around = if share > 0.0 { sum / share } else { 0.0 };
        if dark > 0.99 { 0.0 } else { around / 255.0 }
    }
}

#[cfg(test)]
mod tests {
    use backup_sim::level::Block;

    use super::*;

    #[test]
    fn it_gets_into_a_doorway_and_not_down_a_corridor() {
        let mut level = Level::filled([40, 8, 9], Block::Air);
        level.has_sky = true;
        level.fill([4, 0, 0], [40, 8, 9], Block::Concrete);
        level.fill([4, 1, 3], [36, 6, 6], Block::Air);
        let day = Daylight::of(&level);
        let at = |x: f32| day.at(Vec3::new(x, 1.5, 2.25));
        assert_eq!(at(1.0), 1.0);
        assert!(at(3.0) > 0.8);
        assert!((0.2..0.8).contains(&at(7.0)), "{}", at(7.0));
        assert_eq!(at(14.0), 0.0);
        assert!((1..34).all(|i| at(i as f32 / 2.0) <= at(i as f32 / 2.0 - 0.5)));
    }
}
