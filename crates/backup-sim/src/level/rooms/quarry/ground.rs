//! How high the ground is, and what it is covered with. It is the same in every raid.

use std::collections::VecDeque;
use std::ops::Range;
use std::thread;

use super::lay::*;
use super::pit::{self, Part};
use super::{SIZE, Spot, middle, mines, place, wrecks};
use crate::level::rooms::lines::away;
use crate::level::rooms::terrain::{noise, rise};
use crate::level::{BLOCK_SIZE, Block, Level};
use crate::utils::vec3::Vec3;

/// So many blocks from the edge there is the fence. Nobody gets past it.
pub const FENCE: i32 = 14;
/// It is worked out in so many parts at a time.
const PARTS: i32 = 8;
/// So many blocks of earth lie on the rock around the pit.
const EARTH: i32 = 3;

pub struct Ground {
    /// How many blocks high each column is, row by row.
    high: Vec<i32>,
    cover: Vec<Block>,
    parts: Vec<Part>,
    /// How far each is from the edge of the nearest road, in metres. Below 0 it is on it.
    ways: Vec<f32>,
}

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
        let shaped = columns(|at| {
            let spot = middle(at);
            let place = pit::at(spot);
            let metres = match place.part {
                Part::Around => around(spot) + heaps(spot),
                Part::Bottom => place.high + heaps(spot),
                _ => place.high,
            };
            let high = (metres / BLOCK_SIZE).round() as i32;
            let dug = mines::cut(spot, high);
            (dug, place.part, dug < high)
        });
        let mut high: Vec<i32> = shaped.iter().map(|(high, ..)| *high).collect();
        let parts: Vec<Part> = shaped.iter().map(|(_, part, _)| *part).collect();
        let steep: Vec<bool> = (shaped.iter())
            .map(|(_, part, dug)| *dug || matches!(part, Part::Face | Part::Ledge))
            .collect();
        slope(&mut high, &steep);
        wrecks::level_off(&mut high);
        fill_the_pits(&mut high);
        let ways = columns(|at| {
            let near = WAYS.iter().map(|way| away(way, middle(at)) - WAY);
            near.fold(f32::INFINITY, f32::min)
        });
        Self {
            cover: columns(|at| cover(at, &high, &parts, ways[index(at)])),
            ways,
            parts,
            high,
        }
    }

    pub fn high(&self, at: [i32; 2]) -> i32 {
        self.high[index(at)]
    }

    pub fn part(&self, at: [i32; 2]) -> Part {
        self.parts[index(at)]
    }

    /// Where somebody stands in a column, in its middle.
    pub fn stand(&self, at: [i32; 2]) -> Vec3 {
        let high = self.high(at);
        place([at[0], high, at[1]]) + Vec3::new(0.25, 0.0, 0.25)
    }

    /// Whether there is a road within so many metres.
    pub fn is_way(&self, at: [i32; 2], within: f32) -> bool {
        self.ways[index(at)] < within
    }

    pub fn fill(&self, level: &mut Level) {
        // Below the lowest of a square there is only rock, which is quick to fill in.
        const WIDE: i32 = 16;
        for z in (0..SIZE[2]).step_by(WIDE as usize) {
            for x in (0..SIZE[0]).step_by(WIDE as usize) {
                let to = [(x + WIDE).min(SIZE[0]), (z + WIDE).min(SIZE[2])];
                let square = || (z..to[1]).flat_map(|z| (x..to[0]).map(move |x| [x, z]));
                let low = square().map(|at| self.high(at)).min().unwrap_or(0);
                let low = (low - EARTH - 1).max(0) / WIDE * WIDE;
                level.fill([x, 0, z], [to[0], low, to[1]], Block::Rock);
                for at in square() {
                    let (high, cover) = (self.high(at), self.cover[index(at)]);
                    let [x, z] = at;
                    level.fill([x, low, z], [x + 1, high - 1, z + 1], Block::Rock);
                    if self.part(at) == Part::Around && cover != Block::Rock {
                        level.fill([x, high - EARTH, z], [x + 1, high, z + 1], Block::Earth);
                    }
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

pub fn index([x, z]: [i32; 2]) -> usize {
    (z * SIZE[0] + x) as usize
}

fn beside([x, z]: [i32; 2]) -> impl Iterator<Item = [i32; 2]> {
    let all = [[x - 1, z], [x + 1, z], [x, z - 1], [x, z + 1]];
    all.into_iter().filter(|at| is_inside(*at))
}

/// The land around the pit, in metres. It is even beside the pit and on its ways.
fn around(spot: Spot) -> f32 {
    let far = super::between(spot, PIT) - pit::ends(spot)[0];
    let ways = WAYS.iter().map(|way| away(way, spot) - WAY);
    let ways = ways.fold(f32::INFINITY, f32::min);
    let rolls = (noise(spot, 26.0, 42) - 0.35) * 4.0 + (noise(spot, 8.0, 43) - 0.5) * 1.2;
    let free = rise(5.0, 14.0, far) * rise(0.5, 6.0, ways) * rise(0.0, 4.0, from_yard(spot));
    RIM as f32 * BLOCK_SIZE + rolls * free
}

/// How far a spot is from the nearest even yard, in metres.
fn from_yard([x, z]: Spot) -> f32 {
    let each = YARDS.iter().map(|[[ax, az], [bx, bz]]| {
        let out = [(ax - x).max(x - bx), (az - z).max(z - bz)];
        out[0].max(out[1]).max(0.0)
    });
    each.fold(f32::INFINITY, f32::min)
}

/// How much of the heaps lies on a spot, in metres.
fn heaps(spot: Spot) -> f32 {
    let each = HEAPS.iter().map(|(at, wide, high)| {
        let far = super::between(*at, spot) + (noise(spot, 5.0, 48) - 0.5) * wide * 0.3;
        high * (1.0 - rise(wide * 0.12, *wide, far))
    });
    each.fold(0.0, f32::max)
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
    let first = index(super::cell(START));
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

fn cover(at: [i32; 2], high: &[i32], parts: &[Part], way: f32) -> Block {
    let spot = middle(at);
    let here = high[index(at)];
    let ragged = noise(spot, 1.3, 7);
    let patch = noise(spot, 7.0, 8) * 0.6 + noise(spot, 2.1, 9) * 0.4;
    let is_edge = beside(at).any(|next| (high[index(next)] - here).abs() > 1);
    let heap = heaps(spot);
    let pond = super::between(spot, POND.0) + (noise(spot, 3.0, 49) - 0.5) * 4.0;
    match parts[index(at)] {
        Part::Bottom if pond < POND.1 && here == BOTTOM => Block::Water,
        Part::Bottom | Part::Around if heap > 0.5 && patch < 0.42 => Block::Earth,
        Part::Bottom | Part::Around if heap > 0.5 => Block::Gravel,
        Part::Face => Block::Rock,
        _ if is_edge => Block::Rock,
        Part::Road if patch > 0.72 => Block::Earth,
        Part::Road => Block::Gravel,
        Part::Ledge | Part::Bottom if patch > 0.55 => Block::Gravel,
        Part::Ledge => Block::Rock,
        Part::Scree if patch > 0.6 => Block::Rock,
        Part::Scree => Block::Gravel,
        Part::Bottom if patch < 0.3 => Block::Earth,
        Part::Bottom => Block::Sand,
        Part::Around if way < ragged * 0.8 - 0.5 => Block::Gravel,
        Part::Around if patch > 0.66 => Block::Gravel,
        Part::Around if patch * 0.7 + ragged * 0.3 > 0.42 => Block::Grass,
        Part::Around => Block::Earth,
    }
}
