//! The land at both ends with its beaches, the lake, and the valley below. It is the same in every
//! raid.

use super::{CREST, DAM, LAKE, LANES, RIVER, ROAD, SIZE};
use crate::level::rooms::terrain::{level_off, noise, rise};
use crate::level::{BLOCK_SIZE, Block, Level};

/// The rocks at both ends begin so many blocks from the dam, or fewer in places.
const EDGE: f32 = 43.0;
const EDGE_VARIES: f32 = 8.0;
/// How much higher they are than the ground before them. Nobody jumps that from the roof of a car.
const CLIFF: i32 = 6;
/// The highest that they get, which leaves room for trees.
const TOP: i32 = 54;
/// So many blocks from the dry sand one has to wade, and then it is too deep for that.
const WADES: f32 = 4.0;
const DEEP: f32 = 10.0;
/// How far the sides of the valley come in, and where the river is along x.
const SIDES: f32 = 27.0;
const RIVER_X: [f32; 2] = [102.0, 154.0];

pub struct Ground {
    /// How many blocks high each column is, row by row.
    high: Vec<i32>,
    cover: Vec<Block>,
}

fn index([x, z]: [i32; 2]) -> usize {
    (z * SIZE[0] + x) as usize
}

fn columns() -> impl Iterator<Item = [i32; 2]> {
    (0..SIZE[2]).flat_map(|z| (0..SIZE[0]).map(move |x| [x, z]))
}

/// The middle of a column in metres.
fn middle(at: [i32; 2]) -> [f32; 2] {
    at.map(|n| (n as f32 + 0.5) * BLOCK_SIZE)
}

/// How many blocks a column is from the dam, or none if it is in line with that.
pub fn from_dam(x: i32) -> Option<i32> {
    match x {
        _ if x < DAM.0 => Some(DAM.0 - 1 - x),
        _ if x >= DAM.1 => Some(x - DAM.1),
        _ => None,
    }
}

/// How far a column of the land is in front of the rocks at its end. It is less than 0 on them.
pub fn from_rocks(at: [i32; 2]) -> f32 {
    let varies = EDGE_VARIES * noise(middle(at), 5.0, 31);
    from_dam(at[0]).map_or(EDGE, |away| EDGE - varies - away as f32)
}

/// How many blocks a column of the land is from the water. It is less than 0 in there.
fn from_water([x, z]: [i32; 2], away: i32) -> f32 {
    let near = (1.0 - away as f32 / 20.0).max(0.0);
    let line = 12.0 + 19.0 * near * near;
    let uneven = (noise(middle([x, z]), 4.0, 32) - 0.5) * 5.0;
    z as f32 + 0.5 - line - uneven * rise(0.0, 8.0, (LANES.0 - z) as f32)
}

/// How high the land is before the rocks are put on it, and what lies there.
fn land(at: [i32; 2], away: i32) -> (i32, Block) {
    let [_, z] = at;
    if (LANES.0..LANES.1).contains(&z) {
        let is_middle = z == (LANES.0 + LANES.1) / 2;
        let cover = if is_middle {
            Block::RoadLine
        } else {
            Block::Asphalt
        };
        return (ROAD, cover);
    }
    if z >= LANES.1 {
        return (ROAD, Block::Gravel);
    }
    let dry = from_water(at, away);
    if dry <= -DEEP {
        return (LAKE, Block::Lake);
    }
    if dry <= 0.0 {
        return (LAKE - i32::from(dry <= -WADES), Block::Water);
    }
    // As steep as it has to be to get to the road.
    let whole = dry + (LANES.0 - z) as f32;
    let up = (dry / whole * (ROAD - LAKE) as f32 * 1.1).ceil() as i32;
    let high = (LAKE + up).min(ROAD);
    let green = noise(middle(at), 3.0, 33) * 0.6 + noise(middle(at), 1.2, 34) * 0.4;
    let cover = match high >= ROAD - 1 {
        true if green > 0.56 => Block::Grass,
        true if green > 0.45 => Block::Earth,
        _ if dry < 1.6 && green > 0.5 => Block::Gravel,
        _ => Block::Sand,
    };
    (high, cover)
}

/// The valley below the dam.
fn valley(at: [i32; 2]) -> (i32, Block) {
    let [x, _] = at;
    let from_side = (x - DAM.0).min(DAM.1 - 1 - x) as f32;
    let uneven = noise(middle(at), 2.6, 35);
    let up = (SIDES - from_side + uneven * 5.0) * 1.75;
    if up > 0.0 {
        let cover = if uneven > 0.62 {
            Block::Grass
        } else {
            Block::Rock
        };
        return ((RIVER + 1 + up as i32).min(TOP - 3), cover);
    }
    let bank = (noise(middle(at), 3.0, 36) - 0.5) * 8.0;
    let x = x as f32 + bank;
    match RIVER_X[0] < x && x < RIVER_X[1] {
        true => (RIVER, Block::Lake),
        false if uneven > 0.55 => (RIVER + 1, Block::Grass),
        false => (RIVER + 1, Block::Gravel),
    }
}

impl Ground {
    pub fn new() -> Self {
        let first = |at: [i32; 2]| match from_dam(at[0]) {
            Some(away) => land(at, away),
            None if at[1] < CREST.0 => (LAKE, Block::Lake),
            None if at[1] < CREST.1 => (ROAD, Block::Concrete),
            None => valley(at),
        };
        let (mut high, mut cover): (Vec<_>, Vec<_>) = columns().map(first).unzip();
        // The road and what is beside it stays as it is.
        level_off(&mut high[..index([0, LANES.0])], SIZE[0]);
        for at in columns() {
            let Some(away) = from_dam(at[0]) else {
                continue;
            };
            // Rocks at the ends, and all along the south of the road.
            let south = at[1] - CREST.1;
            let inside = match south >= 0 {
                true => from_rocks(at).min(-0.5 - south as f32),
                false => from_rocks(at),
            };
            if inside >= 0.0 {
                continue;
            }
            let is_corner = away < 6 && south >= 0;
            let ledges = if is_corner {
                0
            } else {
                (-inside / 3.0) as i32 * 2
            };
            let uneven = (noise(middle(at), 1.6, 9) * 2.6) as i32;
            let i = index(at);
            high[i] = (high[i].max(LAKE) + CLIFF + ledges + uneven).min(TOP);
            cover[i] = match noise(middle(at), 2.2, 10) > 0.55 {
                true => Block::Grass,
                false => Block::Rock,
            };
        }
        Self { high, cover }
    }

    pub fn high(&self, at: [i32; 2]) -> i32 {
        self.high[index(at)]
    }

    pub fn cover(&self, at: [i32; 2]) -> Block {
        self.cover[index(at)]
    }

    pub fn fill(&self, level: &mut Level) {
        for [x, z] in columns() {
            let (high, cover) = (self.high([x, z]), self.cover([x, z]));
            level.fill([x, 0, z], [x + 1, high - 1, z + 1], Block::Rock);
            level.set([x, high - 1, z], cover);
            if cover == Block::Lake && high == LAKE {
                level.fill([x, high, z], [x + 1, SIZE[1], z + 1], Block::Brink);
            }
        }
    }
}
