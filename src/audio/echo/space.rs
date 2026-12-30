//! How large the place is that somebody stands in, and whether it is one at all.

use std::f32::consts::TAU;

use backup_sim::level::Level;
use backup_sim::utils::vec3::Vec3;

/// How many ways are looked along to the sides, and how far up those go, in degrees.
const SIDES: u8 = 12;
const LEVEL: f32 = 2.0;
/// The same for those that look for a roof.
const UP: [(u8, f32); 3] = [(1, 90.0), (4, 65.0), (8, 35.0)];
const STEEP: usize = 2;
/// How many of the steep ones of those may miss. Below a cliff most do, and that is outside.
const GAPS: usize = 1;
/// What is further away than this many metres sends nothing back that is heard.
const LOST: f32 = 90.0;
/// How much of the way up has to be shut for a place to sound like one, and from where on it does fully.
const ROOFED: [f32; 2] = [0.55, 0.9];
/// The same for the way to the sides: below a roof on posts there is nothing.
const WALLED: [f32; 2] = [0.25, 0.7];
/// How far before a wall it is looked whether the roof goes on up to there, in metres.
const BEFORE: f32 = 0.3;

/// What one would sound like that is so large.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A house, a hut or a small store.
    Room,
    /// Narrow and long: galleries, corridors and the tunnel.
    Tunnel,
    /// As wide as a street, such as the shooting range.
    Vault,
    /// The hall of a factory.
    Hall,
}

/// What there is around somebody.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Space {
    pub kind: Kind,
    /// How much of the sound stays in, from 0, outside, to 1.
    pub shut: f32,
}

/// From how high on, and at least how long, a place is a hall. Someone below one of its catwalks is still in it.
const HALL: [f32; 2] = [5.0, 14.0];
/// From how high on it is one even where machines stand all around.
const TALL: f32 = 8.0;
/// The same for one who stands high up in it, near the roof, and how wide it has to be then.
const ALOFT: [f32; 2] = [3.5, 20.0];
/// How long everything but a room is, and up to how wide a tunnel is, in metres.
const LONG: f32 = 14.0;
const NARROW: f32 = 11.0;
/// How many times as long as wide a tunnel is.
const DRAWN_OUT: f32 = 2.5;

impl Space {
    /// What is around a place in the open. Outside there is nothing.
    pub fn around(level: &Level, from: Vec3) -> Option<Self> {
        if level.block_at(from).stops_shots() {
            return None;
        }
        let above = UP
            .iter()
            .take(STEEP)
            .flat_map(|&up| around(level, from, up));
        if above.filter(Option::is_none).count() > GAPS {
            return None;
        }
        let seen = Seen::from(level, from);
        let part = |of: f32, [some, all]: [f32; 2]| ((of - some) / (all - some)).clamp(0.0, 1.0);
        let shut = part(seen.roofed, ROOFED) * part(seen.walled, WALLED);
        (shut > 0.0).then_some(Self {
            kind: seen.kind(),
            shut,
        })
    }
}

/// Look along so many ways all around, so far up: to what each of them meets, unless it is lost.
fn around(level: &Level, from: Vec3, (count, up): (u8, f32)) -> impl Iterator<Item = Option<Vec3>> {
    let (rise, flat) = up.to_radians().sin_cos();
    (0..count).map(move |i| {
        let (side, ahead) = (f32::from(i) / f32::from(count) * TAU).sin_cos();
        let hit = level.first_hit(from, Vec3::new(side * flat, rise, ahead * flat));
        let away = hit.at - from;
        // Trees swallow it, and what is hit in the sky is air.
        let is_wall = hit.block.stops_shots() && !hit.block.is_tree();
        (is_wall && away.length() < LOST).then_some(away)
    })
}

/// What the ways that were looked along say, in metres.
#[derive(Clone, Copy, Debug, Default)]
struct Seen {
    /// How many of those upwards met something, from 0 to 1.
    roofed: f32,
    /// How many of those to the sides did, before they were outside.
    walled: f32,
    /// How far up the highest of them did.
    high: f32,
    /// How far it is across, on the way that is neither the narrowest nor the longest.
    wide: f32,
    long: f32,
}

impl Seen {
    fn from(level: &Level, from: Vec3) -> Self {
        // What goes out of a door or a window says nothing about the place.
        let is_in = |way: &Vec3| {
            let end = from + *way - way.normalized() * BEFORE;
            around(level, end, UP[0]).all(|roof| roof.is_some())
        };
        let sides = around(level, from, (SIDES, LEVEL)).map(|way| way.filter(is_in));
        let sides: Vec<Option<Vec3>> = sides.collect();
        let (there, back) = sides.split_at(sides.len() / 2);
        let both = there.iter().zip(back).filter_map(|(a, b)| a.zip(*b));
        let mut across: Vec<f32> = both.map(|(a, b)| a.length() + b.length()).collect();
        across.sort_by(f32::total_cmp);
        let ups = UP.iter().flat_map(|&up| around(level, from, up));
        let ups: Vec<Option<Vec3>> = ups.collect();
        let met = ups.iter().flatten();
        Self {
            roofed: met.clone().count() as f32 / ups.len() as f32,
            walled: sides.iter().flatten().count() as f32 / sides.len() as f32,
            high: met.map(|way| way.y).fold(0.0, f32::max),
            wide: across.get(across.len() / 2).copied().unwrap_or_default(),
            long: across.last().copied().unwrap_or_default(),
        }
    }

    fn kind(&self) -> Kind {
        let is_over = |[high, across]: [f32; 2], far: f32| self.high >= high && far >= across;
        if self.high >= TALL || is_over(HALL, self.long) || is_over(ALOFT, self.wide) {
            Kind::Hall
        } else if self.long < LONG {
            Kind::Room
        } else if self.wide < NARROW && self.long >= self.wide * DRAWN_OUT {
            Kind::Tunnel
        } else {
            Kind::Vault
        }
    }
}

#[cfg(test)]
mod tests {
    use backup_sim::level::{BLOCK_SIZE, Block, Cell, rooms};

    use super::*;
    use crate::content::pack::Range;
    use crate::range;

    /// What is around the eyes of somebody who stands on this block.
    fn standing(level: &Level, [x, y, z]: Cell) -> Option<Space> {
        let place = |n: i32| (n as f32 + 0.5) * BLOCK_SIZE;
        let at = Vec3::new(place(x), y as f32 * BLOCK_SIZE + 1.6, place(z));
        Space::around(level, at)
    }

    fn kind(level: &Level, cell: Cell) -> Option<Kind> {
        standing(level, cell).map(|space| space.kind)
    }

    #[test]
    fn each_place_sounds_like_itself() {
        let range = Range::load().unwrap();
        let range = range::level(&range.boards, &range.rails());
        let eyes = range.spawn + Vec3::new(0.0, 1.6, 0.0);
        let there = Space::around(&range, eyes).unwrap();
        assert_eq!((there.kind, there.shut), (Kind::Vault, 1.0), "the range");
        let factory = rooms::factory(1);
        assert_eq!(kind(&factory, [26, 3, 50]), Some(Kind::Hall));
        assert_eq!(kind(&factory, [46, 11, 16]), Some(Kind::Hall), "a catwalk");
        assert_eq!(kind(&factory, [38, 3, 6]), Some(Kind::Tunnel), "a corridor");
        assert_eq!(kind(&factory, [4, 3, 64]), Some(Kind::Room), "the lockers");
        let dam = rooms::dam(1);
        assert_eq!(kind(&dam, [90, 38, 44]), Some(Kind::Tunnel), "a gallery");
        assert_eq!(kind(&dam, [118, 7, 70]), Some(Kind::Hall), "the turbines");
        // On the road, and below the cliff.
        assert_eq!(standing(&dam, [130, 48, 48]), None);
        assert_eq!(standing(&dam, [98, 5, 88]), None);
    }

    /// A meadow with a house on it, which has a door and two windows.
    fn house() -> Level {
        let mut level = Level::filled([60, 24, 60], Block::Air);
        level.has_sky = true;
        level.goes_on = true;
        level.fill([0, 0, 0], [60, 2, 60], Block::Grass);
        level.fill([24, 2, 24], [36, 9, 34], Block::Planks);
        level.fill([25, 2, 25], [35, 8, 33], Block::Air);
        level.fill([30, 2, 24], [32, 6, 25], Block::Air);
        for x in [24, 35] {
            level.fill([x, 4, 28], [x + 1, 6, 30], Block::Air);
        }
        level
    }

    #[test]
    fn a_house_is_a_room_and_the_meadow_is_nothing() {
        let level = house();
        let inside = standing(&level, [30, 2, 29]).unwrap();
        assert_eq!(inside.kind, Kind::Room);
        assert!(inside.shut > 0.8, "{inside:?}");
        assert_eq!(standing(&level, [30, 2, 20]), None, "before the door");
        assert_eq!(standing(&level, [5, 2, 5]), None);
    }
}
