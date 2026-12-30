//! Trees, standing and fallen, and which blocks they are.

mod shape;

use super::{Block, Cell};
pub use shape::{Prism, SIDES, Shape, TIPS, Tier};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TreeKind {
    /// Tall, with room to walk below its branches.
    Pine,
    /// Small, and dense down to the ground.
    Spruce,
    /// Low and round, for dry land.
    Bush,
    /// A trunk without branches. A short one is a stump.
    Dead,
    /// The same, but cut straight by somebody who built something on it.
    Post,
    /// A trunk that lies along x or z, so many blocks thick.
    Log { along_x: bool, thick: i32 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tree {
    pub kind: TreeKind,
    /// The lowest block of its trunk, and of those the first along x and z.
    pub foot: Cell,
    /// How many blocks it is high, or long if it lies.
    pub size: i32,
}

impl Tree {
    /// How many blocks up its branches begin, and how wide they reach there, in blocks from
    /// the middle of the trunk.
    pub fn crown(&self) -> Option<(i32, f32)> {
        match self.kind {
            TreeKind::Pine => Some((
                7.max(self.size * 2 / 5),
                if self.size > 15 { 3.2 } else { 2.5 },
            )),
            TreeKind::Spruce | TreeKind::Bush => Some((0, 1.5)),
            TreeKind::Dead | TreeKind::Post | TreeKind::Log { .. } => None,
        }
    }

    /// How far its branches reach so many blocks up, in blocks from the middle of the trunk.
    pub fn reach(&self, up: f32) -> f32 {
        let Some((from, wide)) = self.crown() else {
            return 0.0;
        };
        let from = from as f32;
        wide * (1.0 - (up - from) / (self.size as f32 - from)).clamp(0.0, 1.0)
    }

    /// Every block of it.
    pub fn blocks(&self) -> Vec<(Cell, Block)> {
        let [x, y, z] = self.foot;
        let mut all = Vec::new();
        if let TreeKind::Log { along_x, thick } = self.kind {
            for i in 0..self.size {
                for up in 0..thick {
                    for aside in 0..thick {
                        let (dx, dz) = if along_x { (i, aside) } else { (aside, i) };
                        all.push(([x + dx, y + up, z + dz], Block::Bark));
                    }
                }
            }
            return all;
        }
        let crown = self.crown().map_or(self.size, |(from, _)| from);
        all.extend((0..self.size.min(crown.max(1))).map(|up| ([x, y + up, z], Block::Bark)));
        for up in crown..self.size {
            // Half a block more than it reaches, as its lowest twigs hang out of it.
            let wide = self.reach(up as f32) + 0.1;
            let most = wide as i32;
            for dz in -most..=most {
                for dx in -most..=most {
                    let is_trunk = (dx, dz) == (0, 0) && up == 0;
                    if (dx * dx + dz * dz) as f32 <= wide * wide && !is_trunk {
                        all.push(([x + dx, y + up, z + dz], Block::Needles));
                    }
                }
            }
        }
        all
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_can_walk_below_a_pine_and_not_through_a_spruce() {
        let tree = |kind, size| Tree {
            kind,
            foot: [10, 2, 10],
            size,
        };
        for size in 12..20 {
            let blocks = tree(TreeKind::Pine, size).blocks();
            let low = blocks.iter().filter(|([_, y, _], _)| *y < 9);
            assert!(low.into_iter().all(|(_, block)| *block == Block::Bark));
            assert!(blocks.iter().any(|([_, y, _], _)| *y == 1 + size));
        }
        let blocks = tree(TreeKind::Spruce, 4).blocks();
        let widest = blocks.iter().filter(|([_, y, _], _)| *y == 2);
        assert_eq!(widest.count(), 9);
    }

    #[test]
    fn a_log_lies_along_its_axis() {
        let kind = TreeKind::Log {
            along_x: true,
            thick: 2,
        };
        let log = Tree {
            kind,
            foot: [3, 1, 4],
            size: 6,
        };
        assert_eq!(log.blocks().len(), 24);
        assert!(log.blocks().contains(&([8, 2, 5], Block::Bark)));
    }
}
