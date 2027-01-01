//! Rigs from the voxel editor: `NAME.rig.json`, with the parts in a `.vox` beside it.

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{Context, Result, ensure};
use backup_sim::utils::vec3::Vec3;
use serde::Deserialize;

use super::{Clip, Piece, Shape};
use crate::content::pack::file;
use crate::render::voxel::Model;

/// Only what is used. Places are in the editor's cells: x to the right, y ahead, z up.
#[derive(Deserialize)]
struct Rig {
    parts: Vec<Part>,
    #[serde(default)]
    clips: BTreeMap<String, Clip>,
}

#[derive(Deserialize)]
struct Part {
    name: String,
    /// `file.vox#1` is the second model in it.
    model: String,
    joint: [f32; 3],
    /// Where the joint is in the cells of the parent.
    attach: [f32; 3],
    parent: Option<String>,
    #[serde(default)]
    points: BTreeMap<String, [f32; 3]>,
}

pub fn read(path: &Path) -> Result<Shape> {
    let rig: Rig = file::json(path)?;
    shape(rig, path).with_context(|| format!("{} is broken", path.display()))
}

fn shape(rig: Rig, path: &Path) -> Result<Shape> {
    let mut files: BTreeMap<&str, Vec<Model>> = BTreeMap::new();
    // Where the cells of each part begin, in those of the whole. Parents come first.
    let mut lows: BTreeMap<&str, [i32; 3]> = BTreeMap::new();
    let mut parts = Vec::new();
    for part in &rig.parts {
        let Part {
            name,
            model,
            joint,
            attach,
            parent,
            ..
        } = part;
        let start = match parent {
            Some(parent) => *lows
                .get(parent.as_str())
                .with_context(|| format!("{name} is on {parent}, which does not come before"))?,
            None => [0; 3],
        };
        let mut low = start;
        for i in 0..3 {
            let away = attach[i] - joint[i];
            ensure!(away.fract() == 0.0, "{name} lies between two cells");
            low[i] += away as i32;
        }
        ensure!(lows.insert(name, low).is_none(), "{name} is there twice");

        let (file, number) = model.split_once('#').unwrap_or((model, "0"));
        let number: usize = number
            .parse()
            .with_context(|| format!("{model} is not a model"))?;
        if !files.contains_key(file) {
            let path = file::beside(path, file)?;
            let models = Model::read(&file::bytes(&path)?);
            files.insert(file, models.with_context(|| file.to_owned())?);
        }
        let model = files[file]
            .get(number)
            .with_context(|| format!("there is no {model}"))?;
        parts.push((part, low, model.clone()));
    }

    // The editor's cells end where the last part does.
    ensure!(!parts.is_empty(), "there are no parts");
    let size = |model: &Model| {
        let [wide, high, long] = model.size();
        [wide, long, high]
    };
    let first: [i32; 3] =
        std::array::from_fn(|i| parts.iter().map(|(_, low, _)| low[i]).min().unwrap_or(0));
    let end: [i32; 3] = std::array::from_fn(|i| {
        let ends = parts.iter().map(|(_, low, model)| low[i] + size(model)[i]);
        ends.max().unwrap_or(0)
    });
    let [wide, long, high] = std::array::from_fn(|i| end[i] - first[i]);

    let (mut pieces, mut points) = (Vec::new(), BTreeMap::new());
    let mut numbers = BTreeMap::new();
    for (part, low, model) in parts {
        let [x, y, z] = std::array::from_fn(|i| low[i] - first[i]);
        for (name, [px, py, pz]) in &part.points {
            let at = [x as f32 + px, z as f32 + pz, long as f32 - (y as f32 + py)];
            points.insert(name.clone(), (pieces.len(), at));
        }
        let [jx, jy, jz] = part.joint;
        let parent = part.parent.as_deref();
        pieces.push(Piece {
            place: None,
            name: part.name.clone(),
            parent: parent.and_then(|parent| numbers.get(parent).copied()),
            joint: Vec3::new(x as f32 + jx, z as f32 + jz, long as f32 - (y as f32 + jy)),
            at: [x, z, long - y - model.size()[2]],
            model,
        });
        numbers.insert(part.name.as_str(), pieces.len() - 1);
    }
    for (name, clip) in &rig.clips {
        clip.check(&numbers)
            .with_context(|| format!("the clip {name}"))?;
    }
    Ok(Shape {
        size: [wide, high, long],
        pieces,
        points,
        clips: rig.clips.clone(),
        rails: Vec::new(),
        holes: BTreeMap::new(),
        second: None,
    })
}
