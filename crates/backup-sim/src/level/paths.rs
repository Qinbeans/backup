//! Finding the way around what stands in a level, for one kind of body on one floor.
//!
//! It goes from corner to corner of the blocks: a body narrower than two of them that stands
//! on a corner is only in the four around it.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use super::collision::Body;
use super::{BLOCK_SIZE, Level};
use crate::utils::rng::Rng;
use crate::utils::vec3::Vec3;

/// From one corner to the next, and across a block. As near to the square root of two as it
/// has to be, and whole, so that no two machines disagree.
const STRAIGHT: u32 = 5;
const ACROSS: u32 = 7;
/// How far apart the places are at which a straight way is tried, in metres.
const TRIED: f32 = 0.1;

const AROUND: [(i32, i32, u32); 8] = [
    (1, 0, STRAIGHT),
    (-1, 0, STRAIGHT),
    (0, 1, STRAIGHT),
    (0, -1, STRAIGHT),
    (1, 1, ACROSS),
    (1, -1, ACROSS),
    (-1, 1, ACROSS),
    (-1, -1, ACROSS),
];

/// Where a kind of body can stand.
#[derive(Clone, Debug)]
pub struct Paths {
    body: Body,
    floor: f32,
    wide: i32,
    long: i32,
    open: Vec<bool>,
}

type Corner = (i32, i32);

impl Paths {
    /// For bodies whose feet are at the height `floor`.
    ///
    /// # Panics
    /// If the body is as wide as two blocks, and would not fit between the corners.
    pub fn new(level: &Level, body: Body, floor: f32) -> Self {
        assert!(body.half_width < BLOCK_SIZE, "too wide to find its way");
        let [wide, _, long] = level.size().map(|n| n + 1);
        let mut paths = Self {
            body,
            floor,
            wide,
            long,
            open: Vec::new(),
        };
        let all = (0..long).flat_map(|z| (0..wide).map(move |x| (x, z)));
        let open = all.map(|corner| !body.is_stuck(level, paths.place(corner)));
        paths.open = open.collect();
        paths
    }

    fn place(&self, (x, z): Corner) -> Vec3 {
        Vec3::new(x as f32 * BLOCK_SIZE, self.floor, z as f32 * BLOCK_SIZE)
    }

    fn index(&self, (x, z): Corner) -> usize {
        (z * self.wide + x) as usize
    }

    fn is_open(&self, (x, z): Corner) -> bool {
        (0..self.wide).contains(&x) && (0..self.long).contains(&z) && self.open[self.index((x, z))]
    }

    /// Every place to stand at.
    pub fn places(&self) -> impl Iterator<Item = Vec3> + '_ {
        let all = (0..self.long).flat_map(|z| (0..self.wide).map(move |x| (x, z)));
        all.filter(|corner| self.is_open(*corner))
            .map(|corner| self.place(corner))
    }

    /// Any place to stand at.
    pub fn anywhere(&self, rng: &mut Rng) -> Option<Vec3> {
        let count = self.open.iter().filter(|open| **open).count();
        self.places().nth(rng.below(count as u32) as usize)
    }

    /// Whether one can walk straight there.
    pub fn is_clear(&self, level: &Level, from: Vec3, to: Vec3) -> bool {
        let tries = ((to - from).length() / TRIED).ceil().max(1.0);
        (1..=tries as u32).all(|i| {
            let at = from.lerp(to, i as f32 / tries);
            !self.body.is_stuck(level, at)
        })
    }

    /// The nearest corner to stand on.
    fn nearest(&self, level: &Level, at: Vec3) -> Option<Corner> {
        let (x, z) = [at.x, at.z].map(|n| (n / BLOCK_SIZE).floor() as i32).into();
        let near = (z - 1..=z + 2).flat_map(|z| (x - 1..=x + 2).map(move |x| (x, z)));
        let mut near: Vec<_> = near
            .filter(|corner| self.is_open(*corner))
            .map(|corner| ((self.place(corner) - at).length(), corner))
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        let reached = near
            .iter()
            .find(|(_, corner)| self.is_clear(level, at, self.place(*corner)));
        reached.or(near.first()).map(|(_, corner)| *corner)
    }

    /// Where to walk to in a straight line, to end up at `to`. None if there is no way.
    pub fn next(&self, level: &Level, from: Vec3, to: Vec3) -> Option<Vec3> {
        let to = Vec3::new(to.x, self.floor, to.z);
        if self.is_clear(level, from, to) {
            return Some(to);
        }
        let (start, end) = (self.nearest(level, from)?, self.nearest(level, to)?);
        let way = self.way(start, end)?;
        // Not from corner to corner, but as far ahead as one can go straight.
        let ahead = way.iter().rev().map(|corner| self.place(*corner));
        let mut ahead = ahead.filter(|at| (*at - from).length() > 0.05);
        ahead
            .find(|at| self.is_clear(level, from, *at))
            .or(Some(self.place(start)))
    }

    /// The corners from one to another, by the shortest way.
    fn way(&self, start: Corner, end: Corner) -> Option<Vec<Corner>> {
        let mut far = vec![u32::MAX; self.open.len()];
        let mut before = vec![start; self.open.len()];
        far[self.index(start)] = 0;
        let mut next = BinaryHeap::from([Reverse((0, start))]);
        while let Some(Reverse((so_far, at))) = next.pop() {
            if at == end {
                let mut way = vec![end];
                while way[way.len() - 1] != start {
                    way.push(before[self.index(way[way.len() - 1])]);
                }
                way.reverse();
                return Some(way);
            }
            if so_far > far[self.index(at)] {
                continue;
            }
            for (x, z, long) in AROUND {
                let to = (at.0 + x, at.1 + z);
                // Going across, it must not cut a corner either.
                let beside = [to, (at.0 + x, at.1), (at.0, at.1 + z)];
                if !beside.into_iter().all(|corner| self.is_open(corner)) {
                    continue;
                }
                let index = self.index(to);
                if so_far + long < far[index] {
                    far[index] = so_far + long;
                    before[index] = at;
                    next.push(Reverse((so_far + long, to)));
                }
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::Block;
    use crate::level::rooms::test_room;

    const BODY: Body = Body {
        half_width: 0.3,
        height: 1.8,
    };

    /// Walk as [`Paths::next`] says. Returns the length of the way.
    fn walk(level: &Level, paths: &Paths, from: Vec3, to: Vec3) -> Option<f32> {
        let (mut at, mut walked) = (from, 0.0);
        while (to - at).length() > 0.05 {
            let way = paths.next(level, at, to)? - at;
            let step = way.normalized() * way.length().min(0.04);
            for axis in [0, 2] {
                (at, _) = BODY.slide(level, at, axis, step[axis]);
            }
            walked += step.length();
            assert!(!BODY.is_stuck(level, at), "stuck at {at:?}");
            assert!(walked < 60.0, "lost at {at:?} on the way to {to:?}");
        }
        Some(walked)
    }

    #[test]
    fn everything_in_the_room_can_be_reached() {
        for seed in 0..12 {
            let level = test_room(seed);
            let paths = Paths::new(&level, BODY, level.spawn.y);
            let mut rng = Rng::new(seed);
            for _ in 0..4 {
                let to = paths.anywhere(&mut rng).unwrap();
                assert!(walk(&level, &paths, level.spawn, to).is_some(), "{to:?}");
            }
        }
    }

    #[test]
    fn it_goes_around_a_wall_and_no_further_than_it_has_to() {
        let mut level = Level::filled([20, 5, 20], Block::Air);
        level.fill([0, 0, 10], [14, 5, 11], Block::Concrete);
        let paths = Paths::new(&level, BODY, 0.0);
        let (from, to) = (Vec3::new(5.0, 0.0, 3.0), Vec3::new(5.0, 0.0, 7.0));
        assert!(!paths.is_clear(&level, from, to));
        let long = walk(&level, &paths, from, to).unwrap();
        assert!((6.0..7.5).contains(&long), "{long} m");
        level.fill([14, 0, 10], [20, 5, 11], Block::Concrete);
        let paths = Paths::new(&level, BODY, 0.0);
        assert_eq!(paths.next(&level, from, to), None, "walled in");
    }
}
