use anyhow::{Context, Result, ensure};
use backup_sim::health;
use serde::Deserialize;
use serde_json::Value;

use super::file;
use crate::config::paths;

/// `items/<id>/item.json`. Things that are fitted to guns, and armour.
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
    /// If it protects whoever wears it.
    pub armour: Option<Armour>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Armour {
    pub limb: Limb,
    /// In percent.
    pub stops: u8,
    /// How much damage it can stop until it is broken.
    pub holds: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Limb {
    Head,
    Torso,
    Arms,
    Legs,
}

impl Limb {
    pub fn rules(self) -> health::Limb {
        match self {
            Self::Head => health::Limb::Head,
            Self::Torso => health::Limb::Torso,
            Self::Arms => health::Limb::Arms,
            Self::Legs => health::Limb::Legs,
        }
    }
}

/// What the rules have to know about everything that somebody wears. Two on one limb do not
/// add up: the last one counts.
pub fn armour<'a>(items: impl IntoIterator<Item = &'a Item>) -> [health::Armour; 4] {
    let mut all = [health::Armour::default(); 4];
    for worn in items.into_iter().filter_map(|item| item.armour) {
        let Armour { limb, stops, holds } = worn;
        all[limb.rules() as usize] = health::Armour { stops, holds };
    }
    all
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
        let stops = item.armour.map_or(0, |armour| armour.stops);
        ensure!(stops <= 100, "{shown}: armour.stops is over 100");
        file::beside(&path, &item.model).with_context(|| format!("{shown}: model"))?;
        Ok(item)
    }

    /// The folder of an id such as `core:red_dot`.
    pub fn folder(id: &str) -> Result<String> {
        Ok(format!("items/{}", super::name(id)?))
    }
}
