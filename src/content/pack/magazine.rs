use anyhow::{Context, Result, ensure};
use backup_sim::player::{self, MOST, Mixed};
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
    /// The weapon that it is a part of, such as `core:g9`. It goes into every gun that takes the
    /// first of that one's magazines. Without a model of its own, it looks like the one in it.
    pub part_of: String,
    #[serde(default)]
    pub changes: Handled,
}

/// What handling a gun with it takes, as a part of what the gun says: 1.2 is a fifth longer.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Handled {
    /// Taking it out, and putting it in.
    pub magazine_ms: f32,
    /// Raising the gun to the eye with it in.
    pub raise_ms: f32,
}

impl Default for Handled {
    fn default() -> Self {
        Self {
            magazine_ms: 1.0,
            raise_ms: 1.0,
        }
    }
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
        ensure!(
            usize::from(magazine.holds) <= MOST,
            "{shown}: holds is over {MOST}"
        );
        let Handled {
            magazine_ms,
            raise_ms,
        } = magazine.changes;
        let is_sane = [magazine_ms, raise_ms]
            .iter()
            .all(|by| (0.5..=2.5).contains(by));
        ensure!(is_sane, "{shown}: changes have to be from 0.5 to 2.5");
        Ok(magazine)
    }

    /// Of all those that go into the same guns, the one that these come with: the first of the gun
    /// that it is a part of.
    pub fn family(&self) -> Result<String> {
        let gun = super::name(&self.part_of)?;
        let gun = super::Weapon::load(&format!("weapons/{gun}"))?;
        let first = gun.magazines.first().cloned();
        first.with_context(|| format!("{} takes no magazines", self.part_of))
    }

    /// A full one with rounds of this id, as the rules know it.
    pub fn rules(&self, round: &str) -> Result<player::Magazine> {
        Ok(player::Magazine {
            kind: super::number("magazines", &self.family()?)?,
            holds: self.holds,
            rounds: self.holds,
            round: super::number("ammo", round)?,
            mixed: Mixed::NONE,
            change: percent(self.changes.magazine_ms),
            raise: percent(self.changes.raise_ms),
            id: None,
        })
    }
}

fn percent(by: f32) -> u8 {
    (by * 100.0).round() as u8
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    /// The rules, recordings and whoever reads them tell magazines apart by nothing else, so the same
    /// two numbers would turn one into the other.
    #[test]
    fn no_two_of_a_family_hold_as_many() {
        let folder = paths::core_pack().unwrap().join("magazines");
        let mut known: BTreeMap<_, String> = BTreeMap::new();
        for entry in std::fs::read_dir(folder).unwrap() {
            let name = entry.unwrap().file_name().into_string().unwrap();
            let magazine = Magazine::load(&format!("core:{name}")).unwrap();
            let is = (magazine.family().unwrap(), magazine.holds);
            if let Some(other) = known.insert(is, name.clone()) {
                panic!("{name} and {other} are the same to the rules");
            }
        }
        assert!(known.len() > 30);
    }

    /// Each comes with its own, and the magazines of all three go into any of them.
    #[test]
    fn the_mk7_the_jukebox_and_the_xrc_share_all_their_magazines() {
        let guns = ["mk7", "jukebox", "xrc"].map(|gun| {
            let magazines = super::super::Weapon::load(&format!("weapons/{gun}"));
            let mut magazines = magazines.unwrap().magazines;
            assert_eq!(magazines[0], format!("core:{gun}_magazine"));
            magazines.sort();
            magazines
        });
        assert_eq!(guns[0].len(), 6);
        assert!(guns.iter().all(|all| *all == guns[0]));
        let [usual, light, steel] = ["mk7", "jukebox", "xrc"]
            .map(|gun| Magazine::load(&format!("core:{gun}_magazine")).unwrap());
        assert!(light.changes.magazine_ms < usual.changes.magazine_ms);
        assert!(light.holds < usual.holds && usual.holds < steel.holds);
        assert!(
            [&light, &steel]
                .iter()
                .all(|m| m.calibres == usual.calibres)
        );
    }
}
