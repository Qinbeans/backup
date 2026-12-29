//! How high the ground is, and what it is covered with. It is the same in every raid.
//!
//! The mountain is smooth at first. Then it gets steps, with a rock face at the edge of each, and
//! at last the ways are cut into it, which leaves a drop on one side and a wall on the other.

use std::collections::VecDeque;
use std::ops::Range;
use std::thread;

use super::lay::*;
use super::{SIZE, Spot, between, middle, place, wrecks};
use crate::level::rooms::lines::{away, nearest};
use crate::level::rooms::terrain::{noise, rise};
use crate::level::{BLOCK_SIZE, Block, Level};
use crate::utils::vec3::Vec3;

/// How high the land around the mountain is, in metres.
const FOOT: f32 = 9.0;
/// One step of the mountain is so high, in metres. This part of its way it is a ledge, which
/// rises by that part of it.
const STEP: f32 = 8.5;
const LEDGE: f32 = 0.86;
const LEANS: f32 = 0.24;
/// Beside a way the ground is as it would be without it so far from its edge, in metres.
const BESIDE: f32 = 2.2;
/// So many blocks of rock are over the tunnel at least. Where there are fewer it is open.
const OVER: i32 = 10;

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
        high: smooth(at),
    };
    let mut all = vec![
        one(TOP, 12.0, 22.0),
        one(HORN, 5.5, 11.0),
        one(SHOULDER, 5.0, 11.0),
        one(HUT, 8.0, 14.0),
        one(MIDDLE, 11.0, 18.0),
        one(VALLEY, 15.0, 24.0),
        one(YARD, 12.0, 20.0),
        one(CAMP, 14.5, 25.0),
        // Where there are cars before the station.
        one([200.0, 356.0], 14.0, 22.0),
    ];
    all.extend(GATES.map(|at| one(at, 6.0, 14.0)));
    // The bridge is level.
    all.extend(BRIDGE.map(|at| Even {
        high: smooth([270.0, 236.0]),
        ..one(at, 3.0, 8.0)
    }));
    let wrecks = wrecks::grounds();
    all.extend(wrecks.map(|(at, wide)| one(at, wide, wide + 4.0)));
    all
}

/// Everything that takes longer to find out than to look up.
struct Plan {
    evened: Vec<Even>,
    /// Each way with how high it is at each of its points.
    ways: Vec<(&'static [Spot], Vec<f32>, f32)>,
}

impl Plan {
    fn new() -> Self {
        let evened = evened();
        let high = |spot: &Spot| {
            let mut on = evened
                .iter()
                .filter(|one| between(one.at, *spot) < one.even);
            on.next().map_or_else(|| smooth(*spot), |one| one.high)
        };
        let of = |ways: &[&'static [Spot]], wide: f32| {
            let all = ways.iter();
            all.map(|way| (*way, way.iter().map(high).collect(), wide))
                .collect::<Vec<_>>()
        };
        let ways = [of(&ROADS, ROAD), of(&PATHS, PATH)].concat();
        Self { ways, evened }
    }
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
        let plan = Plan::new();
        let shaped = columns(|at| hills(middle(at), &plan));
        let mut high: Vec<i32> = (shaped.iter())
            .map(|(high, _)| ((high / BLOCK_SIZE).round() as i32).clamp(2, SIZE[1] - 30))
            .collect();
        let steep: Vec<bool> = shaped.iter().map(|(_, steep)| *steep).collect();
        open_the_tunnel(&mut high);
        slope(&mut high, &steep);
        fill_the_pits(&mut high);
        let ways = columns(|at| way(middle(at)).min(FAR));
        Self {
            cover: columns(|at| cover(at, &high, ways[index(at)])),
            ways,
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

    /// Whether there is a road or a path within so many metres.
    pub fn is_way(&self, at: [i32; 2], within: f32) -> bool {
        self.ways[index(at)] < within
    }

    /// Whether there is so much rock above a part of the tunnel that begins here.
    pub fn covers_the_tunnel(&self, x: i32, from_z: i32, to_z: i32) -> bool {
        (from_z..to_z).all(|z| self.high([x, z]) >= TUNNEL + OVER - 2)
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
                    // High up there is nothing but rock below the grass.
                    let below = match cover {
                        Block::Rock => Block::Rock,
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

fn beside([x, z]: [i32; 2]) -> impl Iterator<Item = [i32; 2]> {
    let all = [[x - 1, z], [x + 1, z], [x, z - 1], [x, z + 1]];
    all.into_iter().filter(|at| is_inside(*at))
}

/// How far a spot is from the edge of the nearest way.
fn way(spot: Spot) -> f32 {
    let far = |ways: &[&[Spot]], wide: f32| {
        let all = ways.iter().map(|way| away(way, spot) - wide);
        all.fold(f32::INFINITY, f32::min)
    };
    far(&ROADS, ROAD).min(far(&PATHS, PATH))
}

/// The mountain without its steps and ways, in metres.
fn smooth(spot: Spot) -> f32 {
    let near = nearest(&TOPS, spot);
    let (from, to) = (HIGH[near.part], HIGH[near.part + 1]);
    let high = from + (to - from) * near.share;
    let wide = WIDE * (0.86 + 0.24 * noise(spot, 46.0, 5));
    let mountain = high * (1.0 - rise(0.0, wide, near.away));
    let rolls = (noise(spot, 40.0, 11) - 0.5) * 7.0 * rise(20.0, 0.0, mountain);
    let bumps = (noise(spot, 12.0, 1) - 0.5) * 3.0;
    // The land goes on a little higher, but for where the road leaves.
    let [x, z] = spot;
    let out = [30.0 - x, x - 370.0, 30.0 - z, z - 385.0];
    let edges = rise(0.0, 30.0, out.into_iter().fold(0.0, f32::max)) * 4.0;
    FOOT + mountain + rolls + bumps + edges
}

/// The same with steps where the rock is hard, and how much of them there is, from 0 to 1.
fn stepped(spot: Spot) -> (f32, f32) {
    let high = smooth(spot) + (noise(spot, 5.0, 4) - 0.5) * 1.2;
    let up = (high - FOOT - 5.0) / STEP;
    if up < 0.0 {
        return (high, 0.0);
    }
    let hard = rise(0.36, 0.5, noise(spot, 30.0, 20)) * rise(0.0, 0.5, up);
    let part = up - up.floor();
    let part = if part < LEDGE {
        part * LEANS
    } else {
        let past = (part - LEDGE) / (1.0 - LEDGE);
        LEDGE * LEANS + past * (1.0 - LEDGE * LEANS)
    };
    let steps = FOOT + 5.0 + (up.floor() + part) * STEP;
    (high + (steps - high) * hard, hard)
}

/// How high a spot is in the end, in metres, and whether it can be steeper there than one climbs.
fn hills(spot: Spot, plan: &Plan) -> (f32, bool) {
    let (mut high, hard) = stepped(spot);
    let mut is_steep = hard > 0.25;
    for one in &plan.evened {
        let away = between(one.at, spot);
        if away < one.wide {
            high = one.high + (high - one.high) * rise(one.even, one.wide, away);
            is_steep &= away > one.even;
        }
    }
    // The nearest way counts. Where two meet they are as high.
    let ways = plan.ways.iter().map(|(line, highs, wide)| {
        let near = nearest(line, spot);
        let (from, to) = (highs[near.part], highs[near.part + 1]);
        (near.away - wide, from + (to - from) * near.share)
    });
    let near = ways.min_by(|a, b| a.0.total_cmp(&b.0));
    if let Some((away, level)) = near.filter(|(away, _)| *away < BESIDE) {
        high = level + (high - level) * rise(0.0, BESIDE, away);
        is_steep = away > 0.3 && hard > 0.1;
    }
    let gorge = nearest(&GORGE, spot);
    let deep = DEEP[gorge.part] + (DEEP[gorge.part + 1] - DEEP[gorge.part]) * gorge.share;
    if gorge.away < BED + 3.0 && deep > 0.0 {
        high -= deep * rise(BED + 1.6, BED, gorge.away);
        is_steep = deep > 3.0 && gorge.away > BED - 0.8;
    }
    (high, is_steep)
}

/// Dig the way to each mouth of the tunnel.
fn open_the_tunnel(high: &mut [i32]) {
    for (z, xs) in [
        (WEST, 60..(HALL[0][0] * 2.0) as i32),
        (EAST, (HALL[1][0] * 2.0) as i32..740),
    ] {
        let rows = ((z - BORE) * 2.0) as i32..((z + BORE) * 2.0) as i32;
        for x in xs {
            let least = rows.clone().map(|z| high[index([x, z])]).min();
            if least.is_some_and(|least| least >= TUNNEL + OVER) {
                continue;
            }
            for z in rows.clone() {
                let here = &mut high[index([x, z])];
                *here = (*here).min(TUNNEL);
            }
        }
    }
}

/// Take off whatever is more than one block higher than what is beside it, but not where it is steep.
fn slope(high: &mut [i32], steep: &[bool]) {
    let mut work: VecDeque<usize> = (0..high.len()).collect();
    let at = |i: usize| [i as i32 % SIZE[0], i as i32 / SIZE[0]];
    while let Some(i) = work.pop_front() {
        for next in beside(at(i)).map(index) {
            if !steep[i] && !steep[next] && high[next] > high[i] + 1 {
                high[next] = high[i] + 1;
                work.push_back(next);
            }
        }
    }
}

/// Fill up every hollow that one could fall into and not get out of again, neither by climbing nor
/// by falling further.
fn fill_the_pits(high: &mut [i32]) {
    let mut is_out = vec![false; high.len()];
    let mut most = high.iter().copied().max().unwrap_or(0);
    let mut by_height: Vec<Vec<usize>> = vec![Vec::new(); most as usize + 1];
    let first = index(super::cell(VALLEY));
    is_out[first] = true;
    by_height[high[first] as usize].push(first);
    // From the lowest that is known up: whoever is beside it gets there from one block below, or falls.
    let mut low = 0;
    while low <= most {
        let Some(i) = by_height[low as usize].pop() else {
            low += 1;
            continue;
        };
        for next in beside([i as i32 % SIZE[0], i as i32 / SIZE[0]]).map(index) {
            if is_out[next] {
                continue;
            }
            is_out[next] = true;
            high[next] = high[next].max(high[i] - 1);
            by_height[high[next] as usize].push(next);
            low = low.min(high[next]);
            most = most.max(high[next]);
        }
    }
}

fn cover(at: [i32; 2], high: &[i32], way: f32) -> Block {
    let spot = middle(at);
    let here = high[index(at)];
    let ragged = noise(spot, 1.3, 7);
    let is_edge = beside(at).any(|next| (high[index(next)] - here).abs() > 1);
    if way < -0.5 + ragged * 0.8 {
        return Block::Gravel;
    }
    if is_edge {
        return Block::Rock;
    }
    let bed = nearest(&GORGE, spot);
    if bed.away < BED && (0.08..0.92).contains(&(bed.along / bed.long)) {
        return Block::Gravel;
    }
    // Further up there is more stone and less that grows.
    let up = here as f32 * BLOCK_SIZE;
    let patch = noise(spot, 7.0, 8) * 0.6 + noise(spot, 2.1, 9) * 0.4;
    let bare = rise(16.0, 74.0, up);
    if patch > 0.95 - bare * 0.62 {
        return Block::Rock;
    }
    if patch < bare * 0.36 {
        return Block::Gravel;
    }
    match noise(spot, 9.0, 6) * 0.6 + ragged * 0.4 > 0.36 {
        true => Block::Grass,
        false => Block::Earth,
    }
}
