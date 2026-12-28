//! How much of the light outdoors gets into rooms. It gets around corners, but not far.

use backup_sim::level::cells::{CUBE, Cells};
use backup_sim::level::{BLOCK_SIZE, Block, Cell, Level};
use backup_sim::utils::vec3::Vec3;

/// So many blocks from the open it is still as bright as there, and so many from it there is
/// nothing left.
const NEAR: i32 = 3;
const FAR: i32 = 18;

pub struct Daylight {
    size: Cell,
    /// For each column how high the lowest cell is that has only the sky above it.
    open: Vec<i32>,
    /// For each cell below that, from 0 to 255. Where nobody can see through, there is none.
    cells: Cells<u8>,
}

impl Daylight {
    pub fn of(level: &Level) -> Self {
        let size = level.size();
        let [wide, high, long] = size;
        let is_open = |cell: Cell| {
            let block = level.block(cell);
            level.is_inside(cell) && (block.is_tree() || !block.stops_sight())
        };
        // Nothing but air is above that, over so many columns.
        let squares = wide.div_euclid(CUBE) + 1;
        let mut tops = vec![0; (squares * (long.div_euclid(CUBE) + 1)) as usize];
        for (low, end, same) in level.cubes() {
            if same != Some(Block::Air) {
                let square = low[2] / CUBE * squares + low[0] / CUBE;
                tops[square as usize] = tops[square as usize].max(end[1]);
            }
        }
        let columns = (0..long).flat_map(|z| (0..wide).map(move |x| (x, z)));
        let open = columns.clone().map(|(x, z)| {
            let top = tops[(z / CUBE * squares + x / CUBE) as usize];
            let mut down = (0..top).rev();
            down.find(|y| !is_open([x, *y, z])).map_or(0, |y| y + 1)
        });
        let mut all = Self {
            size,
            open: open.collect(),
            cells: Cells::filled(size, 0),
        };
        // Where it gets in: beside whatever has no sky above it.
        let mut edge = Vec::new();
        for (x, z) in columns {
            let here = all.open[(z * wide + x) as usize];
            for [dx, dz] in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
                let beside = [x + dx, 0, z + dz];
                if level.is_inside(beside) {
                    let there = all.open[(beside[2] * wide + beside[0]) as usize];
                    edge.extend((here..there.min(high)).map(|y| [x, y, z]));
                }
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
                        all.cells.set(cell, left as u8);
                        next.push(cell);
                    }
                }
            }
            edge = next;
        }
        all
    }

    fn get(&self, cell: Cell) -> Option<u8> {
        let below = self.cells.get(cell)?;
        let [x, y, z] = cell;
        let open = self.open[(z * self.size[0] + x) as usize];
        Some(if y >= open { 255 } else { below })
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
