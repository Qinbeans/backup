//! Sections of rail that are bolted into the holes of a handguard. `NAME.slots.json` beside a model tells
//! what holes it has, or how many of them a section takes. What is clamped beside or below such a
//! handguard needs a section there first.

use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

use super::rails::{EVERY, On};
use super::{Shape, path};
use crate::content::pack::{self, file};

/// Every section there is.
const SECTIONS: [&str; 4] = [
    "core:em_lock_short_rail",
    "core:em_lock_long_rail",
    "core:keymood_short_rail",
    "core:keymood_long_rail",
];

/// The places for sections, each with the place on it for what is clamped there.
pub const MOUNTS: [(&str, &str); 3] = [
    ("left_mount", "left"),
    ("right_mount", "right"),
    ("under_mount", "under"),
];

/// Which holes there are, by the places for sections: the kind, and how many.
pub type Holes = BTreeMap<String, (String, u8)>;

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    #[serde(default)]
    slots: Vec<Row>,
    takes: Option<Takes>,
}

/// Places are in the editor's cells, those along the piece from its rear.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Row {
    kind: String,
    piece: String,
    side: On,
    from: i32,
    many: u8,
    every: i32,
    surface: i32,
    middle: i32,
}

/// What holes a section is for, and how many it covers.
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Takes {
    pub kind: String,
    pub many: u8,
}

/// From one hole to the next, in voxels.
fn every(kind: &str) -> Result<f32> {
    match kind {
        "em_lock" => Ok(16.0),
        "keymood" => Ok(8.0),
        _ => anyhow::bail!("there are no holes of the kind {kind}"),
    }
}

/// The place on a section, if this is one for sections.
pub fn carries(mount: &str) -> Option<&'static str> {
    let mut all = MOUNTS.iter();
    all.find(|(name, _)| *name == mount).map(|(_, on)| *on)
}

fn mount(side: On) -> Result<usize> {
    match side {
        On::Left => Ok(0),
        On::Right => Ok(1),
        On::Below => Ok(2),
        On::Top => anyhow::bail!("no section goes on top"),
    }
}

/// The folder of the model that something has at this place: a section has one for each side.
pub fn folder(place: &str, item: &str) -> String {
    match place {
        "left_mount" => format!("{item}/left"),
        "right_mount" => format!("{item}/right"),
        _ => item.to_owned(),
    }
}

fn end(mount: &str) -> String {
    format!("{mount}_end")
}

fn wanted(mount: &str) -> String {
    format!("{mount}_wanted")
}

fn read(folder: &str) -> Result<File> {
    let path = path(folder, "slots.json")?;
    match path.is_file() {
        true => file::json(&path),
        false => Ok(File::default()),
    }
}

/// What holes a section is for, by its folder. None for anything else.
pub fn takes(folder: &str) -> Result<Option<Takes>> {
    Ok(read(folder)?.takes)
}

/// Where the first hole is that a section uses. It is as near as it can be to where things were clamped
/// before there were sections. `at` has the points of what has the holes, along the gun.
pub fn place(mount: &str, takes: &Takes, at: impl Fn(&str) -> Option<f32>) -> Result<f32> {
    let point = |name: &str| at(name).with_context(|| format!("it has no point {name}"));
    let (first, last) = (point(mount)?, point(&end(mount))?);
    let every = every(&takes.kind)?;
    let long = f32::from(takes.many.saturating_sub(1)) * every;
    let most = ((first - last - long) / every).round();
    ensure!(most >= 0.0, "it has too few holes for that");
    let by = (first - long / 2.0 - point(&wanted(mount))?) / every;
    Ok(first - by.round().clamp(0.0, most) * every)
}

/// The holes of a thing, without its model.
fn of_item(id: &str) -> Result<Holes> {
    static KNOWN: Mutex<BTreeMap<String, Holes>> = Mutex::new(BTreeMap::new());
    let all = || KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(found) = all().get(id) {
        return Ok(found.clone());
    }
    let folder = pack::Item::folder(id)?;
    let part = pack::Item::load(&folder)?.part_of;
    let found = match part {
        Some(part) if !path(&folder, "vox")?.is_file() => {
            let gun = format!("weapons/{}", pack::name(&part.gun)?);
            named(read(&gun)?, |piece| piece == part.piece)?
        }
        _ => named(read(&folder)?, |_| true)?,
    };
    all().insert(id.to_owned(), found.clone());
    Ok(found)
}

fn named(file: File, is_wanted: impl Fn(&str) -> bool) -> Result<Holes> {
    let rows = file.slots.into_iter().filter(|row| is_wanted(&row.piece));
    rows.map(|row| Ok((MOUNTS[mount(row.side)?].0.to_owned(), (row.kind, row.many))))
        .collect()
}

/// The ids of sections, by the places that they go to.
type Sections = BTreeMap<&'static str, Vec<String>>;

/// The sections that go on a gun, by their places. `parts` are all that can be on it.
pub fn sections<'a>(gun: &str, parts: impl Iterator<Item = &'a String>) -> Result<Sections> {
    static KNOWN: Mutex<BTreeMap<String, Sections>> = Mutex::new(BTreeMap::new());
    let known = || KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(found) = known().get(gun) {
        return Ok(found.clone());
    }
    let mut holes = vec![named(read(gun)?, |_| true)?];
    for id in parts {
        holes.push(of_item(id)?);
    }
    let mut all: BTreeMap<_, Vec<String>> = BTreeMap::new();
    for section in SECTIONS {
        let takes = takes(&pack::Item::folder(section)?)?;
        let takes = takes.with_context(|| format!("{section} is for no holes"))?;
        for (mount, _) in MOUNTS {
            if holes.iter().any(|holes| takes.fit(holes, mount)) {
                all.entry(mount).or_default().push(section.into());
            }
        }
    }
    known().insert(gun.to_owned(), all.clone());
    Ok(all)
}

impl Takes {
    /// Whether there are holes for it at this place.
    pub fn fit(&self, holes: &Holes, mount: &str) -> bool {
        let there = holes.get(mount);
        there.is_some_and(|(kind, many)| *kind == self.kind && *many >= self.many)
    }
}

impl Shape {
    /// The holes that are there, as their points are.
    pub fn holes(&self) -> Holes {
        let there = self.holes.iter();
        let there = there.filter(|(mount, _)| self.points.contains_key(*mount));
        there.map(|(at, row)| (at.clone(), row.clone())).collect()
    }

    /// Give it the points for its holes, in place of those for what is clamped there. Or those of a
    /// section, if it is one.
    pub(super) fn drill(&mut self, folder: &str) -> Result<()> {
        let File { slots, takes } = read(folder)?;
        if takes.is_some() {
            return self.become_section(folder);
        }
        let old = self.points.clone();
        for row in slots {
            let on = self.pieces.iter().position(|piece| piece.name == row.piece);
            let on = on.with_context(|| format!("{folder} has holes in {}", row.piece))?;
            let pitch = every(&row.kind)?;
            ensure!(row.every as f32 == pitch, "{folder} has odd holes");
            let (mount, clamped) = MOUNTS[mount(row.side)?];
            let [x, up, z] = self.pieces[on].at;
            let (x, up) = match row.side {
                On::Below => (x + row.middle, up + row.surface),
                _ => (x + row.surface, up + row.middle),
            };
            let first = (z + self.pieces[on].model.size()[2] - row.from) as f32;
            let last = first - f32::from(row.many.saturating_sub(1)) * pitch;
            // What is right of some is only known from what is left of them.
            let was = old.get(clamped).or_else(|| old.get("left"));
            let was = was.filter(|(there, _)| *there == on);
            let was = was.map_or((first + last) / 2.0, |(_, at)| at[2]);
            for (name, z) in [
                (mount.to_owned(), first),
                (end(mount), last),
                (wanted(mount), was),
            ] {
                self.points.insert(name, (on, [x as f32, up as f32, z]));
            }
            self.points.remove(clamped);
            self.holes.insert(mount.into(), (row.kind, row.many));
        }
        Ok(())
    }

    /// The point that a section is held by has the name of its place, and things are clamped to its teeth.
    fn become_section(&mut self, folder: &str) -> Result<()> {
        let held = MOUNTS.iter().find(|(_, on)| self.points.contains_key(*on));
        let (mount, clamped) = held.with_context(|| format!("{folder} is held by nothing"))?;
        let (on, [x, up, z]) = self.points.remove(*clamped).context("it was there")?;
        self.points.insert((*mount).into(), (on, [x, up, z]));
        let row = self.rails.first().context("a section without teeth")?;
        let along = row.from - f32::from(row.slots / 2) * EVERY;
        let out = match *clamped {
            "left" => [0.0, up, along],
            "right" => [self.size[0] as f32, up, along],
            _ => [x, 0.0, along],
        };
        self.points.insert((*clamped).into(), (on, out));
        Ok(())
    }

    /// Have the place for a section where the first hole is that it uses.
    pub(super) fn bolt(&mut self, mount: &str, folder: &str) -> Result<()> {
        let Some(takes) = takes(folder)? else {
            return Ok(());
        };
        let along = place(mount, &takes, |name| self.point(name).map(|at| at[2]))?;
        if let Some((_, at)) = self.points.get_mut(mount) {
            at[2] = along;
        }
        Ok(())
    }

    /// Nothing of a handguard stays for what is beside it, once another is there.
    pub(super) fn forget_sides(&mut self, piece: usize, has_holes: bool) {
        self.points.retain(|name, (on, _)| {
            let is_hole = MOUNTS.iter().any(|(mount, _)| name.starts_with(mount));
            let is_side = has_holes && MOUNTS.iter().any(|(_, side)| name == side);
            *on != piece || !(is_hole || is_side)
        });
    }
}
