//! A valley full of conifers, with a road and a stream through it.
//!
//! What one finds one's way by is always at the same place: the road, the stream and its
//! bridge, the cabin, the ruin, the watchtower, the old fence, the rocks and most of the big
//! trees. The seed plants the rest.

mod buildings;
mod ground;
mod growing;

use ground::{Ground, curve};
use growing::Planter;

use crate::level::{BLOCK_SIZE, Block, Cell, Level};
use crate::utils::rng::Rng;
use crate::utils::vec3::Vec3;

/// 92 m by 20 m by 92 m, with the rocks around it.
const SIZE: Cell = [184, 40, 184];

/// How high the ground is near the road, in blocks, and the water of the stream.
const LOW: i32 = 5;
const STREAM: i32 = 3;

/// From here on, places are in metres: x to the east and z to the south.
type Spot = [f32; 2];

const ROAD_WAY: [Spot; 9] = [
    [-2.0, 64.0],
    [10.0, 64.0],
    [22.0, 58.0],
    [34.0, 52.0],
    [54.0, 52.0],
    [62.0, 42.0],
    [70.0, 34.0],
    [80.0, 30.0],
    [94.0, 28.0],
];
const STREAM_WAY: [Spot; 9] = [
    [40.0, -2.0],
    [36.0, 12.0],
    [42.0, 24.0],
    [39.0, 38.0],
    [44.0, 47.0],
    [44.0, 57.0],
    [50.0, 66.0],
    [49.0, 78.0],
    [56.0, 94.0],
];
/// Half as wide as they are.
const ROAD: f32 = 1.7;
const WATER: f32 = 1.4;

const CABIN: Spot = [64.0, 25.0];
const RUIN: Spot = [21.0, 27.0];
const TOWER: Spot = [75.0, 70.0];
const MEADOW: Spot = [64.0, 57.0];
const CAMP: Spot = [26.0, 77.0];
const STONES: Spot = [18.0, 46.0];
const SPAWN: Spot = [11.0, 63.5];

/// How far from the player enemies come from at least, in metres. Nearer, one would see them
/// between the trees.
const NEAR: f32 = 20.0;
const LOOKS_AROUND: f32 = 26.0;

/// A raid outdoors.
pub fn forest(seed: u64) -> Level {
    let ground = Ground::new();
    let mut level = Level::filled(SIZE, Block::Air);
    level.has_sky = true;
    ground.fill(&mut level);
    let mut planter = Planter::new(ground);

    planter.keep(SPAWN, 3.0);
    buildings::bridge(&mut level, &mut planter);
    buildings::cabin(&mut level, &mut planter);
    buildings::ruin(&mut level, &mut planter);
    buildings::tower(&mut level, &mut planter);
    buildings::fence(&mut level, &mut planter);

    // Always the same first, and whatever is different fits in between.
    let mut same = Rng::new(0x57_4f4f_4453);
    planter.camp(&mut level, &mut same);
    planter.rocks(&mut level, &mut same);
    planter.border(&mut level, &mut same);
    planter.pines(&mut level, &mut same, 0.55);
    let mut rng = Rng::new(seed);
    planter.logs(&mut level, &mut rng);
    planter.crates(&mut level, &mut rng);
    planter.pines(&mut level, &mut rng, 0.6);
    planter.spruces(&mut level, &mut rng);

    let [x, z] = SPAWN;
    let floor = planter.ground.high(cell(SPAWN)) as f32 * BLOCK_SIZE;
    level.spawn = Vec3::new(x, floor, z);
    level.arrivals.near = NEAR;
    level.arrivals.around = Some(LOOKS_AROUND);
    level
}

/// The column of blocks a spot is in.
fn cell(spot: Spot) -> [i32; 2] {
    spot.map(|metres| (metres / BLOCK_SIZE).floor() as i32)
}

/// How far a spot is from the middle of the road, and from that of the stream.
fn from_road(spot: Spot) -> f32 {
    curve::away(&ROAD_WAY, spot)
}

fn from_stream(spot: Spot) -> f32 {
    curve::away(&STREAM_WAY, spot)
}

fn between([ax, az]: Spot, [bx, bz]: Spot) -> f32 {
    ((ax - bx) * (ax - bx) + (az - bz) * (az - bz)).sqrt()
}

#[cfg(test)]
mod tests;
