//! What is straight ahead.

use super::{BLOCK_SIZE, Block, Level};
use crate::utils::vec3::Vec3;

/// No level is this many blocks across.
const MOST: usize = 4096;

/// Where something that flies straight ends up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    pub at: Vec3,
    /// Straight out of the side that was hit.
    pub normal: Vec3,
    pub block: Block,
}

impl Level {
    /// Whether nothing solid is between two places in the open.
    pub fn is_open(&self, from: Vec3, to: Vec3) -> bool {
        let away = to - from;
        let hit = self.first_hit(from, away.normalized());
        (hit.at - from).length() >= away.length()
    }

    /// The first solid block from `from`, which has to be in the open, along `direction`.
    /// There always is one, as a level is walled in by [`Level::block`].
    pub fn first_hit(&self, from: Vec3, direction: Vec3) -> Hit {
        let mut cell = [0, 1, 2].map(|axis| (from[axis] / BLOCK_SIZE).floor() as i32);
        let (mut axis, mut distance) = (1, 0.0);
        for _ in 0..MOST {
            // The side of this cell that is reached first.
            distance = f32::INFINITY;
            for along in 0..3 {
                let speed = direction[along];
                if speed == 0.0 {
                    continue;
                }
                let side = (cell[along] + i32::from(speed > 0.0)) as f32 * BLOCK_SIZE;
                let away = ((side - from[along]) / speed).max(0.0);
                if away < distance {
                    (axis, distance) = (along, away);
                }
            }
            cell[axis] += if direction[axis] > 0.0 { 1 } else { -1 };
            if self.block(cell).is_solid() {
                break;
            }
        }
        let mut normal = Vec3::ZERO;
        normal[axis] = if direction[axis] > 0.0 { -1.0 } else { 1.0 };
        let mut at = from;
        if distance.is_finite() {
            at += direction * distance;
        }
        Hit {
            at,
            normal,
            block: self.block(cell),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils::rng::Rng;

    /// 4 m each way, with a crate at x 2.0 to 2.5, y 1.0 to 1.5, z 2.0 to 2.5.
    fn room() -> Level {
        let mut level = Level::filled([8, 8, 8], Block::Air);
        level.set([4, 2, 4], Block::Crate);
        level
    }

    #[test]
    fn hits_every_side_of_a_block() {
        let middle = Vec3::new(2.25, 1.25, 2.25);
        for axis in 0..3 {
            for side in [-1.0, 1.0] {
                let mut out = Vec3::ZERO;
                out[axis] = side;
                let hit = room().first_hit(middle + out, out * -1.0);
                assert_eq!((hit.block, hit.normal), (Block::Crate, out));
                assert!((hit.at - (middle + out * 0.25)).length() < 1e-5, "{hit:?}");
            }
        }
    }

    #[test]
    fn nothing_is_shot_through() {
        let mut rng = Rng::new(3);
        let from = Vec3::new(1.0, 1.2, 1.1);
        for _ in 0..2000 {
            let mut part = || rng.below(2001) as f32 / 1000.0 - 1.0;
            let direction = Vec3::new(part(), part(), part()).normalized();
            if direction == Vec3::ZERO {
                continue;
            }
            let hit = room().first_hit(from, direction);
            let away = (hit.at - from).length();
            let open = |far: f32| {
                let at = from + direction * far;
                let cell = [at.x, at.y, at.z].map(|n| (n / BLOCK_SIZE).floor() as i32);
                !room().block(cell).is_solid()
            };
            assert!((0..100).all(|i| open((away - 0.002) * i as f32 / 100.0)));
            assert!(!open(away + 0.002) || hit.block == Block::Crate, "{hit:?}");
        }
    }

    #[test]
    fn standing_still_ends_too() {
        room().first_hit(Vec3::new(1.0, 1.0, 1.0), Vec3::ZERO);
    }
}
