//! How high the ground is, and what it is covered with. It is the same in every raid.

use std::ops::Range;
use std::thread;

use super::lay::{
    BANK, BUNKERS, BUTTS, CAIRNS, CUT, CUTS, FOLDS, GATES, MAST, RIDGES, ROAD, ROADS, Ridge,
    SHELTER, TORS, TOWN, TOWN_WIDE, TRACK, TRACKS, VILLAGE, WATER, WET,
};
use super::{SIZE, STREAM, Spot, between, middle, place, wrecks};
use crate::level::rooms::lines::{away, nearest};
use crate::level::rooms::terrain::{level_off, noise, rise};
use crate::level::{BLOCK_SIZE, Block, Level};
use crate::utils::vec3::Vec3;

/// How deep the dug ways are, in blocks, how far from an end that is so, and how far apart their
/// ends are, in metres.
const DEEP: f32 = 4.0;
const DIPS: f32 = 5.0;
const EXITS: f32 = 30.0;

/// So many blocks from the edge there is the fence. Nobody gets past it.
pub const FENCE: i32 = 14;
/// It is worked out in so many parts at a time.
const PARTS: i32 = 8;

/// Even ground: how far from the middle it is even, and where it is as it would be without it.
struct Even {
    at: Spot,
    even: f32,
    wide: f32,
    high: f32,
}

fn evened() -> Vec<Even> {
    let one = |at: Spot, even: f32, wide: f32| Even {
        at,
        even,
        wide,
        high: wild(at),
    };
    let mut all = vec![
        one(TOWN, TOWN_WIDE, 62.0),
        one(VILLAGE, 17.0, 26.0),
        one(SHELTER, 10.0, 17.0),
        one(BUTTS, 11.0, 18.0),
        one(MAST, 6.5, 14.0),
    ];
    all.extend(GATES.map(|at| one(at, 6.0, 14.0)));
    all.extend(CAIRNS.map(|at| one(at, 4.0, 12.0)));
    all.extend(TORS.map(|at| one(at, 4.0, 12.0)));
    all.extend(FOLDS.map(|at| one(at, 7.0, 13.0)));
    all.extend(BUNKERS.map(|(at, _)| one(at, 5.0, 11.0)));
    let wrecks = wrecks::grounds().filter(|(at, _)| between(*at, TOWN) > TOWN_WIDE);
    all.extend(wrecks.map(|(at, wide)| one(at, wide, wide + 4.0)));
    all
}

pub struct Ground {
    /// How many blocks high each column is, row by row.
    high: Vec<i32>,
    cover: Vec<Block>,
    /// How far each is from the nearest way of any kind, less half of how wide that is, up to
    /// [`FAR`], in metres.
    ways: Vec<f32>,
}

/// Further than this from any way it does not matter how far.
const FAR: f32 = 24.0;

/// Work on all columns, row by row, several rows at a time.
fn columns<T: Send>(work: impl Fn([i32; 2]) -> T + Sync) -> Vec<T> {
    let work = &work;
    let rows = |rows: Range<i32>| rows.flat_map(|z| (0..SIZE[0]).map(move |x| [x, z]));
    thread::scope(|scope| {
        let part = |i: i32| i * SIZE[2] / PARTS..(i + 1) * SIZE[2] / PARTS;
        let working: Vec<_> = (0..PARTS)
            .map(|i| scope.spawn(move || rows(part(i)).map(work).collect::<Vec<T>>()))
            .collect();
        let done = working.into_iter().map(|one| one.join());
        // A panic there is one here too.
        done.flat_map(|part| part.unwrap_or_else(|why| std::panic::resume_unwind(why)))
            .collect()
    })
}

impl Ground {
    pub fn new() -> Self {
        let evened = evened();
        let mut high = columns(|at| {
            let spot = middle(at);
            match is_stream(spot) {
                true => STREAM,
                false => {
                    let high = (hills(spot, &evened) / BLOCK_SIZE).round() as i32;
                    high.clamp(STREAM + 1, SIZE[1] - 34)
                }
            }
        });
        level_off(&mut high, SIZE[0]);
        dig(&mut high);
        Self {
            cover: columns(|at| cover(middle(at), high[index(at)])),
            ways: columns(|at| ways(middle(at)).min(FAR)),
            high,
        }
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
    pub fn is_way(&self, at: [i32; 2], within: f32) -> bool {
        self.ways[index(at)] < within
    }

    pub fn fill(&self, level: &mut Level) {
        // Below the lowest of a square there is only earth, which is quick to fill in.
        const WIDE: i32 = 16;
        for z in (0..SIZE[2]).step_by(WIDE as usize) {
            for x in (0..SIZE[0]).step_by(WIDE as usize) {
                let to = [(x + WIDE).min(SIZE[0]), (z + WIDE).min(SIZE[2])];
                let square = || (z..to[1]).flat_map(|z| (x..to[0]).map(move |x| [x, z]));
                let low = square().map(|at| self.high(at)).min().unwrap_or(0);
                let low = (low - 5).max(0) / WIDE * WIDE;
                level.fill([x, 0, z], [to[0], low, to[1]], Block::Earth);
                for at in square() {
                    let (high, cover) = (self.high(at), self.cover[index(at)]);
                    let below = match cover {
                        Block::Rock | Block::Sand => cover,
                        _ => Block::Earth,
                    };
                    let [x, z] = at;
                    level.fill([x, low, z], [x + 1, high - 1, z + 1], below);
                    level.set([x, high - 1, z], cover);
                }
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

impl Ridge {
    fn at(&self, spot: Spot) -> f32 {
        let near = nearest(self.line, spot);
        // Its sides are not as straight as its line.
        if near.away > self.wide * 1.14 {
            return 0.0;
        }
        let (from, to) = (self.high[near.part], self.high[near.part + 1]);
        let high = from + (to - from) * near.share;
        let wide = self.wide * (0.88 + 0.26 * noise(spot, 11.0, 5));
        high * (1.0 - rise(0.0, wide, near.away))
    }
}

fn road(spot: Spot) -> f32 {
    let roads = ROADS.iter().map(|road| away(road, spot));
    roads.fold(f32::INFINITY, f32::min)
}

fn track(spot: Spot) -> f32 {
    let tracks = TRACKS.iter().map(|way| away(way, spot));
    tracks.fold(f32::INFINITY, f32::min)
}

fn ways(spot: Spot) -> f32 {
    let cuts = CUTS.iter().map(|cut| away(cut, spot));
    let cut = cuts.fold(f32::INFINITY, f32::min) - CUT - 0.4;
    let ways = [
        away(&WATER, spot) - WET,
        road(spot) - ROAD,
        track(spot) - TRACK,
    ];
    ways.into_iter().fold(cut, f32::min)
}

/// It goes through a pipe below the road.
fn is_stream(spot: Spot) -> bool {
    away(&WATER, spot) < WET && away(ROADS[0], spot) > ROAD + 0.6
}

/// How far a spot is into the lane from its sides, from 0 to 1, along all of it.
fn lane([x, z]: Spot) -> f32 {
    let along = rise(196.0, 210.0, x) * rise(400.0, 388.0, x);
    along * rise(16.0, 7.0, (z - SHELTER[1]).abs())
}

/// The land without anything that somebody made even, in metres.
fn wild(spot: Spot) -> f32 {
    let [x, z] = spot;
    let ridge = RIDGES.iter().map(|ridge| ridge.at(spot));
    let ridge = ridge.fold(0.0, f32::max);
    let lane = 1.0 - lane(spot);
    // The valley in the north is higher than the one with the stream.
    let base = 7.4 + rise(276.0, 226.0, z) * 4.0;
    let rolls = (noise(spot, 74.0, 11) - 0.5) * 9.0 * rise(12.0, 0.0, ridge) * lane;
    let base = base + rolls + (noise(spot, 24.0, 1) - 0.5) * 4.2 * (0.25 + 0.75 * lane);
    let base = base + noise(spot, 8.0, 2) * 1.5;
    let edges = rise(34.0, 0.0, x) * 7.0
        + rise(966.0, 1000.0, x) * 7.0
        + rise(496.0, 520.0, z) * 4.0
        + rise(24.0, 0.0, z) * 4.0;
    let rough = noise(spot, 5.0, 4) * 1.4 * rise(2.0, 10.0, ridge);
    // Gullies run down the slopes. Whoever looks across from another ridge does not see into them.
    let gullies =
        noise([x, z * 0.4], 8.5, 3) * -7.0 * rise(0.0, 8.0, ridge) * rise(30.0, 16.0, ridge);
    // And the open ground has hollows that are as deep as somebody is tall.
    let hollows = (noise(spot, 13.0, 10) - 0.45) * 4.6 * rise(3.0, 0.0, ridge);
    // They are shallow along the middle of the lane.
    let hollows = hollows * (0.15 + 0.85 * lane);
    let high = base + ridge + edges + rough + gullies + hollows;
    let water = STREAM as f32 * BLOCK_SIZE + 0.4;
    let valley = rise(WET, 21.0, away(&WATER, spot));
    water + (high - water) * valley
}

fn hills(spot: Spot, evened: &[Even]) -> f32 {
    let mut high = wild(spot);
    for one in evened {
        let away = between(one.at, spot);
        if away < one.wide {
            high = one.high + (high - one.high) * rise(one.even, one.wide, away);
        }
    }
    // The road goes over the stream on a bank, with a pipe below it.
    let water = away(&WATER, spot);
    if water < 14.0 {
        let crossing = STREAM as f32 * BLOCK_SIZE + 2.0;
        high = high.max(crossing - rise(ROAD + 0.4, ROAD + 4.0, away(ROADS[0], spot)) * 4.0);
    }
    let bank = BANK.at(spot);
    if bank > 0.0 {
        high = high.max(bank + wild([BUTTS[0], spot[1]]).min(high));
    }
    high
}

/// How deep a dug way is at a spot, in blocks. It ends beside a road and does not go through it.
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
    let deep = depths.fold(0.0, f32::max);
    match deep > 0.0 {
        true => (deep * rise(ROAD + 0.5, ROAD + 5.5, road(spot))).round() as i32,
        false => 0,
    }
}

/// Dig the ways into the ground. Along each of them one never has to climb.
fn dig(high: &mut [i32]) {
    let depths = columns(|at| depth(middle(at)));
    let all = (0..SIZE[2]).flat_map(|z| (0..SIZE[0]).map(move |x| [x, z]));
    let deep: Vec<([i32; 2], i32)> = all.zip(depths).filter(|(_, deep)| *deep > 0).collect();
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
    if is_stream(spot) && high == STREAM {
        return Block::Water;
    }
    if between(spot, TOWN) < TOWN_WIDE - 1.0 && road(spot) < ROAD + 0.3 {
        return Block::Asphalt;
    }
    if stream < WET + 0.4 + ragged || road(spot) < ROAD - 0.6 + ragged * 0.8 {
        return Block::Gravel;
    }
    if depth(spot) > 0 {
        return Block::Earth;
    }
    if BANK.at(spot) > 0.6 {
        return Block::Sand;
    }
    if track(spot) < TRACK - 0.7 + ragged * 0.9 {
        return Block::Earth;
    }
    // Rock looks out high up, and there is bog in the valley.
    let up = high as f32 * BLOCK_SIZE;
    let patch = noise(spot, 6.0, 8) * 0.6 + noise(spot, 2.1, 9) * 0.4;
    if patch > 0.98 - rise(12.0, 38.0, up) * 0.42 {
        return Block::Rock;
    }
    let bog = rise(16.0, 3.0, stream) * 0.22;
    match noise(spot, 9.0, 6) * 0.6 + ragged * 0.4 > 0.4 + bog {
        true => Block::Grass,
        false => Block::Earth,
    }
}
