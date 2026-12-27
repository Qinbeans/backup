//! Models from the core pack: one piece with its named points, or a rig of several, with the
//! clips that they move in.

mod clip;
mod rig;

use std::collections::BTreeMap;
use std::path::PathBuf;

use anyhow::{Context, Result, bail, ensure};
use backup_sim::level::Cell;
use backup_sim::utils::vec3::Vec3;
use serde::Deserialize;

use super::kit::Gun;
use super::pack::file;
use crate::config::paths;
use crate::render::voxel::Model;
pub use clip::{Clip, Placed};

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
}

impl Shape {
    /// From the folder of that name in the core pack.
    pub fn load(folder: &str) -> Result<Self> {
        let rig = path(folder, "rig.json")?;
        if rig.is_file() {
            return rig::read(&rig);
        }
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
        Ok(Self {
            size: model.size(),
            points: points.collect(),
            clips: BTreeMap::new(),
            pieces: vec![Piece {
                name: "whole".into(),
                model,
                at: [0; 3],
                parent: None,
                joint: Vec3::ZERO,
            }],
        })
    }

    pub fn point(&self, name: &str) -> Option<[f32; 3]> {
        self.points.get(name).map(|(_, at)| *at)
    }

    /// The number of the piece that a point is on.
    pub fn piece_with(&self, point: &str) -> Option<usize> {
        self.points.get(point).map(|(piece, _)| *piece)
    }

    /// Whether it has any clips to move in.
    pub fn is_animated(&self) -> bool {
        !self.clips.is_empty()
    }

    pub fn clip(&self, name: &str) -> Result<&Clip> {
        self.clips
            .get(name)
            .with_context(|| format!("there is no clip {name}"))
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

    /// All of it as one model, at rest.
    pub fn whole(&self) -> Model {
        Model::together(self.size, self.pieces.iter().map(|p| (&p.model, p.at)))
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

/// A gun for looking at, with what is on it.
pub fn with_fitted(gun: &Gun) -> Result<Model> {
    let shape = Shape::load(gun.folder)?;
    let whole = shape.whole();
    let mut all = vec![(whole, [0; 3])];
    for (place, folder) in &gun.fitted {
        let own = Shape::load(folder)?;
        let (Some(spot), Some(foot)) = (shape.point(place), own.point(place)) else {
            bail!("{folder} cannot be at {place} of {}", gun.folder);
        };
        let low = std::array::from_fn(|i| (spot[i] - foot[i]).round() as i32);
        all.push((own.whole(), low));
    }
    // What sticks out needs room too.
    let first: Cell = std::array::from_fn(|i| all.iter().map(|(_, low)| low[i]).min().unwrap_or(0));
    let size = std::array::from_fn(|i| {
        let ends = all.iter().map(|(model, low)| low[i] + model.size()[i]);
        ends.max().unwrap_or(0) - first[i]
    });
    let moved = |low: Cell| std::array::from_fn(|i| low[i] - first[i]);
    Ok(Model::together(
        size,
        all.iter().map(|(model, low)| (model, moved(*low))),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_muzzle_is_at_the_front() {
        let smg9 = Shape::load("weapons/smg9").unwrap();
        assert_eq!(smg9.point("muzzle").unwrap()[2], 0.0);
        assert!(smg9.is_animated());
        assert!(smg9.point("handle").is_none());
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
            ("sight", [7, 16, 50]),
        ] {
            let expected = [x, z, 79 - y].map(|n| n as f32);
            assert_eq!(g9.point(name), Some(expected), "{name}");
        }
        let slide = g9.piece_with("sight").unwrap();
        assert_eq!(g9.pieces[slide].name, "slide");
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

    #[test]
    fn a_sight_is_seen_on_top_of_its_gun() {
        let plain = Gun::plain("weapons/g9");
        let with = plain.clone().with("sight", "items/red_dot");
        let [plain, with] = [plain, with].map(|gun| with_fitted(&gun).unwrap().size());
        let dot = load("items/red_dot").unwrap().size();
        assert!(
            with[1] > plain[1] && with[1] <= plain[1] + dot[1],
            "{with:?}"
        );
        assert_eq!(with[2], plain[2], "but not longer");
        assert!(with_fitted(&Gun::plain("weapons/g9").with("side", "items/red_dot")).is_err());
    }
}
