//! A moor in the hills where people used to learn to shoot: a kilometre from one end to the other.
//!
//! ```text
//!   ~~~~ cairn ~~~~~ saddle ~~~~~ mast ~~~~ saddle ~~~~   the ridge in the north
//!   gate == the lane ==== knoll ======= houses ==== gate  a valley with a road
//!     ~~~~~~~ pass ~~~~~~~~~~~~ pass ~~~~~~~~~~~~         the ridge in the middle
//!   gate ============== stream ======================     a valley with a road and a stream
//!       knoll       knoll    town          knoll == gate
//!   ~~~~~~~~~~ cairn ~~~~~ saddle ~~~~~ saddle ~~~~~~~    the ridge in the south
//! ```
//!
//! North is -z, and x goes east. One sees far, but from nowhere all of it: ridges and the spurs that
//! run down from them lie across every view, and the tops face each other over the valleys. Sunken
//! ways lead along below each open slope and across, so that nobody has to be seen.
//!
//! The land is always the same, with all that people built on it. What grows and lies around, in
//! which of the places for them there are chests, and where one starts comes from the seed.

mod arrivals;
mod bunkers;
mod chests;
mod fences;
mod ground;
mod growing;
mod lay;
mod lines;
mod lookouts;
mod range;
mod summits;
mod town;
mod village;
mod wrecks;

use ground::Ground;
use lay::GATES;

use crate::level::{BLOCK_SIZE, Block, Cell, Level};
use crate::utils::rng::Rng;
use crate::utils::vec3::Vec3;

/// 1000 m by 64 m by 520 m.
const SIZE: Cell = [2000, 128, 1040];
/// How high the water of the stream is, in blocks.
const STREAM: i32 = 6;

/// A place on the ground, in metres along x and z.
type Spot = [f32; 2];

/// A raid on the moor.
pub fn moor(seed: u64) -> Level {
    let mut land = Land::new();
    fences::build(&mut land);
    range::build(&mut land);
    bunkers::build(&mut land);
    summits::build(&mut land);
    town::build(&mut land);
    village::build(&mut land);
    crossing(&mut land);
    wrecks::build(&mut land);
    for gate in GATES {
        land.keep(gate, 4.0);
    }
    // What one finds one's way by is always the same.
    growing::boulders(&mut land, &mut Rng::new(0x4d_4f_4f_52));
    let mut rng = Rng::new(seed ^ 0x4d_4f_4f_52);
    chests::build(&mut land, &mut rng);
    growing::build(&mut land, &mut rng);
    let Land {
        ground, mut level, ..
    } = land;
    level.spawn = ground.stand(cell(GATES[(seed % GATES.len() as u64) as usize]));
    arrivals::build(&mut level, &ground);
    lookouts::build(&mut level, &ground);
    level
}

/// Where the road goes over the stream: the pipe below it, and low walls beside it.
fn crossing(land: &mut Land) {
    let ([x, z], y) = (cell([518.0, 316.0]), STREAM);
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
            && !self.ground.is_way(cell(spot), half + 0.6)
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
