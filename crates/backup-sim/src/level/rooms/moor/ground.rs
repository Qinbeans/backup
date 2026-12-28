//! How high the ground is, and what it is covered with. It is the same in every raid.

use super::lines::{away, nearest};
use super::{
    BUNKERS, BUTTS, CAIRN, FOLD, GATE, MAST, SHELTER, SIZE, STREAM, Spot, TOR, VILLAGE, between,
    middle, place, wrecks,
};
use crate::level::rooms::terrain::{level_off, noise, rise};
use crate::level::{BLOCK_SIZE, Block, Level};
use crate::utils::vec3::Vec3;

/// A ridge: its line, how high it is at each point of that in metres, and how far out its foot is.
pub struct Ridge<const N: usize> {
    pub line: [Spot; N],
    high: [f32; N],
    wide: f32,
}

const NORTH: Ridge<8> = Ridge {
    line: [
        [-10.0, 22.0],
        [36.0, 30.0],
        [64.0, 35.0],
        [96.0, 27.0],
        [127.0, 34.0],
        [162.0, 26.0],
        [194.0, 37.0],
        [250.0, 30.0],
    ],
    high: [11.0, 15.0, 21.5, 11.0, 9.0, 12.0, 18.5, 12.0],
    wide: 40.0,
};
/// It leaves a pass for the road.
pub const SPINE: Ridge<8> = Ridge {
    line: [
        [46.0, 122.0],
        [70.0, 119.0],
        [92.0, 116.0],
        [109.0, 113.0],
        [121.0, 110.0],
        [136.0, 107.0],
        [166.0, 105.0],
        [196.0, 107.0],
    ],
    high: [1.0, 9.5, 10.5, 9.0, 1.5, 9.0, 10.5, 1.0],
    wide: 18.0,
};
const SOUTH_WEST: Ridge<3> = Ridge {
    line: [[-10.0, 176.0], [30.0, 172.0], [60.0, 167.0]],
    high: [6.0, 6.5, 7.0],
    wide: 26.0,
};
const SOUTH_EAST: Ridge<4> = Ridge {
    line: [
        [166.0, 178.0],
        [184.0, 166.0],
        [206.0, 170.0],
        [250.0, 160.0],
    ],
    high: [5.0, 13.0, 8.0, 6.0],
    wide: 29.0,
};
/// Behind the targets, so that no shot leaves the lane.
const BANK: Ridge<2> = Ridge {
    line: [[218.0, 58.0], [218.0, 98.0]],
    high: [6.5, 6.5],
    wide: 8.0,
};

const WATER: [Spot; 7] = [
    [-5.0, 141.0],
    [38.0, 137.0],
    [82.0, 136.0],
    [122.0, 146.0],
    [152.0, 144.0],
    [196.0, 136.0],
    [246.0, 141.0],
];
/// Half as wide as they are.
const WET: f32 = 1.6;
const ROAD: f32 = 1.8;
const TRACK: f32 = 1.1;

/// From the gate over the stream and through the pass, and from there to both ends of the lane.
const ROADS: [&[Spot]; 2] = [
    &[
        [121.0, 200.0],
        [121.0, 176.0],
        [117.0, 160.0],
        [122.0, 146.0],
        [120.0, 128.0],
        [121.0, 110.0],
        [114.0, 97.0],
        [84.0, 87.0],
        [40.0, 86.0],
    ],
    &[[121.0, 110.0], [130.0, 95.0], [170.0, 88.0], [198.0, 96.0]],
];
/// Where only feet have gone.
const TRACKS: [&[Spot]; 4] = [
    &[[36.0, 70.0], [44.0, 54.0], [64.0, 38.0]],
    &[[203.0, 64.0], [208.0, 50.0], [196.0, 40.0]],
    &[
        [121.0, 130.0],
        [136.0, 130.0],
        [168.0, 129.0],
        [190.0, 146.0],
        [184.0, 162.0],
    ],
    &[[114.0, 156.0], [88.0, 152.0], [68.0, 150.0], [56.0, 164.0]],
];

/// Ways that have been dug, along below the open slopes. One gets in and out at both ends and,
/// if they are long, in between.
const CUTS: [&[Spot]; 7] = [
    // Along the lane, on its south side.
    &[[46.0, 93.0], [64.0, 97.0], [84.0, 95.0], [106.0, 101.0]],
    &[[134.0, 100.0], [152.0, 95.0], [172.0, 94.0], [196.0, 90.0]],
    // And on its north side.
    &[
        [42.0, 66.0],
        [62.0, 65.0],
        [80.0, 60.0],
        [102.0, 64.0],
        [120.0, 58.0],
    ],
    &[[136.0, 58.0], [158.0, 62.0], [180.0, 58.0], [198.0, 64.0]],
    // From the lane up to the saddle.
    &[[122.0, 74.0], [130.0, 60.0], [124.0, 45.0]],
    // From the road to the village, and on to the hill.
    &[
        [126.0, 158.0],
        [142.0, 152.0],
        [160.0, 154.0],
        [174.0, 160.0],
    ],
    // From the fold to the pass.
    &[[72.0, 138.0], [88.0, 130.0], [108.0, 126.0], [117.0, 118.0]],
];
const CUT: f32 = 1.3;
/// How deep they are, in blocks, how far from an end that is so, and how far apart their ends are,
/// in metres.
const DEEP: f32 = 4.0;
const DIPS: f32 = 5.0;
const EXITS: f32 = 30.0;

/// Even ground: how far from the middle it is even, and where it is as it would be without it.
const EVEN: [(Spot, [f32; 2]); 11] = [
    (GATE, [7.0, 15.0]),
    (SHELTER, [10.0, 17.0]),
    (BUTTS, [11.0, 18.0]),
    (CAIRN, [4.0, 12.0]),
    (MAST, [6.5, 14.0]),
    (VILLAGE, [14.0, 20.0]),
    (FOLD, [7.0, 13.0]),
    (TOR, [4.0, 12.0]),
    (BUNKERS[0], [5.0, 11.0]),
    (BUNKERS[1], [5.0, 10.0]),
    (BUNKERS[2], [5.0, 11.0]),
];

/// So many blocks from the edge there is the fence. Nobody gets past it.
pub const FENCE: i32 = 14;

pub struct Ground {
    /// How many blocks high each column is, row by row.
    high: Vec<i32>,
    cover: Vec<Block>,
}

impl Ground {
    pub fn new() -> Self {
        let columns = || (0..SIZE[2]).flat_map(|z| (0..SIZE[0]).map(move |x| [x, z]));
        let evened = even_heights();
        let height = |spot: Spot| (hills(spot, &evened) / BLOCK_SIZE).round() as i32;
        let mut high: Vec<i32> = columns()
            .map(|at| match is_stream(middle(at)) {
                true => STREAM,
                false => height(middle(at)).clamp(STREAM + 1, SIZE[1] - 30),
            })
            .collect();
        level_off(&mut high, SIZE[0]);
        dig(&mut high);
        let cover = columns().map(|at| cover(middle(at), high[index(at)]));
        let cover = cover.collect();
        Self { high, cover }
    }

    pub fn high(&self, at: [i32; 2]) -> i32 {
        self.high[index(at)]
    }

    /// Where somebody stands in a column, in its middle.
    pub fn stand(&self, at: [i32; 2]) -> Vec3 {
        let high = self.high(at);
        place([at[0], high, at[1]]) + Vec3::new(0.25, 0.0, 0.25)
    }

    /// Whether there is a road, a stream or a dug way within so many metres.
    pub fn is_way(&self, spot: Spot, within: f32) -> bool {
        away(&WATER, spot) < WET + within
            || ROADS.iter().any(|road| away(road, spot) < ROAD + within)
            || TRACKS.iter().any(|way| away(way, spot) < TRACK + within)
            || CUTS.iter().any(|cut| away(cut, spot) < CUT + 0.4 + within)
    }

    pub fn fill(&self, level: &mut Level) {
        for z in 0..SIZE[2] {
            for x in 0..SIZE[0] {
                let (high, cover) = (self.high([x, z]), self.cover[index([x, z])]);
                let below = match cover {
                    Block::Rock | Block::Sand => cover,
                    _ => Block::Earth,
                };
                level.fill([x, 0, z], [x + 1, high - 1, z + 1], below);
                level.set([x, high - 1, z], cover);
            }
        }
    }
}

pub fn is_inside([x, z]: [i32; 2]) -> bool {
    (0..SIZE[0]).contains(&x) && (0..SIZE[2]).contains(&z)
}

/// Whether it is inside the fence.
pub fn is_within([x, z]: [i32; 2]) -> bool {
    (FENCE + 1..SIZE[0] - FENCE - 1).contains(&x) && (FENCE + 1..SIZE[2] - FENCE - 1).contains(&z)
}

fn index([x, z]: [i32; 2]) -> usize {
    (z * SIZE[0] + x) as usize
}

impl<const N: usize> Ridge<N> {
    fn at(&self, spot: Spot) -> f32 {
        let near = nearest(&self.line, spot);
        let (from, to) = (self.high[near.part], self.high[near.part + 1]);
        let high = from + (to - from) * near.share;
        // Its sides are not as straight as its line.
        let wide = self.wide * (0.88 + 0.26 * noise(spot, 11.0, 5));
        high * (1.0 - rise(0.0, wide, near.away))
    }
}

/// It goes through a pipe below the road.
fn is_stream(spot: Spot) -> bool {
    away(&WATER, spot) < WET && away(ROADS[0], spot) > ROAD + 0.6
}

/// The land without anything that somebody made even, in metres.
fn wild(spot: Spot) -> f32 {
    let [x, z] = spot;
    let hills = [NORTH.at(spot), SOUTH_WEST.at(spot), SOUTH_EAST.at(spot)];
    let hill = hills.into_iter().fold(0.0, f32::max);
    let ridge = SPINE.at(spot).max(hill);
    let lane = 0.25 + 0.75 * rise(7.0, 17.0, (z - 77.0).abs());
    let base = 7.6 + (noise(spot, 24.0, 1) - 0.5) * 4.2 * lane + noise(spot, 8.0, 2) * 1.5;
    // The lane is lower in its middle, but never flat.
    let edges =
        rise(26.0, 0.0, x) * 5.0 + rise(214.0, 240.0, x) * 5.0 + rise(178.0, 192.0, z) * 3.0;
    let rough = noise(spot, 5.0, 4) * 1.4 * rise(2.0, 10.0, ridge);
    // Gullies run down the slopes. Whoever looks across from another ridge does not see into them.
    let gullies =
        noise([x, z * 0.4], 8.5, 3) * -6.5 * rise(0.0, 8.0, hill) * rise(22.0, 14.0, hill);
    // And the open ground has hollows that are as deep as somebody is tall.
    let hollows = (noise(spot, 13.0, 10) - 0.45) * 4.6 * rise(3.0, 0.0, ridge);
    // They are shallow along the middle of the lane.
    let hollows = hollows * (0.15 + 0.85 * rise(6.0, 13.0, (z - 77.0).abs()));
    let high = base + ridge + edges + rough + gullies + hollows;
    let water = STREAM as f32 * BLOCK_SIZE + 0.4;
    let valley = rise(WET, 21.0, away(&WATER, spot));
    water + (high - water) * valley
}

fn even_heights() -> [f32; EVEN.len()] {
    EVEN.map(|(at, _)| wild(at))
}

fn hills(spot: Spot, evened: &[f32; EVEN.len()]) -> f32 {
    let mut high = wild(spot);
    for ((at, [even, wide]), flat) in EVEN.into_iter().zip(evened) {
        high = flat + (high - flat) * rise(even, wide, between(at, spot));
    }
    // The road goes over the stream on a bank, with a pipe below it.
    let road = away(ROADS[0], spot);
    let crossing = STREAM as f32 * BLOCK_SIZE + 2.0;
    let bank = crossing - rise(ROAD + 0.4, ROAD + 4.0, road) * 4.0;
    if away(&WATER, spot) < 14.0 {
        high = high.max(bank);
    }
    for (at, wide) in wrecks::grounds() {
        let flat = wild(at);
        high = flat + (high - flat) * rise(wide, wide + 4.0, between(at, spot));
    }
    high.max(BANK.at(spot) + wild([BUTTS[0], spot[1]]).min(high))
}

/// How deep a dug way is at a spot, in blocks.
fn depth(spot: Spot) -> i32 {
    let depths = CUTS.iter().map(|cut| {
        let near = nearest(cut, spot);
        if near.away > CUT {
            return 0.0;
        }
        let parts = (near.long / EXITS).round().max(1.0);
        let long = near.long / parts;
        let along = near.along % long;
        let out = along.min(long - along).max(0.0);
        (out / DIPS).min(1.0) * DEEP
    });
    depths.fold(0.0, f32::max).round() as i32
}

/// Dig the ways into the ground. Along each of them one never has to climb.
fn dig(high: &mut [i32]) {
    let columns = (0..SIZE[2]).flat_map(|z| (0..SIZE[0]).map(move |x| [x, z]));
    let deep: Vec<([i32; 2], i32)> = columns
        .map(|at| (at, depth(middle(at))))
        .filter(|(_, deep)| *deep > 0)
        .collect();
    for (at, deep) in &deep {
        high[index(*at)] = (high[index(*at)] - deep).max(STREAM + 1);
    }
    let mut is_dug = vec![false; high.len()];
    for (at, _) in &deep {
        is_dug[index(*at)] = true;
    }
    loop {
        let mut is_done = true;
        for ([x, z], _) in &deep {
            for beside in [[x - 1, *z], [x + 1, *z], [*x, z - 1], [*x, z + 1]] {
                let (here, beside) = (index([*x, *z]), index(beside));
                if is_dug[beside] && high[here] > high[beside] + 1 {
                    high[here] = high[beside] + 1;
                    is_done = false;
                }
            }
        }
        if is_done {
            return;
        }
    }
}

fn cover(spot: Spot, high: i32) -> Block {
    let ragged = noise(spot, 1.3, 7);
    let stream = away(&WATER, spot);
    let road = ROADS.iter().map(|road| away(road, spot));
    let road = road.fold(f32::INFINITY, f32::min);
    if is_stream(spot) && high == STREAM {
        return Block::Water;
    }
    if stream < WET + 0.4 + ragged || road < ROAD - 0.6 + ragged * 0.8 {
        return Block::Gravel;
    }
    if depth(spot) > 0 {
        return Block::Earth;
    }
    if BANK.at(spot) > 0.6 {
        return Block::Sand;
    }
    let track = TRACKS.iter().map(|way| away(way, spot));
    if track.fold(f32::INFINITY, f32::min) < TRACK - 0.7 + ragged * 0.9 {
        return Block::Earth;
    }
    // Rock looks out high up, and there is bog in the valley.
    let up = high as f32 * BLOCK_SIZE;
    let patch = noise(spot, 6.0, 8) * 0.6 + noise(spot, 2.1, 9) * 0.4;
    if patch > 0.98 - rise(12.0, 30.0, up) * 0.42 {
        return Block::Rock;
    }
    let bog = rise(16.0, 3.0, stream) * 0.22;
    match noise(spot, 9.0, 6) * 0.6 + ragged * 0.4 > 0.4 + bog {
        true => Block::Grass,
        false => Block::Earth,
    }
}

#[cfg(test)]
pub fn cuts() -> impl Iterator<Item = &'static [Spot]> {
    CUTS.into_iter()
}
