use anyhow::{Result, ensure};
use serde::Deserialize;
use serde_json::Value;

use super::file;
use crate::config::paths;

/// `ammo/<id>/ammo.json`
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ammo {
    #[serde(rename = "_")]
    _comment: Option<Value>,
    pub id: String,
    pub name: String,
    pub calibre: String,
    /// How many fly out of one.
    pub pellets: u8,
    /// What each of them does to whoever it hits.
    pub damage: u16,
    /// How many lie on one tile.
    pub stack: u16,
}

impl Ammo {
    /// By its full id, such as `core:00_buck`.
    pub fn load(id: &str) -> Result<Self> {
        let name = super::name(id)?;
        let path = paths::core_pack()?.join("ammo").join(name);
        let path = path.join("ammo.json");
        let ammo: Self = file::json(&path)?;
        let shown = path.display();
        ensure!(ammo.id == name, "{shown}: id is not the folder's name");
        ensure!(ammo.pellets > 0, "{shown}: pellets has to be more than 0");
        ensure!(ammo.damage > 0, "{shown}: damage has to be more than 0");
        ensure!(ammo.stack > 0, "{shown}: stack has to be more than 0");
        Ok(ammo)
    }
}
