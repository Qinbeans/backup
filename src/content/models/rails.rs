//! The rails of guns and parts, as `art/models/rails.py` read them off the voxels: `NAME.rails.json`
//! beside a model.

use std::collections::BTreeMap;

use anyhow::{Context, Result};
use backup_sim::stash::{Reach, Side, Slots};
use serde::Deserialize;

use super::{Piece, Shape, path};
use crate::content::pack::file;
use crate::content::placeholders::places;

/// How many voxels there are from one slot to the next. It is 10 mm.
pub const EVERY: f32 = 4.0;
/// Behind and ahead of its own slot, a light or a grip needs no more than these. With its own they are as
/// many as the shortest section of rail has.
const HELD: [u8; 2] = [2, 3];

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    #[serde(default)]
    rails: Vec<Teeth>,
    /// How far a part reaches, by the place that it has a point for.
    #[serde(default)]
    reach: BTreeMap<String, Ends>,
}

/// Places are in the editor's cells, along the piece from its rear.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Teeth {
    piece: String,
    side: On,
    from: i32,
    slots: u8,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum On {
    Top,
    Right,
    Left,
    Below,
}

impl From<On> for Side {
    fn from(on: On) -> Self {
        match on {
            On::Top => Self::Top,
            On::Right => Self::Right,
            On::Left => Self::Left,
            On::Below => Self::Below,
        }
    }
}

/// Behind and ahead of its point, in voxels.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Ends {
    clamp: [i32; 2],
    whole: [i32; 2],
}

/// One row of slots on a piece of a model.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Row {
    /// The number of the piece that it is on.
    pub piece: usize,
    pub side: Side,
    /// Where its rearmost slot begins, in voxels of the whole from the front to the rear.
    pub from: f32,
    pub slots: u8,
    /// How much further ahead it is than where it goes by itself, on a section that is in other holes.
    /// Its slots keep the numbers that they have there.
    pub moved: f32,
}

impl Row {
    /// Where its rearmost slot would begin if nothing were moved, which is what slots are counted by.
    pub fn counted_from(&self) -> f32 {
        self.from + self.moved
    }
}

fn read(folder: &str) -> Result<File> {
    let path = path(folder, "rails.json")?;
    match path.is_file() {
        true => file::json(&path),
        false => Ok(File::default()),
    }
}

/// The rows on these pieces, which are all that the model of this folder has.
pub(super) fn rows(folder: &str, pieces: &[Piece]) -> Result<Vec<Row>> {
    let rows = read(folder)?.rails.into_iter().map(|teeth| {
        let is_it = |piece: &Piece| piece.name == teeth.piece;
        let piece = pieces.iter().position(is_it);
        let piece =
            piece.with_context(|| format!("{folder} has a rail on {}, not there", teeth.piece))?;
        let (at, long) = (pieces[piece].at[2], pieces[piece].model.size()[2]);
        Ok(Row {
            piece,
            side: teeth.side.into(),
            from: (at + long - teeth.from) as f32,
            slots: teeth.slots,
            moved: 0.0,
        })
    });
    rows.collect()
}

/// How much of a rail a part takes, if it is made for one. Each has a point for one such place.
pub fn reach(folder: &str) -> Result<Option<Reach>> {
    let ends = read(folder)?.reach.into_iter().next();
    // A slot that is only partly covered is taken too. Its point is where its own slot begins.
    let slots = |[behind, ahead]: [i32; 2]| {
        let behind = (behind.max(0) as f32 / EVERY).ceil();
        let ahead = (ahead.max(1) as f32 / EVERY).ceil() - 1.0;
        [behind as u8, ahead as u8]
    };
    Ok(ends.map(|(place, ends)| {
        let [mut behind, mut ahead] = slots(ends.clamp);
        if ["left", "right", "under"].contains(&place.as_str()) {
            // Its ends can stand out over a short rail. That is enough to hold it.
            (behind, ahead) = (behind.min(HELD[0]), ahead.min(HELD[1]));
        }
        Reach {
            clamp: [behind, ahead],
            whole: slots(ends.whole),
        }
    }))
}

impl Shape {
    /// Every row that it has, whatever is there.
    pub fn all_rows(&self) -> &[Row] {
        &self.rails
    }

    /// The rows on one side whose piece is there, from the rear to the front.
    pub fn rows(&self, side: Side) -> Vec<Row> {
        let there = |row: &&Row| self.pieces[row.piece].model.size() != [0; 3];
        let rows = self.rails.iter().filter(|row| row.side == side);
        let mut rows: Vec<_> = rows.filter(there).copied().collect();
        rows.sort_by(|a, b| b.from.total_cmp(&a.from));
        rows
    }

    /// Which slots there are on one side of this, which is `gun` with what is on it, as that gun counts them.
    pub fn slots_on(&self, gun: &str, side: Side) -> Result<Slots> {
        let first = places::first_slots(gun)?;
        Ok(first
            .get(&side)
            .map_or(Slots::NONE, |first| self.slots(side, *first)))
    }

    /// Which slots there are on one side, counted from `first`, which is where the rearmost one
    /// begins that there can be on this gun.
    pub fn slots(&self, side: Side, first: f32) -> Slots {
        let rows = self.rows(side).into_iter();
        rows.fold(Slots::NONE, |all, row| {
            all.with(Slots::row(number(first, row.counted_from()), row.slots))
        })
    }

    /// Where a slot begins, and the piece that it is on. Each row has its own teeth, which need not be
    /// in step with those of the one behind it. One beyond the ends is counted on from the nearest row,
    /// for what stands out over them.
    pub fn slot(&self, side: Side, first: f32, slot: u8) -> Option<(usize, f32)> {
        let along = |row: &Row| i32::from(slot) - i32::from(number(first, row.counted_from()));
        let beyond = |row: &Row| {
            let along = along(row);
            (-along).max(along - i32::from(row.slots) + 1).max(0)
        };
        let row = self.rows(side).into_iter().min_by_key(beyond)?;
        Some((row.piece, row.from - along(&row) as f32 * EVERY))
    }
}

/// Which slot begins nearest to here.
pub fn number(first: f32, from: f32) -> u8 {
    ((first - from) / EVERY).round().clamp(0.0, 255.0) as u8
}
