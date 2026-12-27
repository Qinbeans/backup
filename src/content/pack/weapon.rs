use std::ops::RangeInclusive;

use anyhow::{Context, Result, ensure};
use backup_sim::STEP_RATE;
use backup_sim::player::{self, Action, Recoil, Reload};
use backup_sim::utils::angle::Turn;
use serde::Deserialize;
use serde_json::Value;

use super::{Magazine, file};
use crate::config::paths;

/// `weapons/<id>/weapon.json`
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Weapon {
    #[serde(rename = "_")]
    _comment: Option<Value>,
    #[serde(rename = "$schema")]
    _schema: Option<String>,
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub tags: Vec<String>,
    /// Beside this file.
    pub model: String,
    pub calibre: String,
    /// The full ids of those that fit.
    pub magazines: Vec<String>,
    fire: Fire,
    recoil: Kick,
    spread: Spread,
    reload: Vec<Stage>,
    check_ms: u32,
    pub handling: Handling,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Fire {
    modes: Vec<Mode>,
    rounds_per_minute: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Mode {
    /// One shot for each pull of the trigger.
    Single,
}

/// In degrees.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Kick {
    up: f32,
    side: f32,
    recover_ms: u32,
}

/// How far off a shot can be, in degrees.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Spread {
    hip: f32,
    aimed: f32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Stage {
    stage: StageName,
    ms: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
enum StageName {
    MagazineOut,
    MagazineIn,
    SlideForward,
}

/// How a gun is held. Lengths are in metres and seen from the eye: to the right, up, and
/// back.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Handling {
    /// Where its grip is while it is not aimed.
    pub held: [f32; 3],
    /// From the eye to the gun's `aim` point while it is. Nearer makes the rear sight larger.
    pub eye: f32,
    /// From the one to the other.
    pub raise_ms: u32,
}

impl Handling {
    pub fn aim_steps(&self) -> u16 {
        steps(self.raise_ms)
    }
}

/// The nearest number of the rules' steps, but at least one.
fn steps(ms: u32) -> u16 {
    let steps = (ms * STEP_RATE + 500) / 1000;
    steps.clamp(1, u32::from(u16::MAX)) as u16
}

/// In the steps that the rules count angles in.
fn angle(degrees: f32) -> u16 {
    Turn::from_degrees(degrees).0
}

impl Weapon {
    /// From its folder in the core pack. None if it has no such file yet.
    pub fn load(folder: &str) -> Result<Option<Self>> {
        let path = paths::core_pack()?.join(folder).join("weapon.json");
        if !path.is_file() {
            return Ok(None);
        }
        let weapon: Self = file::json(&path)?;
        weapon
            .check(folder)
            .and_then(|()| file::beside(&path, &weapon.model).context("model"))
            .with_context(|| format!("{} is broken", path.display()))?;
        Ok(Some(weapon))
    }

    fn check(&self, folder: &str) -> Result<()> {
        let within = |field: &str, value: f32, range: RangeInclusive<f32>| {
            let (low, high) = (range.start(), range.end());
            ensure!(
                range.contains(&value),
                "{field} is {value}, and has to be from {low} to {high}"
            );
            Ok(())
        };
        ensure!(
            folder.rsplit('/').next() == Some(&self.id),
            "id is not the folder's name"
        );
        ensure!(self.fire.modes == [Mode::Single], "fire.modes needs one");
        let rate = self.fire.rounds_per_minute as f32;
        within("fire.rounds_per_minute", rate, 1.0..=3600.0)?;
        within("recoil.up", self.recoil.up, 0.0..=30.0)?;
        within("recoil.side", self.recoil.side, 0.0..=30.0)?;
        within("spread.hip", self.spread.hip, 0.0..=30.0)?;
        within("spread.aimed", self.spread.aimed, 0.0..=30.0)?;
        let stages: Vec<_> = self.reload.iter().map(|stage| stage.stage).collect();
        use StageName::{MagazineIn, MagazineOut, SlideForward};
        ensure!(
            stages == [MagazineOut, MagazineIn, SlideForward],
            "reload has to be magazine_out, magazine_in and slide_forward"
        );
        let stages = self.reload.iter().map(|stage| ("reload.ms", stage.ms));
        for (field, ms) in stages.chain([
            ("recoil.recover_ms", self.recoil.recover_ms),
            ("check_ms", self.check_ms),
            ("handling.raise_ms", self.handling.raise_ms),
        ]) {
            within(field, ms as f32, 1.0..=60_000.0)?;
        }
        for length in self.handling.held {
            within("handling.held", length, -2.0..=2.0)?;
        }
        within("handling.eye", self.handling.eye, 0.01..=2.0)
    }

    /// What the rules have to know.
    pub fn rules(&self) -> Result<player::Weapon> {
        let magazine = self.magazines.first().context("magazines is empty")?;
        let magazine = Magazine::load(magazine)?;
        ensure!(
            magazine.calibre == self.calibre,
            "{} and {} have different calibres",
            self.id,
            magazine.id
        );
        let [out, back_in, forward] = [0, 1, 2].map(|stage| steps(self.reload[stage].ms));
        Ok(player::Weapon {
            aim_steps: self.handling.aim_steps(),
            action: Some(Action {
                magazine: magazine.rules(),
                between_shots: steps(60_000 / self.fire.rounds_per_minute),
                recoil: Recoil {
                    up: angle(self.recoil.up),
                    side: angle(self.recoil.side),
                    recover: steps(self.recoil.recover_ms),
                },
                spread: [angle(self.spread.hip), angle(self.spread.aimed)],
                reload: Reload {
                    magazine_out: out,
                    magazine_in: back_in,
                    slide_forward: forward,
                    check: steps(self.check_ms),
                },
            }),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_g9_as_the_rules_see_it() {
        let g9 = Weapon::load("weapons/g9").unwrap().unwrap();
        let rules = g9.rules().unwrap();
        let action = rules.action.unwrap();
        assert_eq!((rules.aim_steps, action.between_shots), (12, 9));
        assert_eq!(action.magazine.holds, 15);
        assert_eq!(action.reload.magazine_out, 30);
        assert!(Weapon::load("weapons/smg9").unwrap().is_none());
    }

    #[test]
    fn mistakes_are_named() {
        let path = paths::core_pack().unwrap();
        let good = std::fs::read_to_string(path.join("weapons/g9/weapon.json")).unwrap();
        let error = |from: &str, to: &str| {
            assert!(good.contains(from), "{from}");
            let read = serde_json::from_str::<Weapon>(&good.replace(from, to));
            match read {
                Ok(weapon) => weapon.check("weapons/g9").unwrap_err().to_string(),
                Err(error) => error.to_string(),
            }
        };
        for (from, to, named) in [
            ("\"up\": 1.4", "\"up\": -1.4", "recoil.up"),
            ("\"up\": 1.4", "\"upp\": 1.4", "upp"),
            ("400", "0", "rounds_per_minute"),
            ("\"ms\": 700", "\"ms\": 0", "reload.ms"),
            ("magazine_in", "magazine_inn", "magazine_inn"),
            ("\"id\": \"g9\"", "\"id\": \"gun\"", "id"),
        ] {
            let error = error(from, to);
            assert!(error.contains(named), "{to}: {error}");
        }
    }
}
