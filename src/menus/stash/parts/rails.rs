//! Where the slots of a gun's rails are, as it is seen in the window of its parts, and what is on them.

use anyhow::Result;
use backup_sim::stash::{Id, Mount, Reach, Side, Slots};
use backup_sim::utils::vec3::Vec3;

use super::Parts;
use crate::content::models::{self, Piece, Shape, bolted};
use crate::content::placeholders::looks;
use crate::menus::stash::inspect::voxel;
use crate::menus::stash::pictures::Shown;
use crate::render::voxel::Model;
use crate::storage::stash::Locker;

/// So many slots beyond the ends are known too, for what would stand out over them.
const BEYOND: u8 = 4;
/// How much a rail at the side has to be turned towards the eye to be seen.
const TURNED: f32 = 0.3;
/// How many voxels a tooth is long. It begins its slot.
const TOOTH: f32 = 2.0;
/// Holes count as so much further from the pointer than a rail, in pixels.
const UNDER: f32 = 3.0;

/// A part that is clamped to a rail.
#[derive(Clone, Debug)]
pub struct Clamped {
    pub at: u8,
    pub id: Id,
    /// The name of its place.
    pub place: String,
    pub kind: String,
    pub side: Side,
    pub slot: u8,
    pub reach: Reach,
    /// Whether it has to be behind all others.
    pub is_rear: bool,
}

impl Clamped {
    pub fn name(&self) -> &'static str {
        looks(&self.kind).name
    }
}

/// Everything that is clamped to the rails of a gun.
pub fn clamped(locker: &Locker, gun: Id) -> Vec<Clamped> {
    let (stash, all) = (&locker.stash, &locker.catalogue);
    let kind = stash.get(gun).and_then(|gun| all.kind(&gun.item));
    let mounts = kind.map_or(&[][..], |kind| &kind.mounts);
    let on = stash.fitted(gun).filter_map(|(at, id, on)| {
        let mount: &Mount = mounts.get(usize::from(at))?;
        stash.is_seated(id, all).then_some(())?;
        Some(Clamped {
            at,
            id,
            place: mount.name.clone(),
            kind: on.item.kind.clone(),
            side: mount.side?,
            slot: on.item.slot?,
            reach: all.kind(&on.item)?.reach?,
            is_rear: mount.is_rear,
        })
    });
    on.collect()
}

/// All rails on one side of a gun, or the holes there.
#[derive(Clone, Debug)]
pub struct Line {
    pub side: Side,
    pub slots: Slots,
    /// Where the tooth of each slot is, from the first on, in metres from the middle of the gun.
    points: Vec<Vec3>,
}

impl Line {
    /// Away from the gun.
    pub fn out(&self) -> Vec3 {
        match self.side {
            Side::Top => Vec3::new(0.0, 1.0, 0.0),
            Side::Below | Side::LowerHoles => Vec3::new(0.0, -1.0, 0.0),
            Side::Right | Side::RightHoles => Vec3::new(1.0, 0.0, 0.0),
            Side::Left | Side::LeftHoles => Vec3::new(-1.0, 0.0, 0.0),
        }
    }

    pub fn at(&self, slot: u8) -> Option<Vec3> {
        self.points.get(usize::from(slot)).copied()
    }

    /// The first slot and the last one, with those beyond that are known.
    pub fn known(&self) -> std::ops::RangeInclusive<u8> {
        let first = self.slots.first().unwrap_or(0);
        first.saturating_sub(BEYOND)..=(self.points.len().saturating_sub(1)) as u8
    }

    pub fn ends(&self) -> Option<[Vec3; 2]> {
        Some([self.at(self.slots.first()?)?, self.at(self.slots.last()?)?])
    }

    /// What a slot is called: counted from the rearmost.
    pub fn called(&self, slot: u8) -> String {
        let letter = match self.side {
            Side::Top => 'T',
            Side::Right => 'R',
            Side::Left => 'L',
            Side::Below => 'B',
            Side::RightHoles | Side::LeftHoles | Side::LowerHoles => {
                return format!("Hole {}", slot + 1);
            }
        };
        let number = i16::from(slot) - i16::from(self.slots.first().unwrap_or(0)) + 1;
        format!("{letter}{number}")
    }

    pub fn name(&self) -> &'static str {
        match self.side {
            Side::Top => "Top rail",
            Side::Right => "Right rail",
            Side::Left => "Left rail",
            Side::Below => "Lower rail",
            Side::RightHoles => "Right holes",
            Side::LeftHoles => "Left holes",
            Side::LowerHoles => "Lower holes",
        }
    }

    /// Whether it is seen as the gun is turned now. Above and below it is always seen from the side.
    pub fn is_seen(&self, parts: &Parts) -> bool {
        let eye = parts.eye().normalized();
        matches!(self.side.rail(), Side::Top | Side::Below) || eye.dot(self.out()) > TURNED
    }

    /// The slot that is seen nearest to a point, and how far that is from there in pixels.
    pub fn nearest(&self, parts: &Parts, (x, y): (f32, f32)) -> Option<(u8, f32)> {
        let off = |slot: u8| {
            let (a, b) = parts.seen_at(self.at(slot)?);
            Some((slot, (a - x).hypot(b - y)))
        };
        let all = self.known().filter_map(off);
        all.min_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// How far its nearest slot is seen from a point, in pixels.
    fn off(&self, parts: &Parts, (x, y): (f32, f32)) -> Option<f32> {
        let seen = self.slots.each().filter_map(|slot| self.at(slot));
        let off = seen.map(|at| parts.seen_at(at));
        let off = off.map(|(a, b)| (a - x).hypot(b - y));
        // A rail is over the holes that its section is in, and is meant first.
        let rather = if self.side.is_holes() { UNDER } else { 0.0 };
        off.min_by(f32::total_cmp).map(|off| off + rather)
    }
}

/// Every side of a gun that has a rail, or holes for a section of rail.
#[derive(Clone, Debug, Default)]
pub struct Rails(pub Vec<Line>);

impl Rails {
    pub fn of(locker: &Locker, id: Id) -> Result<Self> {
        let Some(Shown::Model(gun, magazine)) = Shown::of(id, locker) else {
            return Ok(Self::default());
        };
        let rail = |side| locker.stash.rail(id, side, &locker.catalogue);
        if Side::ALL.iter().all(|side| rail(*side).is_empty()) {
            return Ok(Self::default());
        }
        let shape = match magazine {
            Some(magazine) => models::loaded(&gun, magazine)?,
            None => Shape::of_gun(&gun)?,
        };
        let (large, middle) = (voxel(shape.size), shape.size.map(|n| n as f32 / 2.0));
        let seen = |at: [f32; 3]| {
            let [x, y, z] = std::array::from_fn(|i| (at[i] - middle[i]) * large);
            Vec3::new(x, y, z)
        };
        let mut lines = Vec::new();
        for side in Side::ALL {
            let slots = rail(side);
            if let Some(mount) = bolted::mount_in(side) {
                let holes = shape.each_hole(mount).filter(|_| !slots.is_empty());
                lines.extend(holes.map(|holes| Line {
                    side,
                    slots,
                    points: holes.into_iter().map(seen).collect(),
                }));
                continue;
            }
            let Some(first) = first(&shape, side, slots) else {
                continue;
            };
            let Some(last) = slots.last() else { continue };
            // What the rows lie on: across the gun and up.
            let faces = shape.rows(side).into_iter().map(|row| {
                let place = face(&shape.pieces[row.piece], side, (row.from, row.slots));
                (row.piece, place)
            });
            let faces: Vec<_> = faces.collect();
            let point = |slot| {
                let (piece, from) = shape.slot(side, first, slot)?;
                let (_, face) = faces.iter().find(|(on, _)| *on == piece)?;
                let [x, y] = (*face)?;
                Some(seen([x, y, from - TOOTH / 2.0]))
            };
            let points: Option<Vec<Vec3>> = (0..=last.saturating_add(BEYOND)).map(point).collect();
            lines.extend(points.map(|points| Line {
                side,
                slots,
                points,
            }));
        }
        Ok(Self(lines))
    }

    pub fn on(&self, side: Side) -> Option<&Line> {
        self.0.iter().find(|line| line.side == side)
    }

    /// The rail that is seen nearest to a point, if it is no further away than that, of those wanted.
    pub fn near(
        &self,
        parts: &Parts,
        point: (f32, f32),
        most: f32,
        is_wanted: impl Fn(&Line) -> bool,
    ) -> Option<Side> {
        let seen = self.0.iter();
        let seen = seen.filter(|line| is_wanted(line) && line.is_seen(parts));
        let off = seen.filter_map(|line| Some((line.side, line.off(parts, point)?)));
        let near = off.filter(|(_, off)| *off <= most);
        near.min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(side, _)| side)
    }
}

/// Where the rearmost slot would begin that there can be on this side, as the gun is now: with a longer
/// barrel all of it is further from the front. Rows are not always in step, so the one is taken with
/// which they have the numbers that the rules know them by.
fn first(shape: &Shape, side: Side, slots: Slots) -> Option<f32> {
    let rear = shape.rows(side).first()?.counted_from();
    let wanted = rear + f32::from(slots.first()?) * models::rails::EVERY;
    let mut near = [0.0, -0.5, 0.5, -1.0, 1.0, -1.5, 1.5, -2.0, 2.0].into_iter();
    let by = near.find(|by| shape.slots(side, wanted + by) == slots);
    Some(wanted + by.unwrap_or(0.0))
}

/// Where the teeth of a row end, across and up, and the middle of them. Something else on that piece
/// may stand out further in some slots, so it is what most of them have.
fn face(piece: &Piece, side: Side, (from, slots): (f32, u8)) -> Option<[f32; 2]> {
    let mut found: Vec<([i32; 2], usize)> = Vec::new();
    for slot in 0..slots {
        let z = (from - f32::from(slot) * models::rails::EVERY) as i32 - 1 - piece.at[2];
        let Some(here) = tooth(&piece.model, side, z) else {
            continue;
        };
        match found.iter_mut().find(|(other, _)| *other == here) {
            Some((_, many)) => *many += 1,
            None => found.push((here, 1)),
        }
    }
    let (face, _) = found.into_iter().max_by_key(|(_, many)| *many)?;
    let [x, y] = face.map(|n| n as f32 / 2.0);
    Some([x + piece.at[0] as f32, y + piece.at[1] as f32])
}

/// The outermost voxels of a slice, in halves of a voxel: their edge, and the middle of them.
fn tooth(model: &Model, side: Side, z: i32) -> Option<[i32; 2]> {
    let [wide, high, _] = model.size();
    let (deep, along) = match side.rail() {
        Side::Top | Side::Below => (high, wide),
        _ => (wide, high),
    };
    let cell = |out: i32, along: i32| match side {
        Side::Top => [along, high - 1 - out, z],
        Side::Below | Side::LowerHoles => [along, out, z],
        Side::Left | Side::LeftHoles => [out, along, z],
        Side::Right | Side::RightHoles => [wide - 1 - out, along, z],
    };
    (0..deep).find_map(|out| {
        let there = |i: &i32| model.at(cell(out, *i)).is_some();
        let low = (0..along).find(there)?;
        let last = (0..along).rev().find(there)?;
        let middle = low + last + 1;
        Some(match side {
            Side::Top => [middle, 2 * (high - out)],
            Side::Below | Side::LowerHoles => [middle, 2 * out],
            Side::Left | Side::LeftHoles => [2 * out, middle],
            Side::Right | Side::RightHoles => [2 * (wide - out), middle],
        })
    })
}
