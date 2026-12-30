use std::fs;

use anyhow::{Context, Result, ensure};
use backup_sim::STEP_RATE;
use backup_sim::explosives::Bursting;
use backup_sim::raid::Flight;
use serde::Deserialize;
use serde_json::Value;

use super::{Bursts, file};
use crate::config::paths;

/// `ammo/<id>/ammo.json`
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ammo {
    #[serde(rename = "_")]
    _comment: Option<Value>,
    pub id: String,
    pub name: String,
    /// What is said about it to whoever looks closer.
    #[serde(default)]
    pub description: String,
    /// What a full tile of them costs.
    pub price: u32,
    #[serde(default)]
    pub tags: Vec<String>,
    pub calibre: String,
    /// How many fly out of one.
    pub pellets: u8,
    /// What each of them does to whoever it hits.
    pub damage: u16,
    /// Armour that is rated lower than this is gone through.
    pub penetration: u8,
    /// Metres a second, from a gun that it is the usual round of.
    pub speed: u16,
    /// How many percent of that it loses on its first 100 metres.
    #[serde(default)]
    pub slows: f32,
    /// What it multiplies of its gun's: how far apart the pellets fly, how much it kicks, and
    /// how loud it is.
    pub pattern: f32,
    pub recoil: f32,
    pub loud: f32,
    /// How many lie on one tile.
    pub stack: u16,
    /// If it goes off where it hits: what that does, and after how many metres it begins to.
    pub bursts: Option<Bursts>,
    #[serde(default)]
    pub wakes_m: u16,
    /// If one sees it fly.
    pub tracer: Option<Tracer>,
}

/// A round that glows on its way.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tracer {
    /// From where to where, in metres from the muzzle.
    pub lights: u16,
    pub burns_out: u16,
    pub color: [u8; 3],
}

/// What rounds of each calibre are called, before their kind.
const CALIBRES: [(&str, &str); 12] = [
    ("core:40mm", "40 mm"),
    ("core:35mm", "35 mm"),
    ("core:9mm", "9 mm"),
    ("core:12g", "12 gauge"),
    ("core:5_56", "5.56"),
    ("core:300_blk", "300 BLK"),
    ("core:6_8_spicy", "6.8 Spicy"),
    ("core:7_62", "7.62 NATO"),
    ("core:7_62x39", "7.62x39"),
    ("core:5_45x39", "5.45x39"),
    ("core:9x39", "9x39"),
    ("core:8_6_blk", "8.6 BLK"),
];

/// What a calibre is called.
pub fn calibre_name(calibre: &str) -> &str {
    let known = CALIBRES.iter().find(|(id, _)| *id == calibre);
    known.map_or(calibre, |(_, name)| name)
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
        ensure!(
            (1..=32).contains(&ammo.pellets),
            "{shown}: pellets has to be from 1 to 32"
        );
        ensure!(
            (1..=2000).contains(&ammo.speed),
            "{shown}: speed has to be from 1 to 2000"
        );
        ensure!(
            (0.0..=50.0).contains(&ammo.slows),
            "{shown}: slows is {}, and has to be from 0 to 50",
            ammo.slows
        );
        for (field, by) in [
            ("pattern", ammo.pattern),
            ("recoil", ammo.recoil),
            ("loud", ammo.loud),
        ] {
            ensure!(
                (0.0..=10.0).contains(&by),
                "{shown}: {field} is {by}, and has to be from 0 to 10"
            );
        }
        ensure!(ammo.damage > 0, "{shown}: damage has to be more than 0");
        if let Some(Tracer {
            lights, burns_out, ..
        }) = ammo.tracer
        {
            ensure!(ammo.pellets == 1, "{shown}: a tracer has one bullet");
            ensure!(
                lights < burns_out,
                "{shown}: tracer burns out before it lights"
            );
        }
        if let Some(bursts) = &ammo.bursts {
            bursts.check().with_context(|| shown.to_string())?;
            ensure!(ammo.pellets == 1, "{shown}: what bursts is one round");
            ensure!(
                (1..=100).contains(&ammo.wakes_m),
                "{shown}: wakes_m has to be from 1 to 100"
            );
        }
        ensure!(ammo.stack > 0, "{shown}: stack has to be more than 0");
        Ok(ammo)
    }

    /// What the rules know of how it goes off when it leaves at this speed.
    pub fn bursting(&self, speed: u16) -> Option<Bursting> {
        // To the nearest step.
        let speed = u32::from(speed.max(1));
        let steps = (u32::from(self.wakes_m) * STEP_RATE + speed / 2) / speed;
        self.bursts.map(|bursts| Bursting {
            burst: bursts.rules(),
            wakes: steps as u16,
        })
    }

    /// How it flies when it leaves a muzzle at this speed, in metres a second. The air takes as much
    /// from the square root of that on every metre, however fast it begins.
    pub fn flight(&self, speed: u16) -> Flight {
        let left = (1.0 - self.slows / 100.0).sqrt();
        let each_metre = f32::from(self.speed).sqrt() * (1.0 - left) / 100.0;
        Flight {
            speed,
            slows: (each_metre * 100_000.0).round() as u16,
        }
    }

    /// All tracers, by the numbers of the rounds.
    pub fn tracers() -> Result<Vec<(u8, Self)>> {
        let all = super::names("ammo")?.into_iter().zip(0..);
        let all = all.map(|(name, number)| Ok((number, Self::load(&format!("core:{name}"))?)));
        let all = all.filter(|one: &Result<(u8, Self)>| {
            one.as_ref().map_or(true, |(_, ammo)| ammo.tracer.is_some())
        });
        all.collect()
    }

    /// The full ids of all of a calibre.
    pub fn of_calibre(calibre: &str) -> Result<Vec<String>> {
        let folder = paths::core_pack()?.join("ammo");
        let shown = folder.display();
        let entries = fs::read_dir(&folder).with_context(|| format!("could not read {shown}"))?;
        let mut all = Vec::new();
        for entry in entries {
            let id = format!("core:{}", entry?.file_name().to_string_lossy());
            if Self::load(&id)?.calibre == calibre {
                all.push(id);
            }
        }
        all.sort();
        Ok(all)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What a player reads is never an id.
    #[test]
    fn every_calibre_has_a_name() {
        for entry in fs::read_dir(paths::core_pack().unwrap().join("ammo")).unwrap() {
            let id = format!("core:{}", entry.unwrap().file_name().to_string_lossy());
            let calibre = Ammo::load(&id).unwrap().calibre;
            assert!(!calibre_name(&calibre).contains(':'), "{calibre} has none");
        }
    }

    /// Those of pistols and shotguns are not used from so far away.
    #[test]
    fn the_air_slows_every_round_of_a_rifle() {
        for entry in fs::read_dir(paths::core_pack().unwrap().join("ammo")).unwrap() {
            let id = format!("core:{}", entry.unwrap().file_name().to_string_lossy());
            let ammo = Ammo::load(&id).unwrap();
            let others = ["core:9mm", "core:12g", "core:40mm", "core:35mm"];
            let is_for_rifles = !others.contains(&ammo.calibre.as_str());
            assert_eq!(ammo.slows > 0.0, is_for_rifles, "{id}");
        }
    }
}
