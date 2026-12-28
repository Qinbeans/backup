use std::collections::VecDeque;
use std::path::{Path, PathBuf};

use anyhow::Result;
use backup_sim::STEP_RATE;
use backup_sim::player::HEARD;
use backup_sim::protocol::{Event, Snapshot};
use backup_sim::utils::vec3::Vec3;
use beam::Manager;

use super::bank::{self, Bank, rolls};
use super::cues::{Cues, Sounding, Source};
use crate::config::paths;
use crate::content::cast::Cast;
use crate::content::kit::Gun;
use crate::content::pack::Weapon;
use crate::logging::events;

/// How loud a shot is, with everything else at 1. Many of them overlap.
const SHOTS: f32 = 0.7;
/// How much louder than something quiet a shot is that comes from elsewhere.
const CARRIES: f32 = 2.2;

/// How loud the shots of a gun are with its usual round, as those of an enemy are.
fn loud(gun: &Gun) -> Result<f32> {
    let weapon = gun.rules()?;
    let noise = weapon.round(weapon.magazine.round).noise;
    Ok(f32::from(noise) / f32::from(HEARD))
}

/// Metres that sound comes in a second.
const SOUND: f32 = 343.0;
/// What a shot sounds like from far away. A gun without it is not heard there.
const FAR_SHOT: &str = "fire_far";

/// A shot far away that is still on its way to the ear.
#[derive(Clone, Copy, Debug)]
struct Rolling {
    /// The step it is heard at.
    due: u64,
    who: u8,
    at: Vec3,
    loud: f32,
}

/// How far something is to the right, up and ahead of somebody who looks that way.
fn from_here(ears: Vec3, yaw: f32, at: Vec3) -> Vec3 {
    let to = at - ears;
    let (sin, cos) = yaw.to_radians().sin_cos();
    Vec3::new(to.x * cos + to.z * sin, to.y, to.x * sin - to.z * cos)
}

/// What a gun of the player's sounds like.
#[derive(Default)]
struct Heard {
    bank: Bank,
    sounding: Sounding,
}

impl Heard {
    fn new(gun: &Gun, bank: &mut Load) -> Result<Self> {
        let folder = paths::core_pack()?.join(gun.folder).join("sounds");
        Ok(Self {
            bank: bank(&folder)?,
            sounding: {
                let weapon = Weapon::load(gun.folder)?;
                Sounding {
                    by_hand: weapon.tube.is_some(),
                    shells: weapon.throws_shells(),
                }
            },
        })
    }
}

/// Gives the sounds that are in a folder.
type Load<'a> = dyn FnMut(&Path) -> Result<Bank> + 'a;

/// All sounds of a raid while they are loaded, a file at a time. That way something can be drawn
/// meanwhile, and the first shot does not hold up the game.
pub struct Loading {
    files: VecDeque<(usize, String, PathBuf)>,
    banks: Vec<Bank>,
}

impl Loading {
    pub fn new(weapons: &[Option<Gun>; 2], cast: Option<&Cast>, wind: f32) -> Result<Self> {
        let mut folders = Vec::new();
        Sounds::with(weapons, cast, wind, &mut |folder| {
            folders.push(folder.to_owned());
            Ok(Bank::default())
        })?;
        let mut all = VecDeque::new();
        for (number, folder) in folders.iter().enumerate() {
            for (name, files) in bank::files(folder)? {
                all.extend(files.into_iter().map(|file| (number, name.clone(), file)));
            }
        }
        Ok(Self {
            files: all,
            banks: folders.iter().map(|_| Bank::default()).collect(),
        })
    }

    /// How many files are left.
    pub fn left(&self) -> usize {
        self.files.len()
    }

    pub fn load_next(&mut self, manager: &Manager) -> Result<()> {
        match self.files.pop_front() {
            Some((number, name, file)) => self.banks[number].add(&name, &file, manager),
            None => Ok(()),
        }
    }

    /// Once nothing is left, for the same as in the beginning.
    pub fn done(
        self,
        weapons: &[Option<Gun>; 2],
        cast: Option<&Cast>,
        wind: f32,
    ) -> Result<Sounds> {
        let mut banks = self.banks.into_iter();
        Sounds::with(weapons, cast, wind, &mut |_| {
            Ok(banks.next().unwrap_or_default())
        })
    }
}

/// Steps from one gust of wind to the next. Each fades out while the next fades in.
const GUSTS: u64 = STEP_RATE as u64 * 4;

/// Everything that can be heard in a raid. Without a sound device, that is nothing.
#[derive(Default)]
pub struct Sounds {
    guns: [Heard; 2],
    cases: Bank,
    steps: Bank,
    portal: Bank,
    search: Bank,
    strike: Bank,
    /// The voice of whoever is badly hurt and has none of their own for that.
    injuries: Bank,
    /// What blows all the time, and how loud.
    wind: (Bank, f32),
    /// The voices of the npcs, what they shoot with, and how loud that is.
    voices: Vec<(Bank, Bank, f32)>,
    cast: Option<Cast>,
    cues: Cues,
    rolling: Vec<Rolling>,
}

impl Sounds {
    /// `bank` is asked for each folder, always in the same order.
    fn with(
        weapons: &[Option<Gun>; 2],
        cast: Option<&Cast>,
        wind: f32,
        bank: &mut Load,
    ) -> Result<Self> {
        let pack = paths::core_pack()?;
        let mut guns = <[Heard; 2]>::default();
        for (heard, gun) in guns.iter_mut().zip(weapons) {
            if let Some(gun) = gun {
                *heard = Heard::new(gun, bank)?;
            }
        }
        let mut voices = Vec::new();
        for npc in cast.iter().flat_map(|cast| &cast.npcs) {
            let gun = npc.gun()?;
            let own = gun.as_ref().map(loud).transpose()?;
            // What shoots without a gun of the pack has the sound of that beside its own.
            let folder = match gun {
                Some(gun) => Some(pack.join(gun.folder).join("sounds")),
                None => npc.shoots().then(|| pack.join(npc.sounds())),
            };
            let gun = folder.map(|folder| bank(&folder)).transpose()?;
            let voice = bank(&pack.join(npc.sounds()))?;
            voices.push((voice, gun.unwrap_or_default(), own.unwrap_or(1.0)));
        }
        let gusts = match wind > 0.0 {
            true => bank(&pack.join("sounds/wind"))?,
            false => Bank::default(),
        };
        Ok(Self {
            wind: (gusts, wind),
            voices,
            cast: cast.cloned(),
            portal: bank(&pack.join("sounds/portal"))?,
            search: bank(&pack.join("sounds/search"))?,
            strike: bank(&pack.join("sounds/strike"))?,
            injuries: bank(&pack.join("sounds/injuries"))?,
            guns,
            cases: bank(&pack.join("sounds/cases"))?,
            steps: bank(&pack.join("sounds/steps"))?,
            cues: Cues::default(),
            rolling: Vec::new(),
        })
    }

    /// The player has this gun in one of the two places from now on, or none there.
    pub fn carry(
        &mut self,
        place: usize,
        gun: Option<&Gun>,
        manager: Option<&Manager>,
    ) -> Result<()> {
        let heard = gun
            .zip(manager)
            .map(|(gun, manager)| Heard::new(gun, &mut |folder| Bank::load(folder, manager)));
        self.guns[place] = heard.transpose()?.unwrap_or_default();
        Ok(())
    }

    /// Something was found on a body.
    pub fn found(&self, volume: f32) {
        self.search.play("rustle", volume);
    }

    /// A round went into a magazine or came out of one.
    pub fn round(&self, volume: f32) {
        self.search.play("round", volume);
    }

    /// The magazine of a gun is changed by hand. One that is not worn has no sounds loaded, and
    /// clicks as a round does.
    pub fn swap(&self, gun: Option<usize>, sound: &str, volume: f32) {
        let own = gun.is_some_and(|gun| self.guns[gun].bank.play(sound, volume));
        if own {
            tracing::debug!(event = events::SOUND_PLAYED, sound);
        } else {
            self.round(volume);
        }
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
        let (gusts, loud) = &self.wind;
        if now.step % GUSTS == 1 {
            gusts.play("gust", volume * loud);
        }
        let ears = now.players[self.cues.me].eye();
        let guns = [0, 1].map(|i: usize| self.guns[i].sounding);
        for cue in self.cues.step(before, now, events, fire, guns) {
            let voices = |who: u8| {
                let which = self.cast.as_ref()?.which(who.into());
                self.voices.get(which)
            };
            let bank = match cue.source {
                Source::Gun(weapon) => &self.guns[usize::from(weapon)].bank,
                Source::Cases => &self.cases,
                Source::Steps => &self.steps,
                Source::EnemySteps(who) => match voices(who) {
                    Some((voice, ..)) if voice.has("step") => voice,
                    _ => &self.steps,
                },
                Source::Portal => &self.portal,
                Source::Strike => &self.strike,
                Source::Own => &self.injuries,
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
            // How loud the player's own shot is comes with its cue.
            let loud = match cue.source {
                Source::EnemyGun(who) => voices(who).map_or(1.0, |(.., loud)| *loud),
                _ => 1.0,
            };
            let volume = if shot { volume * SHOTS * loud } else { volume };
            // Shots carry a lot further than steps.
            let volume = match cue.source {
                Source::EnemyGun(_) => volume * CARRIES,
                _ => volume,
            };
            let volume = volume * cue.loud;
            let from = cue.at.map(|at| from_here(ears, yaw, at));
            if let (Source::EnemyGun(who), Some(at), true) = (cue.source, cue.at, shot) {
                let far = (at - ears).length();
                if rolls(far) > 0.0 && bank.has(FAR_SHOT) {
                    self.rolling.push(Rolling {
                        due: now.step + (far / SOUND * STEP_RATE as f32) as u64,
                        who,
                        at,
                        loud: volume * rolls(far),
                    });
                }
            }
            let is_own = matches!(cue.source, Source::EnemySteps(_)) && bank.has("step");
            let name = if is_own { "step" } else { cue.name };
            let is_voice = matches!(cue.source, Source::Enemy(_));
            let played = bank.play_from(name, volume, from)
                || (is_voice && self.injuries.play_from(name, volume, from));
            if played {
                tracing::debug!(event = events::SOUND_PLAYED, sound = name);
            }
        }
        let (due, later) = self.rolling.iter().partition(|shot| shot.due <= now.step);
        self.rolling = later;
        self.roll(due, ears, yaw);
    }

    fn roll(&self, shots: Vec<Rolling>, ears: Vec3, yaw: f32) {
        for Rolling { who, at, loud, .. } in shots {
            let which = self.cast.as_ref().map(|cast| cast.which(who.into()));
            let Some((_, gun, _)) = which.and_then(|which| self.voices.get(which)) else {
                continue;
            };
            if gun.play_towards(FAR_SHOT, loud, from_here(ears, yaw, at)) {
                tracing::debug!(event = events::SOUND_PLAYED, sound = FAR_SHOT);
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
