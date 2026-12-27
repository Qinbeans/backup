use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

use crate::config::paths;
use crate::render::voxel::Model;

/// Named places on a model, in the editor's own cells: x to the right, y ahead, z up.
#[derive(Debug, Deserialize)]
struct Points {
    size: [i32; 3],
    points: BTreeMap<String, [i32; 3]>,
}

/// `packs/core/<folder>/<name>.<kind>`, where `name` is the last part of `folder`.
fn path(folder: &str, kind: &str) -> Result<PathBuf> {
    let name = folder.rsplit('/').next().unwrap_or(folder);
    let folder = paths::core_pack()?.join(folder);
    Ok(folder.join(format!("{name}.{kind}")))
}

pub fn load(folder: &str) -> Result<Model> {
    let path = path(folder, "vox")?;
    let shown = path.display();
    let file = fs::read(&path).with_context(|| format!("could not read {shown}"))?;
    Model::read(&file).with_context(|| format!("{shown} is broken"))
}

/// Where a named point of a model is, in voxels as [`Model`] counts them.
pub fn point(folder: &str, name: &str) -> Result<[f32; 3]> {
    let path = path(folder, "points.json")?;
    let shown = path.display();
    let file = fs::read(&path).with_context(|| format!("could not read {shown}"))?;
    let Points { size, points } =
        serde_json::from_slice(&file).with_context(|| format!("{shown} is broken"))?;
    ensure!(size.iter().all(|n| *n > 0), "{shown} has a size of nothing");
    let [x, y, z] = *points
        .get(name)
        .with_context(|| format!("{shown} has no point {name}"))?;
    Ok([x, z, size[1] - y].map(|n| n as f32))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_muzzle_is_at_the_front() {
        let [_, height, front] = point("weapons/pistol", "muzzle").unwrap();
        assert_eq!((height, front), (46.0, 0.0));
        assert!(point("weapons/pistol", "handle").is_err());
    }
}
