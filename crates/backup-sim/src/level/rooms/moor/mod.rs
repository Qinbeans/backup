//! A moor in the hills where people used to learn to shoot, with a lane of 180 m for that.
//!
//! ```text
//!     the cairn ~~~~~ saddle ~~~~~ the mast      a ridge, with a pass in it
//!  shelter ............ the lane ........... butts
//!      ~~~~~~ spine ~~~~ pass ~~~~ spine ~~~~~    a lower ridge
//!   fold ========== stream ===== village =====
//!      hill             gate            hill
//! ```
//!
//! North is -z, and x goes east. One sees far, but from nowhere all of it: the ridges lie between
//! the lane, the valley of the stream and the gate. Sunken ways lead along below each open slope,
//! so that nobody has to cross one.
//!
//! The land is always the same, with all that people built on it. What grows and lies around, and
//! in which of the places for them there are chests, comes from the seed.

mod arrivals;
mod bunkers;
mod chests;
mod fences;
mod ground;
mod growing;
mod lines;
mod range;
mod summits;
mod village;
mod wrecks;

use ground::Ground;

use crate::level::{BLOCK_SIZE, Block, Cell, Level};
use crate::utils::rng::Rng;
use crate::utils::vec3::Vec3;

/// 240 m by 48 m by 192 m.
const SIZE: Cell = [480, 96, 384];
/// How high the water of the stream is, in blocks.
const STREAM: i32 = 6;

/// A place on the ground, in metres along x and z.
type Spot = [f32; 2];

/// What is on even ground, and how far around it is even.
const GATE: Spot = [121.0, 177.0];
const SHELTER: Spot = [31.0, 78.0];
const BUTTS: Spot = [207.0, 78.0];
const CAIRN: Spot = [64.0, 35.0];
const MAST: Spot = [194.0, 37.0];
const VILLAGE: Spot = [156.0, 129.0];
const FOLD: Spot = [66.0, 146.0];
const TOR: Spot = [184.0, 166.0];
/// On the saddle of the ridge, on the spine, and on the hill in the south-west.
const BUNKERS: [Spot; 3] = [[126.0, 38.0], [88.0, 110.5], [52.0, 168.0]];

/// A raid on the moor.
pub fn moor(seed: u64) -> Level {
    let mut land = Land::new();
    fences::build(&mut land);
    range::build(&mut land);
    bunkers::build(&mut land);
    summits::build(&mut land);
    village::build(&mut land);
    crossing(&mut land);
    wrecks::build(&mut land);
    let [x, z] = GATE;
    land.keep([x, z + 1.0], 4.0);
    // What one finds one's way by is always the same.
    growing::boulders(&mut land, &mut Rng::new(0x4d_4f_4f_52));
    let mut rng = Rng::new(seed ^ 0x4d_4f_4f_52);
    chests::build(&mut land, &mut rng);
    growing::build(&mut land, &mut rng);
    let Land {
        ground, mut level, ..
    } = land;
    level.spawn = ground.stand(cell(GATE));
    arrivals::build(&mut level, &ground);
    level
}

/// Where the road goes over the stream: the pipe below it, and low walls beside it.
fn crossing(land: &mut Land) {
    let ([x, z], y) = (cell([121.8, 146.0]), STREAM);
    for (from, side) in [(x - 6, -1), (x + 5, 1)] {
        let mouth = [from, y, z - 2];
        land.level
            .fill(mouth, [from + 1, y + 2, z + 1], Block::Pipe);
        for z in z - 6..z + 6 {
            let x = from - side;
            let y = land.ground.high([x, z]);
            land.level
                .fill([x, y, z], [x + 1, y + 2, z + 1], Block::Rock);
            land.take([x, z], [1, 1]);
        }
    }
}

/// The level while it is built, and where there is still room in it.
struct Land {
    level: Level,
    ground: Ground,
    /// Where something stands, column by column.
    taken: Vec<bool>,
    /// Where nothing may grow, although it is free, and how far around.
    kept: Vec<(Spot, f32)>,
}

impl Land {
    fn new() -> Self {
        let ground = Ground::new();
        let mut level = Level::filled(SIZE, Block::Air);
        level.has_sky = true;
        level.goes_on = true;
        ground.fill(&mut level);
        Self {
            level,
            taken: vec![false; (SIZE[0] * SIZE[2]) as usize],
            ground,
            kept: Vec::new(),
        }
    }

    fn keep(&mut self, spot: Spot, around: f32) {
        self.kept.push((spot, around));
    }

    fn take(&mut self, [x, z]: [i32; 2], [wide, deep]: [i32; 2]) {
        for z in z..z + deep {
            for x in x..x + wide {
                self.taken[(z * SIZE[0] + x) as usize] = true;
            }
        }
    }

    /// Whether nothing is there or within `gap` blocks of it, and nobody walks there.
    fn is_free(&self, [x, z]: [i32; 2], [wide, deep]: [i32; 2], gap: i32) -> bool {
        let spot = middle([x + wide / 2, z + deep / 2]);
        let half = wide.max(deep) as f32 * 0.25;
        let mut kept = self.kept.iter();
        let free = (z - gap..z + deep + gap).all(|z| {
            (x - gap..x + wide + gap)
                .all(|x| ground::is_within([x, z]) && !self.taken[(z * SIZE[0] + x) as usize])
        });
        free && kept.all(|(at, around)| between(*at, spot) > around + half)
            && !self.ground.is_way(spot, half + 0.6)
    }

    /// How high the ground is if it is even there.
    fn even(&self, [x, z]: [i32; 2], [wide, deep]: [i32; 2]) -> Option<i32> {
        let high = self.ground.high([x, z]);
        let mut all = (z..z + deep).flat_map(|z| (x..x + wide).map(move |x| [x, z]));
        all.all(|at| self.ground.high(at) == high).then_some(high)
    }

    /// The first block of something with its middle at a spot, on the ground there.
    fn corner(&self, spot: Spot, [wide, deep]: [i32; 2]) -> Cell {
        let [x, z] = cell(spot);
        [x - wide / 2, self.ground.high([x, z]), z - deep / 2]
    }
}

/// The column of blocks a spot is in.
fn cell(spot: Spot) -> [i32; 2] {
    spot.map(|metres| (metres / BLOCK_SIZE).floor() as i32)
}

/// The middle of a column.
fn middle(at: [i32; 2]) -> Spot {
    at.map(|n| (n as f32 + 0.5) * BLOCK_SIZE)
}

fn between([ax, az]: Spot, [bx, bz]: Spot) -> f32 {
    ((ax - bx) * (ax - bx) + (az - bz) * (az - bz)).sqrt()
}

/// A corner of blocks as a place in metres.
fn place([x, y, z]: Cell) -> Vec3 {
    Vec3::new(x as f32, y as f32, z as f32) * BLOCK_SIZE
}

#[cfg(test)]
mod tests;
