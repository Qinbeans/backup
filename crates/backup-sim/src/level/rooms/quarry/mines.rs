//! The mines: galleries that lead away from the bottom of the pit on all sides, branch and meet again,
//! with halls where they do. One goes further down, one comes out on a road in the wall of the pit, and
//! one goes all the way up.

use super::lay::{BOTTOM, RIM};
use super::{Land, SIZE, Spot, between, middle};
use crate::level::Block;
use crate::level::rooms::lines::nearest;
use crate::level::rooms::terrain::noise;

/// Where galleries begin, meet and end, and how high their floor is there, in blocks.
pub const KNOTS: [(Spot, i32); 23] = [
    // The mouths, just before the rock faces: south-west, north-west, north-east and south-east.
    ([134.0, 184.0], BOTTOM),
    ([139.0, 133.0], BOTTOM),
    ([187.0, 130.0], BOTTOM),
    ([186.0, 186.0], BOTTOM),
    // The halls: west, north, east, south.
    ([92.0, 172.0], BOTTOM),
    ([152.0, 80.0], BOTTOM),
    ([240.0, 146.0], BOTTOM),
    ([170.0, 242.0], BOTTOM),
    // Behind each mouth it goes on to two sides.
    ([116.0, 204.0], BOTTOM),
    ([112.0, 108.0], BOTTOM),
    ([212.0, 104.0], BOTTOM),
    ([212.0, 212.0], BOTTOM),
    // Between the halls.
    ([82.0, 138.0], BOTTOM + 2),
    ([106.0, 232.0], BOTTOM + 1),
    ([250.0, 186.0], BOTTOM + 2),
    ([186.0, 84.0], BOTTOM - 1),
    ([138.0, 220.0], BOTTOM - 1),
    // Further down.
    ([206.0, 188.0], BOTTOM - 14),
    ([217.0, 173.0], BOTTOM - 14),
    // Up to a road in the west.
    ([78.0, 114.0], BOTTOM + 14),
    ([102.0, 132.0], BOTTOM + 16),
    // Up to the top.
    ([128.0, 66.0], BOTTOM + 20),
    ([128.0, 28.0], RIM),
];
/// How many of them are mouths.
pub const MOUTHS: usize = 4;

/// From one knot to another, and half as wide as it is there, in metres.
pub const GALLERIES: [(usize, usize, f32); 27] = [
    (0, 8, 2.4),
    (8, 4, 2.2),
    (8, 13, 1.9),
    (8, 16, 1.9),
    (13, 7, 2.2),
    (16, 7, 2.0),
    (1, 9, 2.4),
    (9, 12, 1.9),
    (12, 4, 2.0),
    (9, 5, 2.2),
    (5, 15, 2.2),
    (15, 10, 2.0),
    (2, 10, 2.4),
    (10, 6, 2.2),
    (6, 14, 2.0),
    (14, 11, 2.0),
    (3, 11, 2.4),
    (11, 7, 2.2),
    (11, 17, 1.9),
    (17, 18, 2.1),
    (18, 6, 1.9),
    (12, 19, 1.9),
    (19, 20, 1.9),
    (5, 21, 1.9),
    (21, 22, 1.9),
    (9, 19, 1.9),
    (4, 13, 1.9),
];

/// Whether there are rails in one, by its number: from the mouths to the halls.
pub fn has_rails(gallery: usize) -> bool {
    [0, 1, 6, 9, 12, 13, 16, 17].contains(&gallery)
}

/// Where there is a hall around a knot: how far it goes to each side, in metres, and how high it is, in
/// blocks.
pub const HALLS: [(usize, f32, i32); 6] = [
    (4, 9.0, 12),
    (5, 10.5, 14),
    (6, 9.0, 11),
    (7, 9.0, 12),
    (17, 5.5, 8),
    (18, 7.0, 10),
];

/// How high a gallery is in its middle, in blocks.
const HIGH: i32 = 6;
/// Where fewer blocks than this lie over it, it is open to the sky.
const OVER: i32 = 3;

/// A part of the mines above one column of blocks.
#[derive(Clone, Copy, Debug)]
pub struct Hollow {
    pub floor: i32,
    pub top: i32,
    /// How far it is to the wall, in metres.
    pub to_wall: f32,
    /// Which gallery it is, and how far along it, in metres. None in a hall.
    pub gallery: Option<(usize, f32)>,
    /// How far it is to its middle, in metres.
    pub off: f32,
}

/// How far it is level around a knot: as far as the hall goes, or where galleries meet.
fn hall(knot: usize) -> f32 {
    let mut halls = HALLS.iter();
    let hall = halls.find(|(at, ..)| *at == knot);
    hall.map_or(2.0, |(_, wide, _)| wide + 0.5)
}

/// All of them that are at a spot. Two can lie above each other.
pub fn hollows(spot: Spot) -> impl Iterator<Item = Hollow> {
    let rough = (noise(spot, 1.7, 50) - 0.5) * 0.9;
    let galleries = GALLERIES
        .iter()
        .enumerate()
        .filter_map(move |(i, (from, to, wide))| {
            let [begins, ends] = [*from, *to].map(hall);
            let ((from, low), (to, high)) = (KNOTS[*from], KNOTS[*to]);
            let near = nearest(&[from, to], spot);
            // It is as high as a hall up to where that ends.
            let share = (near.along - begins) / (near.long - begins - ends);
            let share = share.clamp(0.0, 1.0);
            let to_wall = wide + rough - near.away;
            // Where it goes up or down, heads need more room below the beams.
            let rise = (high - low).abs() as f32 / (near.long - begins - ends) / 2.0;
            let more = i32::from(rise > 0.0) + i32::from(rise > 0.5);
            let floor = low as f32 + (high - low) as f32 * share;
            (to_wall > 0.0).then(|| Hollow {
                floor: floor.round() as i32,
                top: floor.round() as i32 + HIGH + more - i32::from(to_wall < 0.6),
                to_wall,
                gallery: Some((i, near.along)),
                off: near.away,
            })
        });
    let halls = HALLS.iter().filter_map(move |(knot, wide, high)| {
        let (at, floor) = KNOTS[*knot];
        let to_wall = wide + rough * 3.0 - between(at, spot);
        // Lower towards its walls.
        let less = (2.5 - to_wall).max(0.0) * 2.0;
        (to_wall > 0.0).then_some(Hollow {
            floor,
            top: floor + (high - less as i32).max(5),
            to_wall,
            gallery: None,
            off: between(at, spot),
        })
    });
    galleries.chain(halls)
}

/// Down to where the ground has to be dug away for a gallery that comes out there.
pub fn cut(spot: Spot, high: i32) -> i32 {
    let open = hollows(spot).filter(|one| one.floor < high && high < one.top + OVER);
    open.map(|one| one.floor).fold(high, i32::min)
}

/// Dig all of them, and give back what is below the ground, column by column.
pub fn build(land: &mut Land) -> Vec<([i32; 2], Hollow)> {
    let columns = (0..SIZE[2]).flat_map(|z| (0..SIZE[0]).map(move |x| [x, z]));
    let mut found = Vec::new();
    for at in columns {
        let high = land.ground.high(at);
        let under = hollows(middle(at)).filter(|one| one.top + OVER <= high);
        found.extend(under.map(|one| (at, one)));
    }
    for ([x, z], one) in &found {
        land.level
            .fill([*x, one.floor, *z], [x + 1, one.top, z + 1], Block::Air);
    }
    for ([x, z], one) in &found {
        let below = [*x, one.floor - 1, *z];
        if land.level.block(below) == Block::Rock {
            let is_trodden = one.to_wall > 0.5 + noise(middle([*x, *z]), 2.3, 51);
            let cover = if is_trodden {
                Block::Gravel
            } else {
                Block::Earth
            };
            land.level.set(below, cover);
        }
    }
    found
}

/// How many metres of galleries there are.
#[cfg(test)]
pub fn long() -> f32 {
    let each = GALLERIES.iter();
    each.map(|(from, to, _)| between(KNOTS[*from].0, KNOTS[*to].0))
        .sum()
}
