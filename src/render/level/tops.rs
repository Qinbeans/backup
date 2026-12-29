//! How high things reach, to know quickly that nothing stands between a place and the sky.

use backup_sim::level::{BLOCK_SIZE, Level};
use backup_sim::utils::vec3::Vec3;

/// How wide a square is that one height is known for, in blocks and in metres.
const WIDE: i32 = 8;
const METRES: f32 = WIDE as f32 * BLOCK_SIZE;

/// For every square of a level the height, in metres, above which nothing in it stops light.
pub struct Tops {
    wide: i32,
    long: i32,
    heights: Vec<f32>,
}

impl Tops {
    pub fn of(level: &Level) -> Self {
        let [wide, _, long] = level.size().map(|n| (n + WIDE - 1) / WIDE);
        let mut heights = vec![0.0; (wide * long) as usize];
        for (low, end, same) in level.cubes() {
            if same.is_some_and(|block| !block.stops_sight()) {
                continue;
            }
            for z in low[2]..end[2] {
                for x in low[0]..end[0] {
                    let height = &mut heights[(z / WIDE * wide + x / WIDE) as usize];
                    let mut above = (low[1]..end[1]).rev();
                    let top = above.find(|y| level.block([x, *y, z]).stops_sight());
                    if let Some(y) = top {
                        *height = f32::max(*height, (y + 1) as f32 * BLOCK_SIZE);
                    }
                }
            }
        }
        // Where the level ends within a square, what is beyond may be a wall.
        let ends = [0, 2].map(|i| level.size()[i] / WIDE);
        for (i, height) in (0..).zip(&mut heights) {
            if i % wide >= ends[0] || i / wide >= ends[1] {
                *height = f32::INFINITY;
            }
        }
        Self {
            wide,
            long,
            heights,
        }
    }

    /// Whether light comes from there to a place, if nothing further off than `far` matters.
    pub fn is_open(&self, level: &Level, from: Vec3, direction: Vec3, far: f32) -> bool {
        let last = self.last_below(from, direction, far);
        last <= 0.0 || level.is_open(from, from + direction * last)
    }

    /// How far one has to look along a way that leads up, until all there is lies below it.
    fn last_below(&self, from: Vec3, direction: Vec3, far: f32) -> f32 {
        if direction.y <= 0.0 {
            return far;
        }
        let (mut away, mut last) = (0.0, 0.0);
        let mut square = [from.x, from.z].map(|n| (n / METRES).floor() as i32);
        let ways = [(from.x, direction.x), (from.z, direction.z)];
        while away < far {
            let [x, z] = square;
            let is_in = (0..self.wide).contains(&x) && (0..self.long).contains(&z);
            if !is_in {
                // Nothing is known about what is beyond.
                return far;
            }
            let leaves = |i: usize| {
                let (at, way) = ways[i];
                let edge = (square[i] + i32::from(way > 0.0)) as f32 * METRES;
                if way == 0.0 {
                    f32::INFINITY
                } else {
                    (edge - at) / way
                }
            };
            let (side, end) = match (leaves(0), leaves(1)) {
                (x, z) if x < z => (0, x),
                (_, z) => (1, z),
            };
            let top = self.heights[(z * self.wide + x) as usize];
            // A little more than needed, as numbers are not exact.
            let above = (top - from.y) / direction.y + 0.1;
            if above > away {
                last = above.min(end + 0.1).min(far);
            }
            square[side] += if ways[side].1 > 0.0 { 1 } else { -1 };
            away = end;
        }
        last
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use backup_sim::level::Block;
    use backup_sim::utils::rng::Rng;

    #[test]
    fn it_says_the_same_as_looking_at_every_block() {
        let mut level = Level::filled([90, 40, 70], Block::Air);
        level.has_sky = true;
        let mut rng = Rng::new(5);
        let mut some = |most: i32| rng.below(most as u32) as i32;
        level.fill([0, 0, 0], [90, 3, 70], Block::Concrete);
        for _ in 0..60 {
            let low = [some(84), 3 + some(20), some(64)];
            let end = [
                low[0] + 1 + some(5),
                low[1] + 1 + some(9),
                low[2] + 1 + some(5),
            ];
            level.fill(low, end, Block::Concrete);
        }
        let tops = Tops::of(&level);
        let mut open = 0;
        for _ in 0..20_000 {
            let mut part = || some(10_000) as f32 / 10_000.0;
            let from = Vec3::new(part() * 45.0, 1.5 + part() * 12.0, part() * 35.0);
            let to = Vec3::new(part() - 0.5, part() * 0.7, part() - 0.5).normalized();
            let is_open = level.is_open(from, from + to * 26.0);
            assert_eq!(
                tops.is_open(&level, from, to, 26.0),
                is_open,
                "{from:?} {to:?}"
            );
            open += u32::from(is_open);
        }
        assert!((2_000..18_000).contains(&open), "{open}");
    }
}
