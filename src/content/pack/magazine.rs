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
    /// What is said about it to whoever looks closer.
    #[serde(default)]
    pub description: String,
    /// What a new one costs, without rounds.
    pub price: u32,
    #[serde(default)]
    pub tags: Vec<String>,
    /// Those of the rounds that go into it, though only one kind at a time.
    pub calibres: Vec<String>,
    /// How many rounds.
    pub holds: u8,
    /// The weapon that it is a part of, such as `core:g9`. It looks like the one in that, unless
    /// it has a model of its own beside this file.
    pub part_of: String,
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
        let has_any = !magazine.calibres.is_empty();
        ensure!(has_any, "{shown}: calibres has to name at least one");
        ensure!(magazine.holds > 0, "{shown}: holds has to be more than 0");
        Ok(magazine)
    }

    /// A full one with rounds of this id, as the rules know it.
    pub fn rules(&self, round: &str) -> Result<player::Magazine> {
        Ok(player::Magazine {
            kind: super::number("magazines", &format!("core:{}", self.id))?,
            holds: self.holds,
            rounds: self.holds,
            round: super::number("ammo", round)?,
            id: None,
        })
    }
}
