use anyhow::Result;
use backup_sim::protocol::{Event, Snapshot};
use backup_sim::utils::vec3::Vec3;
use beam::Manager;

use super::Bank;
use super::cues::{Cues, Source};
use crate::config::paths;
use crate::content::cast::Cast;
use crate::content::kit::Gun;
use crate::content::pack::{Changes, Item, Weapon};
use crate::logging::events;

/// How loud a shot is, with everything else at 1. Many of them overlap.
const SHOTS: f32 = 0.7;
/// How much louder than something quiet a shot is that comes from elsewhere.
const CARRIES: f32 = 2.2;

/// How loud its shots are with everything that is on it.
fn loud(gun: &Gun) -> Result<f32> {
    let items = gun.fitted.values().map(|item| Item::load(item));
    Ok(Changes::together(&items.collect::<Result<Vec<_>>>()?).loud)
}

/// How far something is to the right, up and ahead of somebody who looks that way.
fn from_here(ears: Vec3, yaw: f32, at: Vec3) -> Vec3 {
    let to = at - ears;
    let (sin, cos) = yaw.to_radians().sin_cos();
    Vec3::new(to.x * cos + to.z * sin, to.y, to.x * sin - to.z * cos)
}

/// Everything that can be heard in a raid. Without a sound device, that is nothing.
#[derive(Default)]
pub struct Sounds {
    guns: [Bank; 2],
    /// How loud their shots are.
    loud: [f32; 2],
    /// Which of them throw shells and not brass.
    shells: [bool; 2],
    cases: Bank,
    steps: Bank,
    portal: Bank,
    search: Bank,
    /// The voices of the npcs, what they shoot with, and how loud that is.
    voices: Vec<(Bank, Bank, f32)>,
    cast: Option<Cast>,
    cues: Cues,
}

impl Sounds {
    /// All of them are loaded here, so that the first shot does not hold up the game.
    pub fn new(
        weapons: &[Option<Gun>; 2],
        cast: Option<&Cast>,
        manager: Option<&Manager>,
    ) -> Result<Self> {
        let Some(manager) = manager else {
            return Ok(Self::default());
        };
        let pack = paths::core_pack()?;
        let mut guns = [Bank::default(), Bank::default()];
        let mut shells = [false; 2];
        let mut all_loud = [1.0; 2];
        for (i, gun) in weapons.iter().enumerate() {
            let Some(gun) = gun else { continue };
            guns[i] = Bank::load(&pack.join(gun.folder).join("sounds"), manager)?;
            all_loud[i] = loud(gun)?;
            shells[i] = Weapon::load(gun.folder)?.tube.is_some();
        }
        let mut voices = Vec::new();
        for npc in cast.iter().flat_map(|cast| &cast.npcs) {
            let gun = npc.gun()?;
            let own = gun.as_ref().map(loud).transpose()?;
            let folder = gun.map(|gun| pack.join(gun.folder).join("sounds"));
            let gun = folder.map(|folder| Bank::load(&folder, manager));
            let gun = gun.transpose()?;
            let voice = Bank::load(&pack.join(npc.sounds()), manager)?;
            voices.push((voice, gun.unwrap_or_default(), own.unwrap_or(1.0)));
        }
        Ok(Self {
            voices,
            cast: cast.cloned(),
            portal: Bank::load(&pack.join("sounds/portal"), manager)?,
            search: Bank::load(&pack.join("sounds/search"), manager)?,
            guns,
            loud: all_loud,
            shells,
            cases: Bank::load(&pack.join("sounds/cases"), manager)?,
            steps: Bank::load(&pack.join("sounds/steps"), manager)?,
            cues: Cues::default(),
        })
    }

    /// Something was found on a body.
    pub fn found(&self, volume: f32) {
        self.search.play("rustle", volume);
    }

    /// Play what begins at this step. `fire` is whether the trigger is held.
    pub fn step(
        &mut self,
        before: &Snapshot,
        now: &Snapshot,
        events: &[Event],
        fire: bool,
        yaw: f32,
        volume: f32,
    ) {
        let ears = now.player.eye();
        for cue in self.cues.step(before, now, events, fire, self.shells) {
            let voices = |who: u8| {
                let which = self.cast.as_ref()?.which(who.into());
                self.voices.get(which)
            };
            let bank = match cue.source {
                Source::Gun(weapon) => &self.guns[usize::from(weapon)],
                Source::Cases => &self.cases,
                Source::Steps => &self.steps,
                Source::Portal => &self.portal,
                Source::Enemy(who) => match voices(who) {
                    Some((voice, ..)) => voice,
                    None => continue,
                },
                Source::EnemyGun(who) => match voices(who) {
                    Some((_, gun, _)) => gun,
                    None => continue,
                },
            };
            let shot = matches!(cue.name, "fire" | "fire_last");
            let loud = match cue.source {
                Source::Gun(weapon) => self.loud[usize::from(weapon)],
                Source::EnemyGun(who) => voices(who).map_or(1.0, |(.., loud)| *loud),
                _ => 1.0,
            };
            let volume = if shot { volume * SHOTS * loud } else { volume };
            // Shots carry a lot further than steps.
            let volume = match cue.source {
                Source::EnemyGun(_) => volume * CARRIES,
                _ => volume,
            };
            let from = cue.at.map(|at| from_here(ears, yaw, at));
            if bank.play_from(cue.name, volume, from) {
                tracing::debug!(event = events::SOUND_PLAYED, sound = cue.name);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_turns_with_the_head() {
        let at = Vec3::new(0.0, 0.0, -3.0);
        let from = |yaw| from_here(Vec3::ZERO, yaw, at);
        let near = |a: Vec3, b: Vec3| (a - b).length() < 1e-4;
        assert!(near(from(0.0), Vec3::new(0.0, 0.0, 3.0)), "ahead");
        assert!(near(from(90.0), Vec3::new(-3.0, 0.0, 0.0)), "on the left");
        assert!(near(from(180.0), Vec3::new(0.0, 0.0, -3.0)), "behind");
    }
}
