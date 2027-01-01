//! Models from the core pack: one piece with its named points, or a rig of several, with the
//! clips that they move in.

pub mod bolted;
mod clip;
mod moving;
pub mod rails;
mod rig;
mod whose;

use std::collections::BTreeMap;
use std::path::PathBuf;

use anyhow::{Context, Result, ensure};
use backup_sim::level::Cell;
use backup_sim::stash::Side;
use backup_sim::utils::vec3::Vec3;
use serde::Deserialize;

use super::kit::Gun;
use super::pack::{self, file};
use super::placeholders::places;
use crate::config::paths;
use crate::render::voxel::Model;
pub use clip::{Clip, Placed};
pub use moving::ZOOM;
use rails::Row;
pub use whose::{Whose, whose};

/// The clip in which a stock goes from how it comes to the other way.
pub const FOLD: &str = "fold";
/// The piece of a gun that is its magazine, and the point where any goes in.
const MAGAZINE: &str = "magazine";
const STOCK: &str = "stock";
const SIGHT: &str = "sight";
/// The piece of a sight that does not stay with the rest of it, which is `rear`, and how the
/// points begin that it can go on.
const FRONT: &str = "front";
const FRONT_ON: &str = "front_on_";
/// Where that of a second sight goes.
const CANTED_FRONT: &str = "canted_front";
/// The pieces of a gun that stand on its top rail.
const OVER_A_RAIL: [&str; 4] = [SIGHT, "scope", pack::CANTED, pack::MAGNIFIER];
/// What swings aside with a magnifier, and the point that it turns around.
const HINGE: &str = "hinge";

/// Named places on a model, in the editor's own cells: x to the right, y ahead, z up.
#[derive(Debug, Deserialize)]
struct Points {
    size: [i32; 3],
    points: BTreeMap<String, [f32; 3]>,
}

/// A part of a model that can move by itself.
#[derive(Clone, Debug)]
pub struct Piece {
    pub name: String,
    pub model: Model,
    /// Where its first voxel is in the whole.
    pub at: Cell,
    /// The one it is on, which comes before it.
    pub parent: Option<usize>,
    /// The place of the gun that it was put at, if it is no piece of the gun itself.
    pub place: Option<String>,
    /// What it turns around, in the whole.
    joint: Vec3,
}

/// A model with everything that belongs to it, in voxels as [`Model`] counts them.
#[derive(Clone, Debug)]
pub struct Shape {
    pub size: Cell,
    pub pieces: Vec<Piece>,
    /// Each with the piece that it is on.
    points: BTreeMap<String, (usize, [f32; 3])>,
    clips: BTreeMap<String, Clip>,
    rails: Vec<Row>,
    /// For sections of rail. Those whose points are gone are not there.
    holes: bolted::Holes,
    /// The folder of the second sight on it, if it has one.
    second: Option<String>,
}

impl Shape {
    /// From the folder of that name in the core pack. A magazine is a piece of its weapon,
    /// and so is what a gun comes with.
    pub fn load(folder: &str) -> Result<Self> {
        let magazine = folder.strip_prefix("magazines/");
        if let Some(name) = magazine.filter(|name| !name.contains('/')) {
            let magazine = pack::Magazine::load(&format!("core:{name}"))?;
            let weapon = format!("weapons/{}", pack::name(&magazine.part_of)?);
            let gun = Self::load(&weapon)?;
            if !path(folder, "vox")?.is_file() {
                return gun.only(MAGAZINE);
            }
            // With the rounds of the one in that gun, whose upper end it has.
            let (model, foot) = Self::own_magazine(folder)?;
            return gun.with_piece(model, foot)?.only(MAGAZINE);
        }
        let rig = path(folder, "rig.json")?;
        if rig.is_file() {
            let mut shape = rig::read(&rig)?;
            shape.rails = rails::rows(folder, &shape.pieces)?;
            shape.drill(folder)?;
            return Ok(shape);
        }
        let path = path(folder, "vox")?;
        if folder.starts_with("items/")
            && !path.is_file()
            && let Some(part) = pack::Item::load(folder)?.part_of
        {
            let gun = pack::name(&part.gun)?;
            return Self::load(&format!("weapons/{gun}"))?.alone(&part.piece);
        }
        Self::load_whole(folder)
    }

    /// One that has no rig, but only a model and its points.
    fn load_whole(folder: &str) -> Result<Self> {
        let path = path(folder, "vox")?;
        let shown = path.display();
        let mut models = Model::read(&file::bytes(&path)?);
        if let Ok(models) = &models {
            ensure!(models.len() == 1, "{shown} has several models and no rig");
        }
        let model = models
            .as_mut()
            .map(|models| models.remove(0))
            .map_err(|error| anyhow::anyhow!("{shown} is broken: {error:#}"))?;
        let path = self::path(folder, "points.json")?;
        let Points { size, points } = file::json(&path)?;
        let shown = path.display();
        let [wide, high, long] = model.size();
        ensure!(
            size == [wide, long, high],
            "{shown} is about another model: its size is {size:?}"
        );
        let turned = |[x, y, z]: [f32; 3]| [x, z, long as f32 - y];
        let points = points.into_iter().map(|(name, at)| (name, (0, turned(at))));
        let size = model.size();
        let pieces = vec![Piece {
            name: "whole".into(),
            model,
            at: [0; 3],
            parent: None,
            place: None,
            joint: Vec3::ZERO,
        }];
        let mut shape = Self {
            size,
            points: points.collect(),
            clips: BTreeMap::new(),
            rails: rails::rows(folder, &pieces)?,
            holes: BTreeMap::new(),
            second: None,
            pieces,
        };
        shape.drill(folder)?;
        Ok(shape)
    }

    /// The model of a magazine that has one of its own, and where on it the gun's point is.
    fn own_magazine(folder: &str) -> Result<(Model, [f32; 3])> {
        let own = Self::load_whole(folder)?;
        let foot = own.point(MAGAZINE);
        let foot = foot.with_context(|| format!("{folder} has no point {MAGAZINE}"))?;
        Ok((own.whole(), foot))
    }

    /// Another magazine instead of the one in it. Rounds that showed through that below where this
    /// one ends are gone.
    fn with_piece(mut self, model: Model, foot: [f32; 3]) -> Result<Self> {
        let (at, _) = self.magazine_at(foot)?;
        let is_it = |piece: &Piece| piece.name == MAGAZINE;
        let it = self.pieces.iter().position(is_it);
        let it = it.context("there is no magazine in it")?;
        for piece in &mut self.pieces {
            if piece.parent == Some(it) && piece.at[1] < at[1] {
                piece.model = Model::empty([0; 3]);
            }
        }
        (self.pieces[it].model, self.pieces[it].at) = (model, at);
        Ok(self)
    }

    /// Where the first voxel of a magazine is in this gun, and the number of the piece that it takes
    /// the place of. `foot` is where on it the gun's point is.
    fn magazine_at(&self, foot: [f32; 3]) -> Result<(Cell, usize)> {
        let spot = self
            .point(MAGAZINE)
            .context("the gun has no point magazine")?;
        let piece = self.pieces.iter().position(|piece| piece.name == MAGAZINE);
        let at = std::array::from_fn(|i| (spot[i] - foot[i]).round() as i32);
        Ok((at, piece.context("there is no magazine in it")?))
    }

    /// The magazine of this folder as it is in this gun: its model, where that is, and the piece
    /// that it takes the place of. None if it is the one that is in the gun's own model.
    pub fn magazine(&self, gun: &str, folder: &str) -> Result<Option<(Model, Cell, usize)>> {
        let first = pack::Weapon::load(gun)?.magazines.into_iter().next();
        let first = first.and_then(|id| Some(format!("magazines/{}", pack::name(&id).ok()?)));
        if first.as_deref() == Some(folder) {
            return Ok(None);
        }
        let (model, foot) = match path(folder, "vox")?.is_file() {
            true => Self::own_magazine(folder)?,
            false => {
                let own = Self::load(folder)?;
                let foot = own.point(MAGAZINE).context("it has no such point")?;
                let mut pieces = own.pieces.into_iter();
                let own = pieces.find(|piece| piece.name == MAGAZINE);
                let own = own.context("there is no magazine in it")?;
                let foot = std::array::from_fn(|i| foot[i] - own.at[i] as f32);
                (own.model, foot)
            }
        };
        let (at, piece) = self.magazine_at(foot)?;
        Ok(Some((model, at, piece)))
    }

    /// Only this piece and what is on it, with the point that it is at.
    fn only(mut self, name: &str) -> Result<Self> {
        let is_it = |piece: &Piece| piece.name == name;
        let it = self.pieces.iter().position(is_it);
        let it = it.with_context(|| format!("there is no piece {name}"))?;
        if let Some((on, _)) = self.points.get_mut(name) {
            *on = it;
        }
        let mut numbers = BTreeMap::new();
        let mut pieces = Vec::new();
        for (number, mut piece) in std::mem::take(&mut self.pieces).into_iter().enumerate() {
            let on = piece.parent.and_then(|on| numbers.get(&on).copied());
            if number == it || on.is_some() {
                piece.parent = on;
                numbers.insert(number, pieces.len());
                pieces.push(piece);
            }
        }
        self.pieces = pieces;
        let points = std::mem::take(&mut self.points).into_iter();
        let kept = points.filter_map(|(name, (on, at))| Some((name, (*numbers.get(&on)?, at))));
        self.points = kept.collect();
        self.rails.retain_mut(|row| {
            let on = numbers.get(&row.piece).copied();
            row.piece = on.unwrap_or_default();
            on.is_some()
        });
        self.clips.retain(|name, _| moving::is_of_a_sight(name));
        self.enclose();
        Ok(self)
    }

    /// The same without what is on it. That moves by itself, or has a place of its own.
    fn alone(mut self, name: &str) -> Result<Self> {
        let it = self.pieces.iter().position(|piece| piece.name == name);
        for piece in &mut self.pieces {
            piece.parent = piece.parent.filter(|on| Some(*on) != it);
        }
        self.only(name)
    }

    /// All points that are not on a piece which goes with what is at one of these places, with how far
    /// each is from the front.
    pub fn spots<'a>(&'a self, places: &'a [&str]) -> impl Iterator<Item = (&'a str, f32)> {
        let stays = move |on: usize| !self.is_part_of(on, places);
        let points = self.points.iter().filter(move |(_, (on, _))| stays(*on));
        points.map(|(name, (_, at))| (name.as_str(), at[2]))
    }

    /// Whether a piece is at one of these places, or on something that is.
    pub fn is_part_of(&self, piece: usize, places: &[&str]) -> bool {
        let piece = &self.pieces[piece];
        let on = piece.parent.is_some_and(|on| self.is_part_of(on, places));
        on || places.contains(&piece.name.as_str())
    }

    pub fn point(&self, name: &str) -> Option<[f32; 3]> {
        self.points.get(name).map(|(_, at)| *at)
    }

    /// The name of the piece that a point is on.
    pub fn on(&self, point: &str) -> Option<&str> {
        let number = self.piece_with(point)?;
        self.pieces.get(number).map(|piece| piece.name.as_str())
    }

    /// The number of the piece that a point is on.
    pub fn piece_with(&self, point: &str) -> Option<usize> {
        self.points.get(point).map(|(piece, _)| *piece)
    }

    /// Whether it has any clips to move in, apart from those of its sights.
    pub fn is_animated(&self) -> bool {
        !self.clips.keys().all(|name| moving::is_of_a_sight(name))
    }

    pub fn clip(&self, name: &str) -> Result<&Clip> {
        self.clips
            .get(name)
            .with_context(|| format!("there is no clip {name}"))
    }

    /// What a piece turns around, in voxels of the whole.
    pub fn joint(&self, piece: usize) -> Vec3 {
        self.pieces[piece].joint
    }

    /// Where every piece is, in voxels of the whole. `moved` tells how each is turned around
    /// its joint and moved, before what it is on moves it too.
    pub fn placed(&self, moved: &[Placed]) -> Vec<Placed> {
        let mut all: Vec<Placed> = Vec::with_capacity(self.pieces.len());
        for (piece, &Placed { turn, by }) in self.pieces.iter().zip(moved) {
            let by = by + piece.joint - turn.turn(piece.joint);
            let own = Placed { turn, by };
            all.push(piece.parent.map_or(own, |parent| own.on(all[parent])));
        }
        all
    }

    /// A gun with everything that is on it.
    pub fn of_gun(gun: &Gun) -> Result<Self> {
        let mut shape = Self::load(gun.folder)?;
        // Other things can be shown like this too, and have no places.
        let is_weapon = gun.folder.starts_with("weapons/");
        let weapon = is_weapon.then(|| pack::Weapon::load(gun.folder));
        let places = weapon.transpose()?.map(|weapon| weapon.places);
        let places_of: Vec<_> = places.iter().flat_map(|all| all.keys().cloned()).collect();
        let places = places.iter().flat_map(|places| places.keys());
        let empty: Vec<_> = places.filter(|p| !gun.fitted.contains_key(*p)).collect();
        // What is on a piece that is gone is gone too, and comes after it.
        let mut gone = vec![false; shape.pieces.len()];
        for (number, piece) in shape.pieces.iter_mut().enumerate() {
            let on = piece.parent.is_some_and(|parent| gone[parent]);
            if on || empty.contains(&&piece.name) {
                // It stays without a voxel, for the clips that move it.
                piece.model = Model::empty([0; 3]);
                gone[number] = true;
            }
        }
        let mut fronts = Vec::new();
        let mut hinged = Vec::new();
        let load = |(place, folder): (&String, &&'static str)| {
            let mut own = Self::load(&bolted::folder(place, folder))?;
            if own.pieces.iter().any(|piece| piece.name == FRONT) {
                let front = own.clone().only(FRONT)?;
                fronts.push((place.clone(), format!("{folder}/{FRONT}"), front));
                own = own.only("rear")?;
            }
            if own.pieces.iter().any(|piece| piece.name == HINGE) {
                hinged.push((format!("{folder}/{HINGE}"), own.clone().only(HINGE)?));
                own.keep(|name| name != HINGE);
                own.enclose();
            }
            Ok((place.clone(), *folder, own))
        };
        let mut left = gun.fitted.iter().map(load).collect::<Result<Vec<_>>>()?;
        let on_the_gun = shape.points.get(SIGHT).copied();
        let mut rear = None;
        // What others go on comes before them.
        while !left.is_empty() {
            let waits = |place: &str, rails: &[Row]| {
                let point = places::first_of(place).unwrap_or(place);
                // A slot can be on any part that brings a rail.
                let shared = places::shares(point).filter(|_| shape.point(point).is_none());
                let needs_rails = rails.is_empty() && gun.slots.contains_key(place);
                let mut others = left.iter().filter(|(own, ..)| own != place);
                let is_crowded = place == pack::CANTED && gun.fitted.contains_key(pack::MAGNIFIER);
                // What is clamped beside the barrel is held by such a point, and nothing goes there.
                let brings = |there: &str, other: &Self, point: &str| {
                    let is_beside = places::side(there).is_some_and(|side| side != Side::Top);
                    let is_side = bolted::MOUNTS.iter().any(|(_, side)| *side == point);
                    !(is_beside && is_side) && other.point(point).is_some()
                };
                others.any(|(there, _, other)| {
                    let leads = is_crowded && other.point(CANTED_FRONT).is_some();
                    let carries = needs_rails && !other.rails.is_empty();
                    let shares =
                        shared.is_some_and(|at| *there != SIGHT && brings(there, other, at));
                    leads || carries || shares || brings(there, other, point)
                })
            };
            let next = left
                .iter()
                .position(|(place, _, own)| !waits(place, &own.rails));
            let (place, folder, own) = left.remove(next.unwrap_or(0));
            let mut own = own.turned_for(&place);
            shape.place_beside(&place);
            let moved = shape.bolt(&place, folder, gun.slots.get(&place).copied())?;
            for row in &mut own.rails {
                row.moved = moved;
            }
            if place == SIGHT && pack::Item::load(folder)?.part_of.is_some() {
                // The gun's own stays where it is, and a rail does not lift it.
                shape.points.extend(on_the_gun.map(|at| (SIGHT.into(), at)));
            }
            if let Some(slot) = gun.slots.get(&place) {
                shape.slide_to(&place, gun.folder, *slot)?;
            } else if place == pack::CANTED && gun.fitted.contains_key(pack::MAGNIFIER) {
                shape.make_way();
            }
            if place == SIGHT {
                rear = shape.point_there(SIGHT);
            }
            shape
                .fit(&place, folder, own)
                .with_context(|| format!("{folder} cannot be at {place} of {}", gun.folder))?;
            if place == STOCK && pack::Item::load(folder)?.part_of.is_none() {
                shape.leave_out_what_folds(&places_of);
            }
        }
        for (place, name, front) in fronts {
            let spot = match place == pack::CANTED {
                true => shape
                    .point_there(CANTED_FRONT)
                    .or_else(|| shape.end_of_rail(rear?)),
                false => shape.foremost().or_else(|| shape.end_of_rail(rear?)),
            };
            if let Some(spot) = spot {
                let spot = shape.beside_others(&front, spot, rear);
                shape.points.insert(FRONT.into(), spot);
                shape.fit(FRONT, &name, front)?;
            }
        }
        for (name, own) in hinged {
            shape.fit(HINGE, &name, own)?;
        }
        if gun.flipped && shape.clip(FOLD).is_ok() {
            shape = shape.folded()?;
        }
        shape.enclose();
        shape.second = gun.fitted.get(pack::CANTED).map(|&folder| folder.into());
        Ok(shape)
    }

    /// A second place on a rail is where the first one is, until it has a slot. What has a place at its left
    /// has one at its right too.
    fn place_beside(&mut self, place: &str) {
        let first = places::first_of(place).unwrap_or(place);
        // What is right of holes needs a section there, whatever is left of them.
        let is_drilled = first == "right" && self.points.contains_key("right_mount");
        if self.points.contains_key(place) || (is_drilled && !self.points.contains_key(first)) {
            return;
        }
        let other = || {
            let (on, [x, y, z]) = self.points.get("left").copied()?;
            let middle = self.point("under").or_else(|| self.point("grip"))?[0];
            (first == "right").then_some((on, [2.0 * middle - x, y, z]))
        };
        let shared = || self.points.get(places::shares(place)?).copied();
        let own = self.points.get(first).copied();
        if let Some(spot) = own.or_else(other).or_else(shared) {
            self.points.insert(place.into(), spot);
        }
    }

    /// Turned around the barrel for another side of a gun than it is made for, if this place is on one.
    /// The point that it is held by has the name of the place then.
    pub fn turned_for(mut self, place: &str) -> Self {
        let made_for = ["right", "left", "under"];
        let made_for = made_for
            .into_iter()
            .find(|on| self.points.contains_key(*on));
        let (Some(from), Some(side)) = (made_for, places::side(place)) else {
            return self;
        };
        if self.points.contains_key(place) {
            return self;
        }
        // Away from the barrel, for what is made for the right of it, which the left is the mirror image of.
        let put = |[x, y, z]: [f32; 3]| {
            let out = if from == "left" { -x } else { x };
            match side {
                _ if from == "under" => [x, y, z],
                Side::Right | Side::RightHoles => [out, y, z],
                Side::Left | Side::LeftHoles => [-out, y, z],
                Side::Top => [-y, out, z],
                Side::Below | Side::LowerHoles => [y, -out, z],
            }
        };
        for piece in &mut self.pieces {
            (piece.model, piece.at) = piece.model.moved(piece.at, put);
            let [x, y, z] = put([piece.joint.x, piece.joint.y, piece.joint.z]);
            piece.joint = Vec3::new(x, y, z);
        }
        for (_, at) in self.points.values_mut() {
            *at = put(*at);
        }
        if let Some(point) = self.points.remove(from) {
            self.points.insert(place.into(), point);
        }
        self.enclose();
        self
    }

    /// Have a place where a slot of its rail begins, on the piece that this slot is on.
    fn slide_to(&mut self, place: &str, gun: &str, slot: u8) -> Result<()> {
        let Some(side) = places::side(place) else {
            return Ok(());
        };
        let first = places::first_slots(gun)?;
        let first = first.get(&side);
        let there = first.and_then(|first| self.slot(side, *first, slot));
        if let (Some((piece, at)), Some(spot)) = (there, self.points.get_mut(place)) {
            spot.0 = piece;
            spot.1[2] = at;
        }
        Ok(())
    }

    /// Behind the first sight there is a magnifier. If the second sight would be there too, it goes
    /// ahead of both.
    fn make_way(&mut self) {
        let behind = |name: &str| self.point(name).map(|at| at[2]);
        let is_behind = behind(pack::CANTED) > behind(SIGHT);
        if let Some(ahead) = self.point_there(CANTED_FRONT).filter(|_| is_behind) {
            self.points.insert(pack::CANTED.into(), ahead);
        }
    }

    /// Whether a piece is what swings aside with a magnifier, by its name.
    pub fn swings(piece: &str) -> bool {
        piece
            .strip_suffix(HINGE)
            .is_some_and(|item| item.ends_with('/'))
    }

    /// What that turns around, if there is a magnifier.
    pub fn hinge(&self) -> Option<Vec3> {
        let mut pieces = self.pieces.iter();
        Some(pieces.find(|piece| Self::swings(&piece.name))?.joint)
    }

    /// Its own stock is gone, and with it the pieces on that which only move when it folds.
    /// Whatever has a place of its own stays.
    fn leave_out_what_folds(&mut self, places: &[String]) {
        let is_it = |piece: &Piece| piece.name == STOCK;
        let Some(stock) = self.pieces.iter().position(is_it) else {
            return;
        };
        for piece in &mut self.pieces {
            if piece.parent == Some(stock) && !places.contains(&piece.name) {
                piece.model = Model::empty([0; 3]);
            }
        }
    }

    /// With its stock set the other way for good, as in a picture. It cannot move after that.
    fn folded(mut self) -> Result<Self> {
        let clip = self.clip(FOLD)?;
        let moved = |piece: &Piece| clip.moved(&piece.name, clip.seconds());
        let moved = self
            .pieces
            .iter()
            .map(|piece| moved(piece).unwrap_or(Placed::AT_REST));
        let placed = self.placed(&moved.collect::<Vec<_>>());
        let put = |on: usize, [x, y, z]: [f32; 3]| {
            let at = placed[on].put(Vec3::new(x, y, z));
            [at.x, at.y, at.z]
        };
        for (on, piece) in self.pieces.iter_mut().enumerate() {
            let is_there = piece.model.size() != [0; 3];
            if is_there && placed[on] != Placed::AT_REST {
                (piece.model, piece.at) = piece.model.moved(piece.at, |at| put(on, at));
                piece.joint = placed[on].put(piece.joint);
            }
        }
        for (on, at) in self.points.values_mut() {
            *at = put(*on, *at);
        }
        // No rail is on a stock, which is all that folds.
        self.clips.retain(|name, _| moving::is_of_a_sight(name));
        Ok(self)
    }

    /// A point and its piece, if that is not gone.
    fn point_there(&self, name: &str) -> Option<(usize, [f32; 3])> {
        let point = self.points.get(name).copied();
        point.filter(|(on, _)| self.pieces[*on].model.size() != [0; 3])
    }

    /// Where a front sight goes: on the rail or gas block that is furthest ahead.
    fn foremost(&self) -> Option<(usize, [f32; 3])> {
        let points = self.points.iter();
        let points = points.filter(|(name, _)| name.starts_with(FRONT_ON));
        let is_there = |(on, _): &(usize, _)| self.pieces[*on].model.size() != [0; 3];
        let points = points.map(|(_, point)| *point).filter(is_there);
        points.min_by(|(_, a), (_, b)| a[2].total_cmp(&b[2]))
    }

    /// The slots of the rails on top that are as high as the one below the rear sight. In the last of them
    /// is the front sight of a gun that has no spot for one.
    fn level_with(&self, (on, rear): (usize, [f32; 3])) -> Vec<(usize, [f32; 3])> {
        let top = |piece: &Piece| (piece.at[1] + piece.model.size()[1]) as f32;
        let level =
            |row: &Row| row.piece == on || (top(&self.pieces[row.piece]) - rear[1]).abs() < 1.5;
        let rows = self.rows(Side::Top).into_iter().filter(level);
        rows.flat_map(|row| {
            let middle = move |slot: u8| row.from - (f32::from(slot) + 0.5) * rails::EVERY;
            (0..row.slots).map(move |slot| (row.piece, [rear[0], rear[1], middle(slot)]))
        })
        .collect()
    }

    fn end_of_rail(&self, rear: (usize, [f32; 3])) -> Option<(usize, [f32; 3])> {
        let slots = self.level_with(rear).into_iter();
        slots.min_by(|(_, a), (_, b)| a[2].total_cmp(&b[2]))
    }

    /// Where a front sight has room that would be at `spot`: there, or else as far ahead as there is
    /// nothing else. It takes no slot, as it folds down between the others.
    fn beside_others(
        &self,
        front: &Self,
        spot: (usize, [f32; 3]),
        rear: Option<(usize, [f32; 3])>,
    ) -> (usize, [f32; 3]) {
        let Some(foot) = front.point(FRONT) else {
            return spot;
        };
        let rails = self.rows(Side::Top);
        let is_other = |(number, piece): &(usize, &Piece)| {
            let is_part = OVER_A_RAIL.contains(&piece.name.as_str()) || piece.name.contains('/');
            is_part && rails.iter().all(|row| row.piece != *number)
        };
        let others = self.pieces.iter().enumerate().filter(is_other);
        let others: Vec<&Piece> = others.map(|(_, piece)| piece).collect();
        let has_room = |(on, spot): &(usize, [f32; 3])| {
            let low: [i32; 3] = std::array::from_fn(|i| (spot[i] - foot[i]).round() as i32);
            let others = others
                .iter()
                .filter(|piece| !std::ptr::eq(**piece, &self.pieces[*on]));
            others.into_iter().all(|other| {
                front.pieces.iter().all(|own| {
                    let at = std::array::from_fn(|i| low[i] + own.at[i] - other.at[i]);
                    !own.model.meets(&other.model, at)
                })
            })
        };
        if has_room(&spot) {
            return spot;
        }
        let mut slots = rear.map_or(Vec::new(), |rear| {
            let mut slots = self.level_with(rear);
            slots.retain(|(_, at)| at[2] < rear.1[2]);
            slots
        });
        slots.sort_by(|(_, a), (_, b)| a[2].total_cmp(&b[2]));
        slots.into_iter().find(has_room).unwrap_or(spot)
    }

    /// Put something where the point of that name is, which it has too. If there is a piece
    /// of that name, it takes its place, and moves as that one did. All its other points
    /// count from then on, and where it ends is the new muzzle, if it has an `exit`.
    fn fit(&mut self, place: &str, folder: &str, mut own: Self) -> Result<()> {
        let &(on, spot) = self
            .points
            .get(place)
            .context("the gun has no such point")?;
        let foot = own.point(place).context("it has no such point")?;
        let low: [f32; 3] = std::array::from_fn(|i| spot[i] - foot[i]);
        let at = low.map(|n| n.round() as i32);
        // A part that is cut out of a gun still knows of the holes in all of it.
        let holes = own.holes();
        let moving = own.take_moving();
        let model = own.whole();
        let replaced = self.pieces.iter().position(|piece| piece.name == place);
        let number = match replaced {
            Some(number) => {
                let piece = &mut self.pieces[number];
                (piece.model, piece.at) = (model, at);
                self.rails.retain(|row| row.piece != number);
                self.forget_sides(number, !holes.is_empty());
                // What it replaces may have had a place for a front sight that it has not.
                self.points
                    .retain(|name, (on, _)| *on != number || !name.starts_with(FRONT_ON));
                number
            }
            None => {
                self.pieces.push(Piece {
                    name: folder.into(),
                    model,
                    at,
                    parent: Some(on),
                    place: Some(place.to_owned()),
                    joint: Vec3::new(spot[0], spot[1], spot[2]),
                });
                self.pieces.len() - 1
            }
        };
        // What moves by itself stays a piece of its own, on the rest of the part.
        let mut moved_to = BTreeMap::new();
        for moving::Moving {
            number: was,
            mut piece,
        } in moving
        {
            let name = format!("{folder}/{}", piece.name);
            self.take_clips(&own.clips, &piece.name, &name);
            piece.name = name;
            piece.at = std::array::from_fn(|i| at[i] + piece.at[i]);
            piece.joint += Vec3::new(at[0] as f32, at[1] as f32, at[2] as f32);
            piece.parent = Some(number);
            moved_to.insert(was, self.pieces.len());
            self.pieces.push(piece);
        }
        self.rails.extend(own.rails.into_iter().map(|row| Row {
            piece: number,
            from: at[2] as f32 + row.from,
            ..row
        }));
        self.holes.extend(holes);
        for (name, (on, point)) in own.points {
            if name == place {
                continue;
            }
            let name = if name == "exit" {
                "muzzle".into()
            } else {
                name
            };
            let point = std::array::from_fn(|i| at[i] as f32 + point[i]);
            let on = moved_to.get(&on).copied().unwrap_or(number);
            self.points.insert(name, (on, point));
        }
        Ok(())
    }

    /// Count from the lowest voxel there is now, and as far as they go.
    fn enclose(&mut self) {
        let ends = |i: usize| {
            let pieces = self.pieces.iter().filter(|p| p.model.size() != [0; 3]);
            let pieces = pieces.map(move |p| (p.at[i], p.at[i] + p.model.size()[i]));
            pieces.fold((i32::MAX, i32::MIN), |(low, high), (from, to)| {
                (low.min(from), high.max(to))
            })
        };
        let ends: [(i32, i32); 3] = std::array::from_fn(ends);
        let by = ends.map(|(low, _)| low as f32);
        self.size = ends.map(|(low, high)| high - low);
        for piece in &mut self.pieces {
            piece.at = std::array::from_fn(|i| piece.at[i] - ends[i].0);
            piece.joint = piece.joint - Vec3::new(by[0], by[1], by[2]);
        }
        for (_, point) in self.points.values_mut() {
            *point = std::array::from_fn(|i| point[i] - by[i]);
        }
        for row in &mut self.rails {
            row.from -= by[2];
        }
    }

    /// Only have the pieces that are wanted, by their names. The others stay without a voxel, for
    /// what is on them and for the clips.
    pub fn keep(&mut self, is_wanted: impl Fn(&str) -> bool) {
        let unwanted = self.pieces.iter_mut().filter(|p| !is_wanted(&p.name));
        unwanted.for_each(|piece| piece.model = Model::empty([0; 3]));
    }

    /// Leave out of some pieces, by their names, what another one fills when all are at rest.
    pub fn cut_out(&mut self, name: &str, of: impl Fn(&str) -> bool) {
        let Some(over) = self.pieces.iter().position(|piece| piece.name == name) else {
            return;
        };
        let (model, at) = (self.pieces[over].model.clone(), self.pieces[over].at);
        for piece in self.pieces.iter_mut().filter(|piece| of(&piece.name)) {
            let low = std::array::from_fn(|i| at[i] - piece.at[i]);
            piece.model = piece.model.outside(&model, low);
        }
    }

    pub fn forget_point(&mut self, name: &str) {
        self.points.remove(name);
    }

    /// Have a point somewhere else on the same piece.
    pub fn move_point(&mut self, name: &str, at: [f32; 3]) {
        if let Some((_, point)) = self.points.get_mut(name) {
            *point = at;
        }
    }

    /// Left and right changed over, for something of one piece that does not move.
    pub fn mirrored(mut self) -> Self {
        let wide = self.size[0];
        for piece in &mut self.pieces {
            piece.at[0] = wide - piece.at[0] - piece.model.size()[0];
            piece.model = piece.model.mirrored();
        }
        for (_, point) in self.points.values_mut() {
            point[0] = wide as f32 - point[0];
        }
        self
    }

    /// All of it as one model, at rest.
    pub fn whole(&self) -> Model {
        Model::together(self.size, self.pieces.iter().map(|p| (&p.model, p.at)))
    }

    /// The same, as large, but without the piece of this name and what is on that.
    fn without(&self, name: &str) -> Model {
        let goes = |piece: &Piece| {
            let on = std::iter::successors(Some(piece), |one| self.pieces.get(one.parent?));
            on.into_iter().any(|one| one.name == name)
        };
        let left = self.pieces.iter().filter(|piece| !goes(piece));
        Model::together(self.size, left.map(|p| (&p.model, p.at)))
    }
}

/// `packs/core/<folder>/<name>.<kind>`, where `name` is the last part of `folder`.
fn path(folder: &str, kind: &str) -> Result<PathBuf> {
    let name = folder.rsplit('/').next().unwrap_or(folder);
    let folder = paths::core_pack()?.join(folder);
    Ok(folder.join(format!("{name}.{kind}")))
}

/// A model for looking at, with nothing on it that moves.
pub fn load(folder: &str) -> Result<Model> {
    Ok(Shape::load(folder)
        .with_context(|| format!("no model in {folder}"))?
        .whole())
}

/// The names of the points of a model, without loading its voxels if they can be had without.
/// A piece of a gun has none of its own.
pub fn points(folder: &str) -> Result<Vec<String>> {
    let path = path(folder, "points.json")?;
    if path.is_file() {
        let Points { points, .. } = file::json(&path)?;
        return Ok(points.into_keys().collect());
    }
    if pack::Item::load(folder)?.part_of.is_some() {
        return Ok(Vec::new());
    }
    Ok(Shape::load(folder)?.points.into_keys().collect())
}

/// A gun for looking at, with what is on it, and with the magazine of this folder in it, or without
/// any.
pub fn with_fitted(gun: &Gun, magazine: Option<&str>) -> Result<Model> {
    let shape = with_magazine(gun, magazine)?;
    Ok(match magazine {
        Some(_) => shape.whole(),
        None => shape.without(MAGAZINE),
    })
}

/// A gun with what is on it, and the magazine of this folder in it.
pub fn loaded(gun: &Gun, magazine: &str) -> Result<Shape> {
    with_magazine(gun, Some(magazine))
}

fn with_magazine(gun: &Gun, magazine: Option<&str>) -> Result<Shape> {
    let mut shape = Shape::of_gun(gun)?;
    let new = magazine.map(|folder| shape.magazine(gun.folder, folder));
    if let Some((model, at, piece)) = new.transpose()?.flatten() {
        (shape.pieces[piece].model, shape.pieces[piece].at) = (model, at);
        shape.enclose();
    }
    Ok(shape)
}

/// How large a gun is, and where on it its places are, by their names.
pub type Marks = ([i32; 3], BTreeMap<String, [f32; 3]>);

/// How large a gun is, and where its places are on it, in voxels from its middle.
pub fn marks(gun: &Gun) -> Result<Marks> {
    let shape = Shape::of_gun(gun)?;
    let middle = shape.size.map(|n| n as f32 / 2.0);
    let points = shape.points.into_iter();
    let beside = |at: [f32; 3]| std::array::from_fn(|i| at[i] - middle[i]);
    let points = points.map(|(name, (_, at))| (name, beside(at)));
    Ok((shape.size, points.collect()))
}

/// A magazine, or one round of a kind, to be seen from all around.
pub fn solid(folder: &str) -> Result<Model> {
    let is_round = folder.starts_with("ammo/");
    let round = format!("{folder}/round");
    let folder = if is_round { &round } else { folder };
    Ok(Shape::load(folder)?.whole())
}

/// What is on the tiles of a magazine or of loose rounds: a still picture, as the models of
/// those are too dark and fine for that. In the mouth of a magazine that is not empty lies one of its
/// rounds, and there is a place for one of another kind under it. Drums and their rounds are seen
/// from the front.
pub fn still(folder: &str, rounds: [Option<&str>; 2]) -> Result<Model> {
    let mut shape = Shape::load(&format!("{folder}/tile"))?;
    let name = match shape.point("front") {
        Some(_) => "tile_end",
        None => "tile_round",
    };
    for (place, round) in ["round", "second"].into_iter().zip(rounds) {
        let Some(round) = round else { continue };
        let round = format!("{round}/{name}");
        let mut own = Shape::load(&round)?;
        let foot = own.points.remove("round");
        let foot = foot.context("it has no such point")?;
        own.points.insert(place.into(), foot);
        shape.fit(place, &format!("{round}, {place}"), own)?;
    }
    Ok(shape.whole())
}

#[cfg(test)]
mod tests {
    use super::*;
    use backup_sim::stash::Side;

    #[test]
    fn a_muzzle_is_at_the_front() {
        let smg9 = Shape::load("weapons/smg9").unwrap();
        assert_eq!(smg9.point("muzzle").unwrap()[2], 0.0);
        assert!(smg9.is_animated());
        assert!(smg9.point("handle").is_none());
    }

    /// A tooth of two voxels begins every slot, and after it there is a gap of two.
    #[test]
    fn rails_are_where_the_teeth_of_the_models_are() {
        let mut seen = 0;
        for folder in [
            "weapons/mk7",
            "weapons/mk4",
            "weapons/smg9",
            "items/mkgl_rails",
        ] {
            let shape = Shape::load(folder).unwrap();
            for side in Side::ALL {
                for row in shape.rows(side) {
                    let piece = &shape.pieces[row.piece];
                    let long = piece.model.size()[2] as f32;
                    let (front, rear) = (piece.at[2] as f32, piece.at[2] as f32 + long);
                    let end = row.from - f32::from(row.slots) * rails::EVERY;
                    assert!(
                        row.from <= rear,
                        "{folder} {side:?} begins behind its piece"
                    );
                    // The last gap can be beyond the end.
                    assert!(
                        end >= front - 2.0,
                        "{folder} {side:?} ends ahead of its piece"
                    );
                    seen += 1;
                }
            }
        }
        assert_eq!(seen, 14, "a rail is missing");
    }

    #[test]
    fn a_handguard_brings_its_own_rails() {
        let gun = |fitted: &[(&str, &'static str)]| {
            let fitted = fitted.iter().map(|(at, folder)| ((*at).into(), *folder));
            let gun = Gun {
                folder: "weapons/mk7",
                fitted: fitted.collect(),
                slots: BTreeMap::new(),
                flipped: false,
            };
            Shape::of_gun(&gun).unwrap()
        };
        let slots = |shape: &Shape| {
            let rows = shape.rows(Side::Top);
            shape.slots(Side::Top, rows[0].from).count()
        };
        let none = gun(&[]);
        let long = gun(&[("handguard", "items/mk7_long_handguard")]);
        assert_eq!(slots(&none), 22, "only those on the body");
        assert_eq!(slots(&long), 22 + 29);
    }

    #[test]
    fn no_rounds_hang_in_the_air_without_a_magazine() {
        for folder in ["weapons/smg9", "weapons/g9"] {
            let gun = Shape::load(folder).unwrap();
            let belongs = |piece: &&Piece| {
                let name = piece.name.as_str();
                name == "magazine" || name == "round" || name.starts_with("fill_")
            };
            assert!(gun.pieces.iter().filter(belongs).count() > 5, "{folder}");
            let left = gun.pieces.iter().filter(|piece| !belongs(piece));
            let left = Model::together(gun.size, left.map(|p| (&p.model, p.at)));
            assert_eq!(gun.without("magazine"), left, "{folder}");
        }
    }

    #[test]
    fn there_is_a_place_for_two_kinds_of_rounds_on_every_magazine() {
        let folder = paths::core_pack().unwrap().join("magazines");
        for entry in std::fs::read_dir(folder).unwrap() {
            let name = entry.unwrap().file_name().into_string().unwrap();
            let still = |second| {
                let folder = format!("magazines/{name}");
                super::still(&folder, [Some("ammo/9mm"), second]).unwrap()
            };
            let (one, two) = (still(None), still(Some("ammo/9mm_subsonic")));
            assert_eq!(one.size(), two.size(), "{name}");
            assert_ne!(one, two, "{name}");
        }
    }

    /// The G9 was approved in one piece, with these measures.
    #[test]
    fn the_parts_of_the_g9_make_the_whole_one() {
        let g9 = Shape::load("weapons/g9").unwrap();
        assert_eq!(g9.size, [13, 52, 79]);
        for (name, [x, y, z]) in [
            ("grip", [7, 13, 20]),
            ("support", [7, 24, 18]),
            ("muzzle", [7, 79, 46]),
            ("aim", [7, 12, 52]),
        ] {
            let expected = [x, z, 79 - y].map(|n| n as f32);
            assert_eq!(g9.point(name), Some(expected), "{name}");
        }
        assert_eq!(g9.point("sight"), None, "that takes another slide");
        let other = Gun::new("weapons/g9").with("slide", "items/zebra_slide");
        let other = Shape::of_gun(&other).unwrap();
        assert_eq!(other.size, g9.size);
        let slide = other.piece_with("sight").unwrap();
        assert_eq!(other.pieces[slide].name, "slide");
    }

    #[test]
    fn the_clips_of_the_g9_go_the_right_way() {
        let g9 = Shape::load("weapons/g9").unwrap();
        // Where a point of a piece goes, from where it is at rest.
        let goes = |clip: &str, piece: &str, away: Vec3, seconds: f32| {
            let clip = g9.clip(clip).unwrap();
            let still = |piece: &Piece| {
                let moved = clip.moved(&piece.name, seconds);
                moved.unwrap_or(Placed::AT_REST)
            };
            let number = g9.pieces.iter().position(|p| p.name == piece);
            let number = number.unwrap();
            let at = g9.pieces[number].joint + away;
            let moved: Vec<_> = g9.pieces.iter().map(still).collect();
            g9.placed(&moved)[number].put(at) - at
        };
        let slide = goes("fire_last", "slide", Vec3::ZERO, 0.12);
        assert_eq!(slide, Vec3::new(0.0, 0.0, 16.0), "back, towards the eye");
        let below = Vec3::new(0.0, -5.0, 0.0);
        let trigger = goes("fire", "trigger", below, 0.06);
        assert!(trigger.z > 1.0, "its end is pulled back: {trigger:?}");
        let clip = g9.clip("reload").unwrap();
        let out = clip.marker("magazine_out").unwrap();
        for piece in ["magazine", "round", "fill_1"] {
            let magazine = goes("reload", piece, Vec3::ZERO, out);
            assert!(magazine.y < -100.0, "{piece} goes down: {magazine:?}");
        }
        let back = goes("reload", "magazine", below, clip.seconds());
        assert!(back.length() < 1e-3, "{back:?}");
    }

    /// What takes the place of the trigger moves as that one does with each shot.
    #[test]
    fn a_dtt_goes_back_and_forth_on_every_gun_that_takes_one() {
        let guns = [
            ("g9", "items/dtt_g9"),
            ("smg9", "items/dtt_smg9"),
            ("mk4", "items/dtt_ar15"),
            ("mk16", "items/dtt_ar15"),
            ("novacain", "items/dtt_ar15"),
            ("giselle", "items/dtt_ar15"),
            ("hyna", "items/dtt_hyna"),
        ];
        for (name, dtt) in guns {
            let folder: &str = &format!("weapons/{name}");
            let gun = Gun::new(folder.to_owned().leak()).with("trigger", dtt);
            let shape = Shape::of_gun(&gun).unwrap();
            let trigger = shape.pieces.iter().find(|piece| piece.name == "trigger");
            let own = Shape::load(dtt).unwrap();
            assert_eq!(trigger.unwrap().model.size(), own.whole().size(), "{name}");
            let clip = shape.clip("fire").unwrap();
            let end = |seconds: f32| {
                let moved = clip.moved("trigger", seconds).unwrap_or(Placed::AT_REST);
                moved.put(Vec3::new(0.0, -5.0, 0.0)).z
            };
            assert!(end(clip.seconds() / 2.0) > 1.0, "{name}: pulled back");
            assert!(
                end(clip.seconds()).abs() < 1e-3,
                "{name}: and forward again"
            );
        }
    }

    #[test]
    fn a_magazine_looks_like_the_one_in_its_gun() {
        for name in ["g9", "smg9"] {
            let gun = Shape::load(&format!("weapons/{name}")).unwrap();
            let own = Shape::load(&format!("magazines/{name}_magazine")).unwrap();
            assert_eq!(own.pieces[0].name, "magazine");
            assert!(own.pieces.iter().any(|piece| piece.name == "round"));
            assert!(own.size[1] < gun.size[1] && own.size[2] < gun.size[2]);
            let low = |i: usize| own.pieces.iter().map(|piece| piece.at[i]).min();
            assert_eq!([0, 1, 2].map(low), [Some(0); 3], "nothing is around it");
        }
    }

    #[test]
    fn a_sight_is_seen_on_top_of_its_gun() {
        // The slide it comes with has no place for one.
        assert!(with_fitted(&Gun::new("weapons/g9").with("sight", "items/red_dot"), None).is_err());
        let plain = Gun::new("weapons/g9").with("slide", "items/zebra_slide");
        let with = plain.clone().with("sight", "items/red_dot");
        let [plain, with] = [plain, with].map(|gun| with_fitted(&gun, None).unwrap().size());
        let dot = load("items/red_dot").unwrap().size();
        assert!(
            with[1] > plain[1] && with[1] <= plain[1] + dot[1],
            "{with:?}"
        );
        assert_eq!(with[2], plain[2], "but not longer");
        assert!(with_fitted(&Gun::new("weapons/g9").with("side", "items/red_dot"), None).is_err());
    }

    /// What it comes with is cut from the gun, so put back it is the same again.
    #[test]
    fn a_gun_can_be_taken_apart_and_put_together() {
        for (folder, own) in [
            ("weapons/g9", 3),
            ("weapons/smg9", 5),
            ("weapons/saba", 5),
            ("weapons/bernard", 6),
            ("weapons/add", 6),
            ("weapons/novacain", 7),
            ("weapons/giselle", 7),
            ("weapons/mk4", 7),
            ("weapons/mk16", 7),
            ("weapons/hyna", 5),
            ("weapons/canis", 5),
            ("weapons/mk7", 6),
            ("weapons/huntx", 4),
            ("weapons/shaft", 2),
            ("weapons/threadcutter", 2),
            ("weapons/thunderstorm", 1),
            ("weapons/jukebox", 3),
            ("weapons/xrc", 3),
        ] {
            let one = Shape::load(folder).unwrap();
            let mut gun = Gun::new(folder);
            // The others have models of their own.
            gun.fitted
                .retain(|place, _| one.pieces.iter().any(|piece| piece.name == *place));
            assert_eq!(gun.fitted.len(), own);
            let again = Shape::of_gun(&gun).unwrap();
            assert_eq!(again.whole(), one.whole(), "{folder}");
            assert_eq!(again.points, one.points, "{folder}");
            // Without them it is less, but moves in the same pieces.
            let bare = Shape::of_gun(&Gun::bare(folder)).unwrap();
            let names = |shape: &Shape| shape.pieces.iter().map(|p| p.name.clone()).collect();
            let (all, left): (Vec<_>, Vec<_>) = (names(&one), names(&bare));
            assert_eq!(all, left);
            assert!(bare.size[2] < one.size[2], "{folder}: {:?}", bare.size);
            for (place, part) in &gun.fitted {
                let part = load(part).unwrap();
                let piece = one.pieces.iter().find(|piece| piece.name == *place);
                assert_eq!(part, piece.unwrap().model, "{place} of {folder}");
            }
        }
    }

    /// It is on the barrel's gas block, or on a rail that goes further.
    #[test]
    fn a_front_sight_stands_as_far_ahead_as_it_can() {
        let stands_on = |gun: Gun| {
            let shape = Shape::of_gun(&gun).unwrap();
            let front = |piece: &&Piece| piece.name.ends_with("/front");
            let front = shape.pieces.iter().find(front)?;
            Some(shape.pieces[front.parent.unwrap()].name.clone())
        };
        let mk4 = Gun::new("weapons/mk4");
        assert_eq!(stands_on(mk4.clone()).unwrap(), "barrel");
        let long = mk4.clone().with("handguard", "items/giselle_handguard");
        assert_eq!(stands_on(long).unwrap(), "handguard");
        // This one has a low gas block.
        let low = mk4.clone().with("barrel", "items/giselle_barrel");
        assert_eq!(stands_on(low).unwrap(), "handguard");
        assert!(stands_on(mk4.with("sight", "items/red_dot")).is_none());
        let mut bare = Gun::bare("weapons/mk4");
        bare.fitted.insert("sight".into(), "items/mk4_irons");
        assert_eq!(stands_on(bare).unwrap(), "body", "where its rail ends");
    }

    #[test]
    fn a_rail_does_not_lift_the_gun_s_own_sight() {
        let bernard = Gun::new("weapons/bernard");
        let railed = bernard.clone().with("rail", "items/aimless_rail");
        let at = |gun: &Gun| {
            let shape = Shape::of_gun(gun).unwrap();
            let [body, sight] = ["body", "sight"].map(|name| {
                let piece = shape.pieces.iter().find(|piece| piece.name == name);
                piece.unwrap().at
            });
            [0, 1, 2].map(|i| sight[i] - body[i])
        };
        assert_eq!(at(&bernard), at(&railed));
        assert_ne!(at(&bernard), at(&railed.with("sight", "items/red_dot")));
    }

    #[test]
    fn parts_take_the_places_of_the_gun_s_own() {
        let mut plain = Gun::new("weapons/smg9");
        plain.fitted.remove("sight");
        let long = plain
            .clone()
            .with("handguard", "items/long_shroud")
            .with("barrel", "items/long_pipe")
            .with("muzzle", "items/hush_can")
            .with("left", "items/shurfire_torch");
        let [plain, long] = [plain, long].map(|gun| Shape::of_gun(&gun).unwrap());
        let length = |shape: &Shape| shape.size[2];
        assert!(length(&long) > length(&plain) + 100, "{:?}", long.size);
        // Two were replaced, and two are more than there were.
        assert_eq!(long.pieces.len(), plain.pieces.len() + 2);
        let pieces = |shape: &Shape| shape.pieces.iter().map(|p| p.name.clone()).collect();
        let (before, after): (Vec<_>, Vec<_>) = (pieces(&plain), pieces(&long));
        assert_eq!(before, after[..before.len()]);
        // The shot leaves the very end of it, and everything is somewhere in it.
        let [_, _, muzzle] = long.point("muzzle").unwrap();
        assert!((0.0..=1.0).contains(&muzzle), "{muzzle}");
        for piece in &long.pieces {
            for i in 0..3 {
                let end = piece.at[i] + piece.model.size()[i];
                assert!(piece.at[i] >= 0 && end <= long.size[i], "{}", piece.name);
            }
        }
        // The grip is where it was, seen from the back of the gun.
        let from_back = |shape: &Shape| length(shape) as f32 - shape.point("grip").unwrap()[2];
        assert_eq!(from_back(&long), from_back(&plain));
        let torch = long.pieces.last().unwrap();
        let on = torch.parent.map(|parent| long.pieces[parent].name.as_str());
        assert!(["items/shurfire_torch", "items/hush_can"].contains(&torch.name.as_str()));
        assert!(matches!(on, Some("handguard" | "barrel")), "{on:?}");
    }
}
