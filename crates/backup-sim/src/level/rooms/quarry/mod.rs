//! A quarry under the sun: 320 m from side to side, and a pit in it that is 180 m wide and 32 m deep.
//!
//! ```text
//!  gate \     head house        store           north is -z, and x goes east
//!        `-.     |                      .--- gate
//!   office  `road.______________ .     /        44 m: the land around, with heaps and huts
//!       |   /  __ledge________  \ \    |
//!       |  /  /  .--road----. \  \ \   |        two roads that wind down like the threads of a
//!       | |  |  /  bottom    \ |  | |  |        screw, with a rock face and a ledge between them
//!       | |  |  |  STUMP     | |  | |  |
//!       |  \  \  \ plant   _/ /  / /   |        12 m: the bottom, with the four mouths of the mines
//!       |   \  `-- | | ---' /  /   road
//!   huts|    `----|c|-----'__/   workshop       5 to 12 m: the mines, in a ring below the roads
//!        `--------|_|--------'
//!  gate /        tower
//! ```
//!
//! One gets down and up again on two roads and over screes, beside the conveyor from the plant to the
//! tower, through the mines to the head house, and through them to a road in the west.
//!
//! It is no place for long guns: berms lie along the roads, boards stand around the edge, and in the
//! middle there is a stump of rock. The air is clear, so nothing else keeps one from seeing far.
//!
//! The land is always the same, with all that people built on it. What grows, in which of the
//! places for them there are chests, and where one starts comes from the seed.

mod arrivals;
mod below;
mod berms;
mod chests;
mod diggers;
mod fences;
mod ground;
mod growing;
mod headhouse;
mod lamps;
mod lay;
mod mines;
mod pit;
mod plant;
mod stacks;
mod timber;
mod wrecks;
mod yards;

use ground::Ground;
use lay::GATES;

use crate::level::{BLOCK_SIZE, Block, Cell, Level};
use crate::utils::rng::Rng;
use crate::utils::vec3::Vec3;

/// 320 m by 72 m by 320 m.
const SIZE: Cell = [640, 144, 640];

/// A place on the ground, in metres along x and z.
type Spot = [f32; 2];

/// What makes its numbers others than those of the other maps.
const OWN: u64 = 0x5155_4152_5259;

/// A raid in the quarry.
pub fn quarry(seed: u64) -> Level {
    let mut land = Land::new();
    fences::build(&mut land);
    let dug = mines::build(&mut land);
    timber::build(&mut land, &dug);
    below::build(&mut land);
    timber::rails(&mut land);
    berms::build(&mut land);
    plant::build(&mut land);
    headhouse::build(&mut land);
    yards::build(&mut land);
    lamps::build(&mut land);
    diggers::build(&mut land);
    wrecks::build(&mut land);
    for gate in GATES {
        land.keep(gate, 4.0);
    }
    for (mouth, _) in mines::KNOTS.iter().take(mines::MOUTHS) {
        land.keep(*mouth, 5.0);
    }
    // What one finds one's way by is always the same.
    let mut same = Rng::new(OWN);
    stacks::build(&mut land, &mut same);
    growing::boulders(&mut land, &mut same);
    let mut rng = Rng::new(seed ^ OWN);
    chests::build(&mut land, &mut rng);
    growing::build(&mut land, &mut rng);
    let Land {
        ground, mut level, ..
    } = land;
    level.spawn = ground.stand(cell(GATES[(seed % GATES.len() as u64) as usize]));
    arrivals::build(&mut level, &ground);
    level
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

    /// Whether nothing is there or within `gap` blocks of it, and nobody drives there.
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
