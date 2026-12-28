//! Bodies are upright boxes, and are moved along one axis at a time: what is lost
//! against a wall on one axis leaves the other free, so you slide along it. Whoever walks also
//! gets up and down steps of one block.

use super::{BLOCK_SIZE, Level};
use crate::STEP;
use crate::utils::vec3::Vec3;

/// The gap kept between a body and what it touches. It keeps rounding from ever putting
/// the body inside.
const SKIN: f32 = 1.0 / 1024.0;
/// How fast that goes, in metres a second: so many times what is left, and at least.
const SMOOTHS: f32 = 10.0;
const SMOOTHS_LEAST: f32 = 0.6;

/// An upright box, as wide as it is deep. Its position is the middle of its underside.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body {
    pub half_width: f32,
    pub height: f32,
}

impl Body {
    /// The lowest and highest corner at `position`, lifted off the floor by the skin.
    fn bounds(self, position: Vec3) -> (Vec3, Vec3) {
        let half = self.half_width;
        (
            position + Vec3::new(-half, SKIN, -half),
            position + Vec3::new(half, self.height, half),
        )
    }

    /// Whether any of the body is in something solid.
    pub fn is_stuck(self, level: &Level, position: Vec3) -> bool {
        let (low, high) = self.bounds(position);
        overlaps(level, low, high)
    }

    /// Move along `axis` until something is in the way. Returns the new position, and
    /// whether something was.
    ///
    /// # Panics
    /// If `distance` is a block or more, which could pass through a wall.
    pub fn slide(self, level: &Level, from: Vec3, axis: usize, distance: f32) -> (Vec3, bool) {
        assert!(
            distance.abs() < BLOCK_SIZE,
            "too far for one step: {distance}"
        );
        let mut to = from;
        to[axis] += distance;
        let (low, high) = self.bounds(to);
        if distance == 0.0 || !overlaps(level, low, high) {
            return (to, false);
        }
        // The leading side is in the solid block, so back up to that block's near side.
        if distance > 0.0 {
            let wall = (high[axis] / BLOCK_SIZE).floor() * BLOCK_SIZE;
            to[axis] = wall - (high[axis] - to[axis]) - SKIN;
        } else {
            let wall = (low[axis] / BLOCK_SIZE).floor() * BLOCK_SIZE + BLOCK_SIZE;
            to[axis] = wall + (to[axis] - low[axis]) + SKIN;
        }
        (to, true)
    }

    /// Whether there is something right under it.
    pub fn is_held(self, level: &Level, at: Vec3) -> bool {
        self.is_stuck(level, at - Vec3::new(0.0, SKIN * 2.0, 0.0))
    }

    /// The ground under it, if that is no further down than one block.
    pub fn ground(self, level: &Level, at: Vec3) -> Option<Vec3> {
        if self.is_held(level, at) {
            return Some(at);
        }
        let below = Vec3::new(at.x, ((at.y / BLOCK_SIZE).ceil() - 1.0) * BLOCK_SIZE, at.z);
        (!self.is_stuck(level, below) && self.is_held(level, below)).then_some(below)
    }

    /// Go along `axis` as somebody who stands there does: up onto what is one block high, if
    /// there is room above it. Returns the new place, which can be in the air, and whether
    /// something was in the way.
    pub fn stride(self, level: &Level, from: Vec3, axis: usize, distance: f32) -> (Vec3, bool) {
        let (to, hit) = self.slide(level, from, axis, distance);
        if !hit {
            return (to, false);
        }
        let mut above = from;
        above.y = ((from.y / BLOCK_SIZE).floor() + 1.0) * BLOCK_SIZE;
        if self.is_stuck(level, above) {
            return (to, true);
        }
        let (up, hit) = self.slide(level, above, axis, distance);
        // Not up along a wall, which stops it up there as well.
        if !hit && self.is_held(level, up) {
            (up, false)
        } else {
            (to, true)
        }
    }
}

/// What is left after one step of how far somebody is seen above or below where they stand.
/// They went up or down a whole block at once.
pub fn eased(lifted: f32) -> f32 {
    let most = (lifted.abs() * SMOOTHS).max(SMOOTHS_LEAST) * STEP;
    lifted - lifted.clamp(-most, most)
}

fn overlaps(level: &Level, low: Vec3, high: Vec3) -> bool {
    let cell = |at: f32| (at / BLOCK_SIZE).floor() as i32;
    (cell(low.y)..=cell(high.y)).any(|y| {
        (cell(low.z)..=cell(high.z))
            .any(|z| (cell(low.x)..=cell(high.x)).any(|x| level.block([x, y, z]).is_solid()))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::Block;

    const BODY: Body = Body {
        half_width: 0.3,
        height: 1.8,
    };

    /// 4 m by 4 m, 2 m high, with one block standing at x 2.0 to 2.5, z 2.0 to 2.5.
    fn room() -> Level {
        let mut level = Level::filled([8, 4, 8], Block::Air);
        level.set([4, 0, 4], Block::Crate);
        level
    }

    fn walk(level: &Level, mut at: Vec3, axis: usize, distance: f32) -> (Vec3, bool) {
        let mut hit = false;
        for _ in 0..200 {
            (at, hit) = BODY.slide(level, at, axis, distance);
            assert!(!BODY.is_stuck(level, at), "stuck at {at:?}");
        }
        (at, hit)
    }

    #[test]
    fn stops_at_walls_on_every_side() {
        let start = Vec3::new(1.0, 0.0, 1.0);
        for (axis, distance, end) in [
            (0, 0.05, 3.7),
            (0, -0.05, 0.3),
            (2, 0.05, 3.7),
            (2, -0.05, 0.3),
        ] {
            let (at, hit) = walk(&room(), start, axis, distance);
            assert!(hit);
            assert!((at[axis] - end).abs() < 0.01, "axis {axis}: {at:?}");
        }
    }

    #[test]
    fn stops_at_a_block_from_both_sides() {
        let (at, hit) = walk(&room(), Vec3::new(1.0, 0.0, 2.2), 0, 0.05);
        assert!(hit && (at.x - 1.7).abs() < 0.01, "{at:?}");
        let (at, hit) = walk(&room(), Vec3::new(3.5, 0.0, 2.2), 0, -0.05);
        assert!(hit && (at.x - 2.8).abs() < 0.01, "{at:?}");
    }

    #[test]
    fn passes_beside_a_block() {
        let (at, _) = walk(&room(), Vec3::new(1.0, 0.0, 1.6), 0, 0.05);
        assert!(at.x > 3.6, "{at:?}");
    }

    /// Steps up to 1.5 m, and a wall.
    fn stairs() -> Level {
        let mut level = Level::filled([20, 12, 8], Block::Air);
        for (x, high) in [(4, 1), (6, 2), (8, 3)] {
            level.fill([x, 0, 0], [20, high, 8], Block::Concrete);
        }
        level.fill([14, 0, 0], [15, 12, 8], Block::Concrete);
        level
    }

    #[test]
    fn stairs_are_walked_up_and_down() {
        let (level, mut at) = (stairs(), Vec3::new(1.0, 0.0, 2.0));
        for speed in [0.09, -0.05] {
            for _ in 0..200 {
                (at, _) = BODY.stride(&level, at, 0, speed);
                at = BODY.ground(&level, at).expect("there is ground everywhere");
                assert!(!BODY.is_stuck(&level, at), "stuck at {at:?}");
            }
            let (x, y) = if speed > 0.0 { (6.7, 1.5) } else { (0.3, 0.0) };
            assert!((at.x - x).abs() < 0.01 && at.y == y, "{at:?}");
        }
    }

    #[test]
    fn two_blocks_or_a_low_ceiling_stop_a_stride() {
        let mut level = stairs();
        level.fill([4, 0, 0], [5, 2, 8], Block::Concrete);
        let from = Vec3::new(1.65, 0.0, 2.0);
        assert!(BODY.stride(&level, from, 0, 0.09).1);
        let mut level = stairs();
        level.fill([0, 4, 0], [20, 5, 8], Block::Concrete);
        assert!(
            BODY.stride(&level, from, 0, 0.09).1,
            "2 m under the ceiling"
        );
        assert_eq!(BODY.ground(&stairs(), Vec3::new(1.0, 1.0, 2.0)), None);
    }

    #[test]
    fn a_low_ceiling_is_in_the_way() {
        let mut level = room();
        level.set([5, 3, 2], Block::Concrete); // its underside is at 1.5 m
        let (at, hit) = walk(&level, Vec3::new(1.0, 0.0, 1.2), 0, 0.05);
        assert!(hit && (at.x - 2.2).abs() < 0.01, "{at:?}");
    }
}
