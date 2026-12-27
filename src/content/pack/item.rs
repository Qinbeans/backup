use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::Value;

use super::file;
use crate::config::paths;

/// `items/<id>/item.json`. So far only things that are fitted to guns.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Item {
    #[serde(rename = "_")]
    _comment: Option<Value>,
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub tags: Vec<String>,
    /// Beside this file. Its point with the name of a place on a gun goes there, and if it
    /// has an `aim` point too, that is where one looks from then on.
    pub model: String,
    /// It is a sight whose glass shows a light where the gun points.
    #[serde(default)]
    pub dot: bool,
    #[serde(default)]
    pub changes: Changes,
}

/// What it multiplies on its gun.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Changes {
    /// How long it takes to load a shell.
    pub shell_ms: f32,
}

impl Default for Changes {
    fn default() -> Self {
        Self { shell_ms: 1.0 }
    }
}

impl Item {
    /// From its folder in the core pack, such as `items/red_dot`.
    pub fn load(folder: &str) -> Result<Self> {
        let path = paths::core_pack()?.join(folder).join("item.json");
        let item: Self = file::json(&path)?;
        let shown = path.display();
        let is_named = folder.rsplit('/').next() == Some(&item.id);
        ensure!(is_named, "{shown}: id is not the folder's name");
        let by = item.changes.shell_ms;
        ensure!(
            (0.1..=10.0).contains(&by),
            "{shown}: changes.shell_ms is {by}, and has to be from 0.1 to 10"
        );
        file::beside(&path, &item.model).with_context(|| format!("{shown}: model"))?;
        Ok(item)
    }

    /// The folder of an id such as `core:red_dot`.
    pub fn folder(id: &str) -> Result<String> {
        Ok(format!("items/{}", super::name(id)?))
    }
}
