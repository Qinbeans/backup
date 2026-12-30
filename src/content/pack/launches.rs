//! How an enemy fires a launcher.

use anyhow::{Context, Result, ensure};
use backup_sim::STEP_RATE;
use backup_sim::enemies::Launches;
use backup_sim::player::Weapon;
use serde::Deserialize;

use crate::content::placeholders;

/// `launches` in an npc's file. The launcher is the gun in its hand, or what hangs under that. It is
/// raised and heard for `wind_up_ms` before each shot, and the shot goes where somebody was then.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Launching {
    /// The full id of the rounds. It has as many as its inventory says.
    pub round: String,
    /// Whether it needs to see somebody and fires straight at them. If not, it fires in an arc, also at
    /// where it saw them last.
    #[serde(default)]
    flat: bool,
    /// How near and how far off somebody is whom it fires at, in metres.
    from: f32,
    to: f32,
    wind_up_ms: u32,
    /// How long it waits after each shot.
    every_ms: u32,
    /// Whether it gets away from whoever is nearer than `from`. If not, it does what `attack` says.
    #[serde(default)]
    backs_off: bool,
}

impl Launching {
    pub fn check(&self) -> Result<()> {
        let (from, to) = (self.from, self.to);
        ensure!(
            3.0 < from && from < to && to <= 300.0,
            "from {from} to {to}"
        );
        ensure!((800..=10_000).contains(&self.wind_up_ms), "wind_up_ms");
        ensure!((1000..=60_000).contains(&self.every_ms), "every_ms");
        Ok(())
    }

    /// `guns` are what it has in its hand, and what is under that. `carries` is how many rounds it has.
    pub fn rules(&self, guns: [Option<Weapon>; 2], carries: u16) -> Result<Launches> {
        let steps = |ms: u32| (ms * STEP_RATE).div_ceil(1000) as u16;
        let kind = placeholders::round(placeholders::kind(&self.round)?)?;
        let mut guns = guns.into_iter().flatten();
        let gun = guns.find(|gun| gun.fires(kind));
        let gun = gun.with_context(|| format!("it has nothing that fires {}", self.round))?;
        let round = gun.round(kind);
        let bursts = round.bursts;
        let bursts = bursts.with_context(|| format!("{} does not go off", self.round))?;
        let arms = f32::from(bursts.wakes) * f32::from(round.speed) / STEP_RATE as f32;
        ensure!(self.from >= arms, "from: it only goes off after {arms} m");
        Ok(Launches {
            round,
            carries: carries.min(u8::MAX.into()) as u8,
            is_flat: self.flat,
            from: self.from,
            to: self.to,
            wind_up: steps(self.wind_up_ms),
            waits: steps(self.every_ms),
            backs_off: self.backs_off,
        })
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use crate::content::pack::{Ammo, Npc};

    /// A raider who has nothing but a launcher and these rounds.
    fn with(gun: &str, round: &str, launches: &Value) -> Value {
        json!({
            "equipped": {"item": format!("core:{gun}"), "loot": 100},
            "inventory": [{"item": format!("core:{round}"), "loot": 100, "count": [3, 4]}],
            "launches": launches,
            "attack": {"reach": 1.6, "wind_up_ms": 500, "recover_ms": 900, "damage": 20, "penetration": 5},
        })
    }

    #[test]
    fn anybody_can_have_a_launcher_by_their_file_alone() {
        for (gun, round, is_flat) in [
            ("mkgl", "40mm_he", false),
            ("mkgl", "40mm_dual", false),
            ("mn40gl", "40mm_he", false),
            ("c11", "35mm_he", true),
            ("c11", "35mm_splinter", true),
        ] {
            let launches = json!({
                "round": format!("core:{round}"), "flat": is_flat, "from": 17, "to": 60,
                "wind_up_ms": 1500, "every_ms": 4000, "backs_off": true,
            });
            let npc = Npc::made_up("raider_b", with(gun, round, &launches)).unwrap();
            let kind = npc.rules(&npc.shape().unwrap()).unwrap();
            let own = kind.wits.launches.unwrap();
            assert_eq!(
                (own.carries, own.is_flat, own.backs_off),
                (4, is_flat, true)
            );
            assert_eq!((own.wind_up, own.waits), (90, 240));
            assert_eq!(
                own.round.damage,
                Ammo::load(&format!("core:{round}")).unwrap().damage
            );
            assert!(own.round.bursts.is_some());
        }
    }

    #[test]
    fn a_launcher_that_makes_no_sense_is_refused_and_says_why() {
        let good = json!({"round": "core:40mm_he", "from": 17, "to": 60, "wind_up_ms": 1500, "every_ms": 4000});
        let but = |field: &str, value: Value| {
            let mut launches = good.clone();
            launches[field] = value;
            let npc = Npc::made_up("raider_b", with("mkgl", "40mm_he", &launches));
            let kind = npc.and_then(|npc| npc.rules(&npc.shape()?));
            format!("{:#}", kind.map(|_| ()).unwrap_err())
        };
        for (field, value, why) in [
            ("from", json!(8), "it only goes off after"),
            ("wind_up_ms", json!(100), "wind_up_ms"),
            ("round", json!("core:35mm_he"), "it has no rounds"),
            ("to", json!(10), "from 17 to 10"),
        ] {
            let said = but(field, value);
            assert!(said.contains(why), "{field}: {said}");
        }
        // Without telling how, it would only hold it.
        let gun = with("mkgl", "40mm_he", &Value::Null);
        let npc = Npc::made_up("raider_b", gun).unwrap();
        let said = npc.rules(&npc.shape().unwrap()).map(|_| ()).unwrap_err();
        assert!(format!("{said:#}").contains("a launcher in its hand"));
    }

    /// Nothing has to be pumped on them, however good somebody's hands are.
    #[test]
    fn a_drum_and_a_single_barrel_have_no_pump() {
        for (folder, holds) in [("weapons/mkgl", 5), ("weapons/mn40gl", 0)] {
            let weapon = crate::content::kit::Gun::new(folder).rules().unwrap();
            assert!(weapon.has_drum(), "{folder}: {:?}", weapon.loading);
            assert_eq!(weapon.magazine.holds, holds, "{folder}");
            let handled = backup_sim::character::Stats::default().handle(weapon);
            assert!(handled.has_drum(), "{folder}");
        }
    }
}
