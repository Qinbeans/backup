//! Sections of rail that are bolted into the holes of a handguard. `NAME.slots.json` beside a model tells
//! what holes it has, or how many of them a section takes. What is clamped beside or below such a
//! handguard needs a section there first.

use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

use anyhow::{Context, Result, ensure};
use backup_sim::stash::{Reach, Side};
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
/// The holes that each of those is in.
const SIDES: [Side; 3] = [Side::LeftHoles, Side::RightHoles, Side::LowerHoles];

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

/// The holes that a place for sections is in.
pub fn side(mount: &str) -> Option<Side> {
    let mut all = MOUNTS.iter().zip(SIDES);
    all.find(|((name, _), _)| *name == mount)
        .map(|(_, side)| side)
}

/// The place for sections that is in these holes.
pub fn mount_in(side: Side) -> Option<&'static str> {
    let at = SIDES.iter().position(|one| *one == side)?;
    Some(MOUNTS[at].0)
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

/// How many holes a section needs, if this is one.
pub fn reach(folder: &str) -> Result<Option<Reach>> {
    let ends = |takes: Takes| [0, takes.many.saturating_sub(1)];
    Ok(takes(folder)?.map(|takes| Reach {
        clamp: ends(takes.clone()),
        whole: ends(takes),
    }))
}

/// Where a section is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bolted {
    /// The rearmost hole that it uses, counted from the rear.
    pub hole: u8,
    /// Where that is along the gun.
    pub at: f32,
    /// How much further ahead it is than where it goes by itself, in voxels.
    pub moved: f32,
}

/// Where a section is in this hole, or as near to that as there are holes for all of it. Without one it is
/// as near as it can be to where things were clamped before there were sections. `at` has the points of what
/// has the holes, along the gun.
pub fn place(
    mount: &str,
    takes: &Takes,
    hole: Option<u8>,
    at: impl Fn(&str) -> Option<f32>,
) -> Result<Bolted> {
    let point = |name: &str| at(name).with_context(|| format!("it has no point {name}"));
    let (first, last) = (point(mount)?, point(&end(mount))?);
    let every = every(&takes.kind)?;
    let long = f32::from(takes.many.saturating_sub(1)) * every;
    let most = ((first - last - long) / every).round();
    ensure!(most >= 0.0, "it has too few holes for that");
    let by = (first - long / 2.0 - point(&wanted(mount))?) / every;
    let usual = by.round().clamp(0.0, most);
    let hole = hole.map_or(usual, |hole| f32::from(hole).min(most));
    Ok(Bolted {
        hole: hole as u8,
        at: first - hole * every,
        moved: (hole - usual) * every,
    })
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

    /// Where the holes at a place for sections are, from the rearmost.
    pub fn each_hole(&self, mount: &str) -> Option<Vec<[f32; 3]>> {
        let (kind, many) = self.holes.get(mount)?;
        // The other end is where a section is, if there is one.
        let [x, y, last] = self.point(&end(mount))?;
        let every = every(kind).ok()?;
        let all = (0..*many).rev();
        Some(
            all.map(|hole| [x, y, last + f32::from(hole) * every])
                .collect(),
        )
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

    /// Have the place for a section where the first hole is that it uses. Returns how much further ahead
    /// that is than where it goes by itself.
    pub(super) fn bolt(&mut self, mount: &str, folder: &str, hole: Option<u8>) -> Result<f32> {
        let Some(takes) = takes(folder)? else {
            return Ok(0.0);
        };
        let along = |name: &str| self.point(name).map(|at| at[2]);
        let bolted = place(mount, &takes, hole, along)?;
        if let Some((_, at)) = self.points.get_mut(mount) {
            at[2] = bolted.at;
        }
        Ok(bolted.moved)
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::kit::Gun;
    use crate::content::pack::{Item, Weapon};
    use crate::content::placeholders::{self, places};

    const ON_THEM: [(&str, &str); 3] = [
        ("left", "items/shurfire_torch"),
        ("right", "items/lazer_box"),
        ("under", "items/slanted_foregrip"),
    ];

    /// Several at once, as that takes a while.
    fn each_of(guns: &[Gun], check: impl Fn(&Gun) + Sync) {
        std::thread::scope(|scope| {
            for part in 0..4 {
                let own = guns.iter().skip(part).step_by(4);
                scope.spawn(|| own.for_each(&check));
            }
        });
    }

    fn folder_of(id: &str) -> &'static str {
        placeholders::folder(&Item::folder(id).unwrap()).unwrap()
    }

    /// Every gun with every handguard that has holes, and the sections that go into those, with the place.
    fn all() -> Vec<(Gun, &'static str, &'static str)> {
        let mut all = Vec::new();
        for kind in placeholders::weapons() {
            let folder = placeholders::looks(kind).model.unwrap();
            let guards = Weapon::load(folder).unwrap().places;
            let guards = guards.get("handguard").into_iter().flatten();
            let own = [Gun::new(folder)].into_iter();
            let guns =
                own.chain(guards.map(|id| Gun::new(folder).with("handguard", folder_of(id))));
            let mut seen: Vec<Gun> = Vec::new();
            for gun in guns {
                if seen.contains(&gun) {
                    continue;
                }
                let Ok(shape) = Shape::of_gun(&gun) else {
                    continue;
                };
                for (mount, _) in MOUNTS {
                    for section in SECTIONS.map(folder_of) {
                        let takes = takes(section).unwrap().unwrap();
                        if takes.fit(&shape.holes(), mount) {
                            all.push((gun.clone(), mount, section));
                        }
                    }
                }
                seen.push(gun);
            }
        }
        assert!(all.len() > 50, "{}", all.len());
        all
    }

    /// Where the piece at a place is, measured from the gun itself.
    fn along(shape: &Shape, place: &str) -> i32 {
        let at = |piece: &super::super::Piece| piece.place.as_deref() == Some(place);
        let it = shape.pieces.iter().find(|piece| at(piece)).unwrap();
        it.at[2] - shape.point("grip").unwrap()[2] as i32
    }

    /// The voxels of what is at a place, and of all else that is clamped to the gun, that are in one
    /// another.
    fn shared(shape: &Shape, place: &str) -> usize {
        let of = |name: &str| {
            let it = |piece: &&super::super::Piece| piece.place.as_deref() == Some(name);
            shape.pieces.iter().find(it)
        };
        let own = of(place).unwrap();
        let others = ON_THEM.iter().filter(|(other, _)| *other != place);
        let others: Vec<_> = others.filter_map(|(other, _)| of(other)).collect();
        let [wide, high, long] = own.model.size();
        let mut many = 0;
        for other in others {
            let size = other.model.size();
            let is_apart = (0..3).any(|i| {
                let by = own.at[i] - other.at[i];
                by >= size[i] || by + own.model.size()[i] <= 0
            });
            if is_apart {
                continue;
            }
            for z in 0..long {
                for (x, y) in (0..high).flat_map(|y| (0..wide).map(move |x| (x, y))) {
                    let cell = [x, y, z];
                    let there = std::array::from_fn(|i| cell[i] + own.at[i] - other.at[i]);
                    let is_both = own.model.at(cell).is_some() && other.model.at(there).is_some();
                    many += usize::from(is_both);
                }
            }
        }
        many
    }

    /// In every hole that there is: the section is that much further along, what is on it goes along in the
    /// same slot, nothing else moves, and nothing is in anything else.
    #[test]
    fn a_section_takes_what_is_on_it_from_hole_to_hole() {
        let guns: Vec<Gun> = (all().into_iter())
            .map(|(gun, mount, section)| {
                let on = carries(mount).unwrap();
                let (_, part) = ON_THEM.iter().find(|(place, _)| *place == on).unwrap();
                gun.with(mount, section).with(on, part)
            })
            .collect();
        each_of(&guns, |gun| {
            let (mount, on) = { MOUNTS.into_iter() }
                .find(|(mount, _)| gun.fitted.contains_key(*mount))
                .unwrap();
            let takes = takes(gun.fitted[mount]).unwrap().unwrap();
            let usual = Shape::of_gun(gun).unwrap();
            let (side, every) = (places::side(on).unwrap(), every(&takes.kind).unwrap());
            let slots = usual.slots_on(gun.folder, side).unwrap();
            let holes = usual.each_hole(mount).unwrap();
            let at = usual.point(mount).unwrap()[2];
            let own = holes.iter().position(|hole| hole[2] == at).unwrap() as u8;
            let slot = slots.each().nth(usize::from(slots.count()) / 2).unwrap();
            let fixed = Shape::of_gun(&gun.clone().in_slot(on, slot)).unwrap();
            let last = holes.len() as u8 - takes.many;
            for hole in 0..=last {
                let moved = gun.clone().in_slot(mount, hole).in_slot(on, slot);
                let shape = Shape::of_gun(&moved).unwrap();
                let by = (i32::from(own) - i32::from(hole)) * every as i32;
                for place in [mount, on] {
                    let went = along(&shape, place) - along(&fixed, place);
                    assert_eq!(went, by, "{place} in {moved:?}");
                }
                let now = shape.slots_on(gun.folder, side).unwrap();
                assert_eq!(now, slots, "the numbers stay: {moved:?}");
                assert_eq!(shape.pieces.len(), fixed.pieces.len());
                for (one, other) in shape.pieces.iter().zip(&fixed.pieces) {
                    if one
                        .place
                        .as_deref()
                        .is_none_or(|at| at != mount && at != on)
                    {
                        let grip = |shape: &Shape| shape.point("grip").unwrap()[2] as i32;
                        let apart = one.at[2] - grip(&shape) - other.at[2] + grip(&fixed);
                        assert_eq!(apart, 0, "{} in {moved:?}", one.name);
                    }
                }
            }
            // One that says more than there is stays on the handguard.
            let beyond = Shape::of_gun(&gun.clone().in_slot(mount, 99)).unwrap();
            let end = Shape::of_gun(&gun.clone().in_slot(mount, last)).unwrap();
            assert_eq!(along(&beyond, mount), along(&end, mount), "{gun:?}");
        });
    }

    /// With a section on all three sides, each at either end, and a part at either end of it.
    #[test]
    fn nothing_on_a_section_runs_into_what_is_on_another() {
        let mut guns: Vec<Gun> = Vec::new();
        for (gun, mount, section) in all() {
            if mount != MOUNTS[0].0 {
                continue;
            }
            let all = { MOUNTS.iter().zip(ON_THEM) }.fold(gun.clone(), |gun, ((mount, _), on)| {
                gun.with(mount, section).with(on.0, on.1)
            });
            // Some have fewer holes below.
            let Ok(shape) = Shape::of_gun(&all) else {
                continue;
            };
            let takes = takes(section).unwrap().unwrap();
            for ends in 0..8 {
                let mut gun = all.clone();
                for (i, (mount, on)) in MOUNTS.into_iter().enumerate() {
                    let side = places::side(on).unwrap();
                    let part = gun.fitted[on];
                    let reach = super::super::rails::reach(part).unwrap().unwrap();
                    let rail = shape.slots_on(gun.folder, side).unwrap();
                    let none = backup_sim::stash::Slots::NONE;
                    let fits: Vec<u8> = { 0..128 }
                        .filter(|slot| reach.fits(*slot, rail, none))
                        .collect();
                    let last = shape.holes()[mount].1 - takes.many;
                    let is_ahead = ends >> i & 1 == 1;
                    let slot = if is_ahead { fits.last() } else { fits.first() };
                    gun = gun
                        .in_slot(mount, if is_ahead { last } else { 0 })
                        .in_slot(on, *slot.unwrap());
                }
                guns.push(gun);
            }
        }
        assert!(guns.len() > 100, "{}", guns.len());
        each_of(&guns, |gun| {
            let shape = Shape::of_gun(gun).unwrap();
            for (place, _) in ON_THEM {
                assert_eq!(shared(&shape, place), 0, "{place} of {gun:?}");
            }
        });
    }
}
