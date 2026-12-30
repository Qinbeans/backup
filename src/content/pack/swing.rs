//! What is only swung with both hands, such as a hammer. It is carried and worn like a gun, and its file is
//! that of a weapon without all that is about shots.

use anyhow::{Result, ensure};
use backup_sim::player::{self, Weapon};
use serde::Deserialize;
use serde_json::{Map, Value, json};

use super::weapon::steps;

/// How it is swung.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Swing {
    /// What a blow takes in all. It lands halfway.
    pub takes_ms: u32,
    /// How far from the eye it reaches, in metres.
    pub reach: f32,
    /// What it does to a torso.
    pub damage: u16,
    /// How hard it pushes whoever is hit. An npc says in `flinches` and `staggers` what that takes.
    pub pushes: u16,
    /// The breath it takes. Whoever is rested has 5400.
    pub breath: u16,
    /// Taking it out, until it can be used, and putting it away.
    draw_ms: u32,
    stow_ms: u32,
}

/// The file of a weapon, with what one that is only swung leaves out.
pub(super) fn filled(mut own: Map<String, Value>) -> Result<Map<String, Value>> {
    if !own.contains_key("swing") {
        return Ok(own);
    }
    let Value::Object(without) = json!({
        "calibre": "",
        "muzzle": {"round": "", "speed": 0},
        "selector": ["safe"],
        "fire": {"rounds_per_minute": 1},
        "recoil": {"up": 0, "side": 0, "recover_ms": 1, "jump": 0, "push": 0},
        "spread": {"hip": 0, "aimed": 0},
        "reload": [],
        "check_ms": 1,
        "handling": {"held": [0, 0, 0], "eye": 1, "raise_ms": 1, "draw_ms": 1, "stow_ms": 1}
    }) else {
        return Ok(own);
    };
    for (name, value) in without {
        let before = own.insert(name.clone(), value);
        ensure!(before.is_none(), "{name}: it is only swung");
    }
    Ok(own)
}

impl Swing {
    pub(super) fn check(&self) -> Result<()> {
        let reach = self.reach;
        ensure!(
            (0.5..=4.0).contains(&reach),
            "swing.reach is {reach}, and has to be from 0.5 to 4"
        );
        for (field, ms) in [
            ("takes_ms", self.takes_ms),
            ("draw_ms", self.draw_ms),
            ("stow_ms", self.stow_ms),
        ] {
            ensure!(
                (100..=10_000).contains(&ms),
                "swing.{field} is {ms}, and has to be from 100 to 10000"
            );
        }
        Ok(())
    }

    /// What the rules have to know.
    pub(super) fn rules(&self) -> Weapon {
        let swing = player::Swing {
            takes: steps(self.takes_ms),
            reach: (self.reach * 100.0).round() as u16,
            damage: self.damage,
            pushes: self.pushes,
            breath: self.breath,
        };
        Weapon::to_swing(swing, steps(self.draw_ms), steps(self.stow_ms))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_swung_says_nothing_of_shots() {
        let of = |more: Value| {
            let Value::Object(mut own) = json!({"swing": {}}) else {
                unreachable!()
            };
            own.extend(more.as_object().unwrap().clone());
            filled(own)
        };
        assert!(
            of(json!({"name": "Hammer"}))
                .unwrap()
                .contains_key("muzzle")
        );
        assert!(of(json!({"selector": ["semi"]})).is_err());
        let gun = Map::from_iter([("name".to_owned(), json!("Gun"))]);
        assert_eq!(filled(gun.clone()).unwrap(), gun, "a gun has to say it all");
    }
}
