use anyhow::Result;
use backup_sim::protocol::{Event, Snapshot};
use beam::Manager;

use super::Bank;
use super::cues::{Cues, Source};
use crate::config::paths;
use crate::content::kit::Gun;
use crate::content::pack::Weapon;
use crate::logging::events;

/// How loud a shot is, with everything else at 1. Many of them overlap.
const SHOTS: f32 = 0.7;

/// Everything that can be heard in a raid. Without a sound device, that is nothing.
#[derive(Default)]
pub struct Sounds {
    guns: [Bank; 2],
    /// Which of them throw shells and not brass.
    shells: [bool; 2],
    cases: Bank,
    steps: Bank,
    cues: Cues,
}

impl Sounds {
    /// All of them are loaded here, so that the first shot does not hold up the game.
    pub fn new(weapons: &[Option<Gun>; 2], manager: Option<&Manager>) -> Result<Self> {
        let Some(manager) = manager else {
            return Ok(Self::default());
        };
        let pack = paths::core_pack()?;
        let mut guns = [Bank::default(), Bank::default()];
        let mut shells = [false; 2];
        for (i, gun) in weapons.iter().enumerate() {
            let Some(gun) = gun else { continue };
            guns[i] = Bank::load(&pack.join(gun.folder).join("sounds"), manager)?;
            shells[i] = Weapon::load(gun.folder)?.tube.is_some();
        }
        Ok(Self {
            guns,
            shells,
            cases: Bank::load(&pack.join("sounds/cases"), manager)?,
            steps: Bank::load(&pack.join("sounds/steps"), manager)?,
            cues: Cues::default(),
        })
    }

    /// Play what begins at this step. `fire` is whether the trigger is held.
    pub fn step(
        &mut self,
        before: &Snapshot,
        now: &Snapshot,
        events: &[Event],
        fire: bool,
        volume: f32,
    ) {
        for cue in self.cues.step(before, now, events, fire, self.shells) {
            let bank = match cue.source {
                Source::Gun(weapon) => &self.guns[usize::from(weapon)],
                Source::Cases => &self.cases,
                Source::Steps => &self.steps,
            };
            let shot = matches!(cue.name, "fire" | "fire_last");
            let volume = if shot { volume * SHOTS } else { volume };
            if bank.play(cue.name, volume) {
                tracing::debug!(event = events::SOUND_PLAYED, sound = cue.name);
            }
        }
    }
}
