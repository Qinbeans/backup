//! Where the light of lamps comes from.

use super::{BLOCK_SIZE, Block, Cell, Level};
use crate::utils::vec3::Vec3;

/// Blocks of one kind that touch are one lamp.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lamp {
    /// Half a block out of it, on the side that is open.
    pub at: Vec3,
    pub block: Block,
    /// Of how many blocks it is.
    pub blocks: usize,
}

impl Level {
    /// All that are made of blocks like these.
    pub fn lamps(&self, is_one: impl Fn(Block) -> bool) -> Vec<Lamp> {
        let groups = groups(self, is_one);
        let lamps = groups.iter().filter_map(|group| {
            Some(Lamp {
                at: in_front(self, group)?,
                block: self.block(group[0]),
                blocks: group.len(),
            })
        });
        lamps.collect()
    }
}

/// The blocks of a kind, those together that touch.
fn groups(level: &Level, is_one: impl Fn(Block) -> bool) -> Vec<Vec<Cell>> {
    let mut left: Vec<Cell> = level
        .filled_blocks()
        .filter(|(_, block)| is_one(*block))
        .map(|(cell, _)| cell)
        .collect();
    // Row by row, whatever cubes they are in.
    left.sort_unstable_by_key(|[x, y, z]| [*y, *z, *x]);
    let mut groups = Vec::new();
    while let Some(first) = left.pop() {
        let mut group = vec![first];
        let mut next = 0;
        while let Some(&from) = group.get(next) {
            next += 1;
            left.retain(|cell| {
                let apart: i32 = (0..3).map(|i| (cell[i] - from[i]).abs()).sum();
                let same = level.block(*cell) == level.block(from);
                if apart == 1 && same {
                    group.push(*cell);
                }
                apart != 1 || !same
            });
        }
        groups.push(group);
    }
    groups
}

/// Half a block out of a lamp: below it, or else on whichever side is open.
fn in_front(level: &Level, group: &[Cell]) -> Option<Vec3> {
    let sides = [
        [0, -1, 0],
        [1, 0, 0],
        [-1, 0, 0],
        [0, 0, 1],
        [0, 0, -1],
        [0, 1, 0],
    ];
    let out = sides.into_iter().find(|side| {
        let mut before = group
            .iter()
            .map(|cell| std::array::from_fn(|i| cell[i] + side[i]));
        before.any(|cell: Cell| !level.block(cell).is_solid())
    })?;
    let sum = group
        .iter()
        .fold(Vec3::ZERO, |sum, cell| sum + middle(*cell));
    let [x, y, z] = out.map(|n| n as f32 * BLOCK_SIZE);
    Some(sum * (1.0 / group.len() as f32) + Vec3::new(x, y, z))
}

fn middle([x, y, z]: Cell) -> Vec3 {
    Vec3::new(x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5) * BLOCK_SIZE
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_that_touch_are_one_lamp() {
        let mut level = Level::filled([12, 8, 12], Block::Air);
        level.fill([0, 6, 0], [12, 8, 12], Block::Concrete);
        level.fill([2, 6, 2], [4, 7, 3], Block::SodiumLamp);
        level.fill([8, 6, 8], [9, 7, 9], Block::GreenLamp);
        let mut lamps = level.lamps(|block| block != Block::Concrete && block != Block::Air);
        lamps.sort_by(|a, b| a.at.x.total_cmp(&b.at.x));
        let found: Vec<_> = lamps.iter().map(|lamp| (lamp.at, lamp.blocks)).collect();
        let [one, two] = [Vec3::new(1.5, 2.75, 1.25), Vec3::new(4.25, 2.75, 4.25)];
        assert_eq!(found, [(one, 2), (two, 1)]);
        assert_eq!(level.lamps(|block| block == Block::DyingLamp), []);
    }

    /// Blocks of trees are drawn with the tree only, so that they hold nothing up for the eye.
    #[test]
    fn no_lamp_hangs_in_the_air() {
        use crate::level::rooms;
        type Made = fn(u64) -> Level;
        let maps: [(&str, Made); 6] = [
            ("factory", rooms::factory),
            ("forest", rooms::forest),
            ("dam", rooms::dam),
            ("moor", rooms::moor),
            ("carpathia", rooms::carpathia),
            ("quarry", rooms::quarry),
        ];
        let is_lamp = |block| {
            use Block::{DeadLamp, DyingLamp, GreenLamp, SodiumLamp};
            matches!(block, DeadLamp | DyingLamp | GreenLamp | SodiumLamp)
        };
        let mut found = Vec::new();
        for (map, build) in maps {
            let level = build(1);
            for group in groups(&level, is_lamp) {
                let is_held = group.iter().any(|[x, y, z]| {
                    let around = [
                        [1, 0, 0],
                        [-1, 0, 0],
                        [0, 1, 0],
                        [0, -1, 0],
                        [0, 0, 1],
                        [0, 0, -1],
                    ];
                    around.into_iter().any(|[dx, dy, dz]| {
                        let block = level.block([x + dx, y + dy, z + dz]);
                        !is_lamp(block)
                            && !matches!(block, Block::Air | Block::Bark | Block::Needles)
                    })
                });
                if !is_held {
                    found.push((map, group[0]));
                }
            }
        }
        assert_eq!(found, []);
    }
}
