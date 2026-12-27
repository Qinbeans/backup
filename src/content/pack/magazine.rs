use anyhow::{Result, ensure};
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
    /// What it is filled with, where that is not called like the calibre.
    ammo: Option<String>,
    /// How many rounds.
    pub holds: u8,
}

impl Magazine {
    /// By its full id, such as `core:g9_magazine`.
    pub fn load(id: &str) -> Result<Self> {
        let name = super::name(id)?;
        let folder = paths::core_pack()?.join("magazines").join(name);
        let path = folder.join("magazine.json");
        let magazine: Self = file::json(&path)?;
        let shown = path.display();
        ensure!(magazine.id == name, "{shown}: id is not the folder's name");
        ensure!(magazine.holds > 0, "{shown}: holds has to be more than 0");
        Ok(magazine)
    }

    /// The id of what is in it.
    pub fn ammo(&self) -> &str {
        self.ammo.as_deref().unwrap_or(&self.calibre)
    }

    /// A full one, as the rules know it.
    pub fn rules(&self) -> Result<player::Magazine> {
        Ok(player::Magazine {
            kind: super::number("magazines", &format!("core:{}", self.id))?,
            holds: self.holds,
            rounds: self.holds,
        })
    }
}
