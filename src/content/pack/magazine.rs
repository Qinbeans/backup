use anyhow::{Context, Result, ensure};
use backup_sim::player;
use serde::Deserialize;
use serde_json::Value;

use super::file;
use crate::config::paths;

/// `magazines/<id>/magazine.json`
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Magazine {
    #[serde(rename = "_")]
    _comment: Option<Value>,
    pub id: String,
    pub name: String,
    pub calibre: String,
    /// How many rounds.
    pub holds: u8,
}

impl Magazine {
    /// By its full id, such as `core:g9_magazine`.
    pub fn load(id: &str) -> Result<Self> {
        let name = id.strip_prefix("core:");
        let name = name.with_context(|| format!("{id} is not from the core pack"))?;
        let plain = |c: char| c.is_ascii_alphanumeric() || c == '_';
        ensure!(name.chars().all(plain), "{id:?} is no id");
        let folder = paths::core_pack()?.join("magazines").join(name);
        let path = folder.join("magazine.json");
        let magazine: Self = file::json(&path)?;
        let shown = path.display();
        ensure!(magazine.id == name, "{shown}: id is not the folder's name");
        ensure!(magazine.holds > 0, "{shown}: holds has to be more than 0");
        Ok(magazine)
    }

    /// A full one, as the rules know it.
    pub fn rules(&self) -> player::Magazine {
        player::Magazine {
            // Only the G9 has one so far.
            kind: 0,
            holds: self.holds,
            rounds: self.holds,
        }
    }
}
