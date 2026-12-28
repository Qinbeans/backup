//! Bodies are upright boxes, but round where they meet a tree or a car, and are moved along one
//! axis at a time: what is lost against a wall on one axis leaves the other free, so you slide
//! along it. Whoever walks also gets up and down steps of one block.

use super::{BLOCK_SIZE, Level, Upright};
use crate::STEP;
use crate::utils::vec3::Vec3;
use crate::wire::wire;

/// The gap kept between a body and what it touches. It keeps rounding from ever putting
/// the body inside.
const SKIN: f32 = 1.0 / 1024.0;
/// How fast that goes, in metres a second: so many times what is left, and at least.
const SMOOTHS: f32 = 10.0;
const SMOOTHS_LEAST: f32 = 0.6;
/// Whoever gets on by less than this part of a step beside a trunk has run into it.
const SLIPS: f32 = 0.3;
/// How often what is left of a step is halved to find where the side of a car is.
const HALVED: usize = 9;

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
        overlaps(level, low, high) || self.met(level, position).next().is_some()
    }

    /// The trees and cars that it is inside of there.
    fn met(self, level: &Level, position: Vec3) -> impl Iterator<Item = &Upright> {
        let (low, high) = self.bounds(position);
        let uprights = level.uprights.near(position).iter();
        uprights.filter(move |one| {
            let (out, apart) = (one.out_to(position), one.thick + self.half_width);
            one.is_beside(low.y, high.y) && out.dot(out) < apart * apart
        })
    }

    /// Move along `axis` until something is in the way, or around it if that is finer than blocks. Returns
    /// the new position, and whether something was.
    ///
    /// # Panics
    /// If `distance` is a block or more, which could pass through a wall.
    pub fn slide(self, level: &Level, from: Vec3, axis: usize, distance: f32) -> (Vec3, bool) {
        let (to, hit) = self.push(level, from, axis, distance);
        if !hit || axis == 1 {
            return (to, hit);
        }
        let mut around = from;
        around[axis] += distance;
        let Some(tree) = self.met(level, around).next() else {
            return (to, true);
        };
        let (out, y) = (tree.out_to(around), around.y);
        around = tree.nearest(around) + out.normalized() * (tree.thick + self.half_width + SKIN);
        around.y = y;
        if self.is_stuck(level, around) {
            return (to, true);
        }
        let is_stopped = (around - from).length() < distance.abs() * SLIPS;
        (around, is_stopped)
    }

    /// The same, but straight on or not at all.
    fn push(self, level: &Level, from: Vec3, axis: usize, distance: f32) -> (Vec3, bool) {
        assert!(
            distance.abs() < BLOCK_SIZE,
            "too far for one step: {distance}"
        );
        let mut to = from;
        to[axis] += distance;
        let (low, high) = self.bounds(to);
        if distance == 0.0 || !self.is_stuck(level, to) {
            return (to, false);
        }
        if axis != 1 && !overlaps(level, low, high) {
            return (self.up_to_tree(level, from, to, axis), true);
        }
        // The leading side is in the solid block, so back up to that block's near side.
        if distance > 0.0 {
            let wall = (high[axis] / BLOCK_SIZE).floor() * BLOCK_SIZE;
            to[axis] = wall - (high[axis] - to[axis]) - SKIN;
        } else {
            let wall = (low[axis] / BLOCK_SIZE).floor() * BLOCK_SIZE + BLOCK_SIZE;
            to[axis] = wall + (to[axis] - low[axis]) + SKIN;
        }
        if axis != 1 && self.is_stuck(level, to) {
            return (self.up_to_tree(level, from, to, axis), true);
        }
        (to, true)
    }

    /// As far from one place towards another, along `axis`, as the trees and cars there let it.
    fn up_to_tree(self, level: &Level, from: Vec3, to: Vec3, axis: usize) -> Vec3 {
        let mut nearest = to;
        let ahead = (to[axis] - from[axis]).signum();
        for tree in self.met(level, to) {
            if tree.oblong.is_some() {
                let at = self.up_to_side(tree, from, nearest, axis);
                nearest[axis] = at;
                continue;
            }
            let aside = tree.out_to(from)[2 - axis];
            let apart = tree.thick + self.half_width;
            let along = (apart * apart - aside * aside).max(0.0).sqrt() + SKIN;
            let at = tree.foot[axis] - ahead * along;
            if (nearest[axis] - at) * ahead > 0.0 {
                nearest[axis] = at;
            }
        }
        // Not back, if it was as near as that already.
        if (nearest[axis] - from[axis]) * ahead <= 0.0 || self.is_stuck(level, nearest) {
            return from;
        }
        nearest
    }

    /// The same for one car. Halving what is left finds its side, however it stands.
    fn up_to_side(self, car: &Upright, from: Vec3, to: Vec3, axis: usize) -> f32 {
        let apart = self.half_width + SKIN;
        let is_free = |at: f32| {
            let mut there = from;
            there[axis] = at;
            let out = car.out_to(there);
            out.dot(out) >= apart * apart
        };
        let (mut free, mut inside) = (from[axis], to[axis]);
        if is_free(inside) || !is_free(free) {
            return if is_free(inside) { inside } else { free };
        }
        for _ in 0..HALVED {
            let middle = (free + inside) / 2.0;
            if is_free(middle) {
                free = middle;
            } else {
                inside = middle;
            }
        }
        free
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
        let (to, hit) = self.push(level, from, axis, distance);
        if !hit {
            return (to, false);
        }
        let mut above = from;
        above.y = ((from.y / BLOCK_SIZE).floor() + 1.0) * BLOCK_SIZE;
        if !self.is_stuck(level, above) {
            let (up, hit) = self.push(level, above, axis, distance);
            // Not up along a wall, which stops it up there as well.
            if !hit && self.is_held(level, up) {
                return (up, false);
            }
        }
        self.slide(level, from, axis, distance)
    }
}

/// What is left after one step of how far somebody is seen above or below where they stand.
/// They went up or down a whole block at once.
pub fn eased(lifted: f32) -> f32 {
    let most = (lifted.abs() * SMOOTHS).max(SMOOTHS_LEAST) * STEP;
    lifted - lifted.clamp(-most, most)
}

/// Whether there is a block there that is not a part of something round.
fn overlaps(level: &Level, low: Vec3, high: Vec3) -> bool {
    let cell = |at: f32| (at / BLOCK_SIZE).floor() as i32;
    let is_full = |cell| level.block(cell).is_solid() && !level.is_round(cell);
    (cell(low.y)..=cell(high.y)).any(|y| {
        (cell(low.z)..=cell(high.z))
            .any(|z| (cell(low.x)..=cell(high.x)).any(|x| is_full([x, y, z])))
    })
}

wire!(struct Body { half_width, height });

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::{Block, Tree, TreeKind};
    use crate::utils::angle::Turn;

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

    /// With its middle at x 5.25, z 5.25.
    fn beside_a_tree(kind: TreeKind, size: i32) -> Level {
        let mut level = Level::filled([24, 12, 24], Block::Air);
        let foot = [10, 0, 10];
        level.plant(Tree { kind, foot, size });
        level
    }

    #[test]
    fn a_trunk_is_as_far_away_from_every_side() {
        for (kind, size, thick) in [
            (TreeKind::Pine, 12, 0.25),
            (TreeKind::Dead, 8, 0.25),
            (TreeKind::Spruce, 5, 0.75),
        ] {
            let level = beside_a_tree(kind, size);
            let middle = Vec3::new(5.25, 0.0, 5.25);
            for i in 0..64_u16 {
                let (sin, cos) = Turn(i * 1024).sin_cos();
                let out = Vec3::new(sin, 0.0, cos);
                let mut at = middle + out * 2.5;
                let apart = thick + BODY.half_width;
                let mut nearest = f32::INFINITY;
                for _ in 0..100 {
                    for axis in [0, 2] {
                        (at, _) = BODY.stride(&level, at, axis, out[axis] * -0.05);
                        nearest = nearest.min((at - middle).length());
                    }
                    assert!(at.y == 0.0 && !BODY.is_stuck(&level, at), "{at:?}");
                }
                assert!(
                    (apart - 1e-5..apart + 0.005).contains(&nearest),
                    "{kind:?} {i}: {nearest}"
                );
            }
        }
    }

    #[test]
    fn one_gets_around_a_trunk_by_walking_on() {
        let level = beside_a_tree(TreeKind::Pine, 12);
        for aside in [-0.5, -0.25, 0.1, 0.3, 0.45] {
            let mut at = Vec3::new(3.0, 0.0, 5.25 + aside);
            let mut steps = 0;
            while at.x < 7.0 {
                (at, _) = BODY.stride(&level, at, 0, 0.05);
                steps += 1;
                assert!(steps < 200, "{aside}: still at {at:?}");
            }
            // It went by on the side where it was.
            assert!(
                (at.z - 5.25) * aside > 0.0 && (at.z - 5.25).abs() < 0.56,
                "{at:?}"
            );
        }
        // Right at the middle, one runs into it.
        let (_, hit) = walk(&level, Vec3::new(3.0, 0.0, 5.25), 0, 0.05);
        assert!(hit);
    }

    #[test]
    fn a_wall_beside_a_trunk_leaves_no_way_through() {
        let mut level = beside_a_tree(TreeKind::Pine, 12);
        level.fill([0, 0, 12], [24, 12, 13], Block::Concrete);
        let mut at = Vec3::new(3.0, 0.0, 5.6);
        for _ in 0..400 {
            for (axis, way) in [(0, 0.05), (2, 0.03)] {
                (at, _) = BODY.stride(&level, at, axis, way);
                assert!(!BODY.is_stuck(&level, at), "stuck at {at:?}");
            }
        }
        assert!(at.x < 5.25, "{at:?}");
    }

    #[test]
    fn one_falls_down_beside_a_trunk_and_steps_up_on_a_stump() {
        let level = beside_a_tree(TreeKind::Dead, 8);
        let mut at = Vec3::new(5.25 + 0.552, 2.2, 5.25);
        let mut hit = false;
        while !hit {
            (at, hit) = BODY.slide(&level, at, 1, -0.07);
        }
        assert!(at.y.abs() < 0.01, "{at:?}");
        let level = beside_a_tree(TreeKind::Dead, 1);
        let from = Vec3::new(4.68, 0.0, 5.3);
        let (up, hit) = BODY.stride(&level, from, 0, 0.09);
        assert!(!hit && up.y == 0.5, "{up:?}");
        assert_eq!(BODY.ground(&level, up), Some(up));
    }
}
