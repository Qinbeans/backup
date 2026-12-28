//! How high the ground is, and what it is covered with. It is the same in every raid.

use super::{
    CABIN, CAMP, LOW, MEADOW, ROAD, RUIN, SIZE, STREAM, Spot, TOWER, WATER, between, from_road,
    from_stream,
};
use crate::level::{BLOCK_SIZE, Block, Level};
use crate::utils::rng::Rng;

/// The rocks around it begin so many blocks from the edge, and so many more in places.
const EDGE: f32 = 9.0;
const EDGE_VARIES: f32 = 9.0;
/// How much higher they are than the ground before them. Nobody can jump that.
const CLIFF: i32 = 5;

pub mod curve {
    use super::Spot;

    /// How far a spot is from a line through all of `way`.
    pub fn away(way: &[Spot], [x, z]: Spot) -> f32 {
        let parts = way.windows(2).map(|ends| {
            let ([ax, az], [bx, bz]) = (ends[0], ends[1]);
            let (dx, dz) = (bx - ax, bz - az);
            let along = ((x - ax) * dx + (z - az) * dz) / (dx * dx + dz * dz);
            let along = along.clamp(0.0, 1.0);
            super::between([ax + dx * along, az + dz * along], [x, z])
        });
        parts.fold(f32::INFINITY, f32::min)
    }
}

/// Smooth, from 0 to 1, and different every `wide` metres.
pub fn noise([x, z]: Spot, wide: f32, which: u64) -> f32 {
    let (x, z) = (x / wide + 64.0, z / wide + 64.0);
    let (left, top) = (x.floor(), z.floor());
    let smooth = |n: f32| n * n * (3.0 - 2.0 * n);
    let (right, down) = (smooth(x - left), smooth(z - top));
    let at = |dx: u64, dz: u64| {
        let corner = (left as u64 + dx) << 32 | (top as u64 + dz) << 8 | which;
        Rng::new(corner).below(1 << 16) as f32 / 65536.0
    };
    let mix = |a: f32, b: f32, part: f32| a + (b - a) * part;
    mix(
        mix(at(0, 0), at(1, 0), right),
        mix(at(0, 1), at(1, 1), right),
        down,
    )
}

/// From 0 at `from` to 1 at `to` and beyond.
fn rise(from: f32, to: f32, n: f32) -> f32 {
    let part = ((n - from) / (to - from)).clamp(0.0, 1.0);
    part * part * (3.0 - 2.0 * part)
}

pub struct Ground {
    /// How many blocks high each column is, row by row.
    high: Vec<i32>,
    cover: Vec<Block>,
}

impl Ground {
    pub fn new() -> Self {
        let columns = || (0..SIZE[2]).flat_map(|z| (0..SIZE[0]).map(move |x| [x, z]));
        let mut high: Vec<i32> = columns().map(|at| hills(middle(at))).collect();
        level_off(&mut high);
        let cover = columns().map(|at| cover(middle(at))).collect();
        let mut ground = Self { high, cover };
        for at in columns() {
            let inside = from_edge(at);
            if inside < 0.0 {
                // In ledges, up to the edge.
                let ledges = (-inside / 3.0) as i32 * 2;
                let uneven = (noise(middle(at), 1.6, 9) * 2.6) as i32;
                let i = index(at);
                ground.high[i] = (ground.high[i] + CLIFF + ledges + uneven).min(SIZE[1] - 18);
                ground.cover[i] = match noise(middle(at), 2.2, 10) > 0.55 {
                    true => Block::Grass,
                    false => Block::Rock,
                };
            }
        }
        ground
    }

    pub fn high(&self, at: [i32; 2]) -> i32 {
        self.high[index(at)]
    }

    pub fn cover(&self, at: [i32; 2]) -> Block {
        self.cover[index(at)]
    }

    pub fn is_inside([x, z]: [i32; 2]) -> bool {
        (0..SIZE[0]).contains(&x) && (0..SIZE[2]).contains(&z)
    }

    pub fn fill(&self, level: &mut Level) {
        for z in 0..SIZE[2] {
            for x in 0..SIZE[0] {
                let (high, cover) = (self.high([x, z]), self.cover([x, z]));
                let below = match cover {
                    Block::Rock => Block::Rock,
                    _ if from_edge([x, z]) < 0.0 => Block::Rock,
                    _ => Block::Earth,
                };
                level.fill([x, 0, z], [x + 1, high - 1, z + 1], below);
                level.set([x, high - 1, z], cover);
            }
        }
    }
}

fn index([x, z]: [i32; 2]) -> usize {
    (z * SIZE[0] + x) as usize
}

/// The middle of a column.
pub fn middle(at: [i32; 2]) -> Spot {
    at.map(|n| (n as f32 + 0.5) * BLOCK_SIZE)
}

/// How many blocks further in than the foot of the rocks around it all.
pub fn from_edge([x, z]: [i32; 2]) -> f32 {
    let edge = x.min(z).min(SIZE[0] - 1 - x).min(SIZE[2] - 1 - z);
    edge as f32 - EDGE - EDGE_VARIES * noise(middle([x, z]), 7.0, 3)
}

fn hills(spot: Spot) -> i32 {
    let low = LOW as f32;
    let big = noise(spot, 15.0, 1) * 7.5 - 1.2;
    let small = noise(spot, 5.0, 2) * 1.8;
    let mut high = low + (big + small).max(0.0) * rise(2.0, 11.0, from_road(spot));
    // The tower stands on a hill, and the houses on even ground.
    for (at, wide, flat) in [
        (TOWER, 4.5, low + 5.0),
        (CABIN, 7.5, low + 1.0),
        (RUIN, 6.0, low + 2.0),
        (CAMP, 4.0, low + 1.0),
        (MEADOW, 7.0, low + 1.0),
    ] {
        high = flat + (high - flat) * rise(wide, wide + 9.0, between(at, spot));
    }
    let wet = STREAM as f32 + 1.0 + rise(WATER, 9.0, from_stream(spot)) * 8.0;
    let high = high.min(wet).round() as i32;
    match from_stream(spot) < WATER {
        true => STREAM,
        false => high.max(STREAM + 1),
    }
}

/// Take off whatever is more than one block higher than what is beside it.
fn level_off(high: &mut [i32]) {
    let [wide, _, long] = SIZE;
    for i in 0..high.len() {
        let (x, z) = (i as i32 % wide, i as i32 / wide);
        if x > 0 {
            high[i] = high[i].min(high[i - 1] + 1);
        }
        if z > 0 {
            high[i] = high[i].min(high[i - wide as usize] + 1);
        }
    }
    for i in (0..high.len()).rev() {
        let (x, z) = (i as i32 % wide, i as i32 / wide);
        if x < wide - 1 {
            high[i] = high[i].min(high[i + 1] + 1);
        }
        if z < long - 1 {
            high[i] = high[i].min(high[i + wide as usize] + 1);
        }
    }
}

fn cover(spot: Spot) -> Block {
    let (road, stream) = (from_road(spot), from_stream(spot));
    let ragged = noise(spot, 1.3, 5);
    if stream < WATER {
        return Block::Water;
    }
    if stream < WATER + 0.3 + ragged || road < ROAD - 0.5 + ragged * 0.7 {
        return Block::Gravel;
    }
    if road < ROAD + ragged * 1.2 {
        return Block::Earth;
    }
    let meadow = rise(8.0, 13.0, between(MEADOW, spot));
    match noise(spot, 6.0, 6) * 0.65 + ragged * 0.35 > 0.62 * meadow {
        true => Block::Grass,
        false => Block::Earth,
    }
}
