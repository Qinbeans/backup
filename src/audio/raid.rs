use std::collections::VecDeque;
use std::path::{Path, PathBuf};

use anyhow::Result;
use backup_sim::STEP_RATE;
use backup_sim::level::Level;
use backup_sim::party::MOST_PLAYERS;
use backup_sim::player::HEARD;
use backup_sim::protocol::{Snapshot, Told};
use backup_sim::utils::vec3::Vec3;
use beam::Manager;

use super::bank::{self, Bank, loudness, rolls};
use super::blasts;
use super::cues::{Cues, GUNS, MUFFLED, Sounding, Source, is_shot, slaps};
use super::echo::{self, Echoes, Shooter, Shot};
use crate::config::paths;
use crate::content::appearance::Appearance;
use crate::content::cast::Cast;
use crate::content::kit::Gun;
use crate::content::pack::Weapon;
use crate::logging::events;

/// How loud a shot is, with everything else at 1. Many of them overlap.
const SHOTS: f32 = 0.7;
/// How loud the player's own shots are through a silencer, whatever the gun: a little above running
/// steps, and about half of an open shot, which is at 1.
const OWN_MUFFLED: f32 = 0.45;
/// How loud those of others are right beside them, whatever the gun as well. An open one is at
/// `SHOTS * CARRIES`. They are never heard louder than the player's own. How far off enemies hear
/// them is another matter, and up to the rules.
const OTHERS_MUFFLED: f32 = 0.95;
/// How much louder than something quiet a shot is that comes from elsewhere.
const CARRIES: f32 = 2.2;
/// How loud a grenade behind a wall still is that lands or rolls.
const BEHIND: f32 = 0.45;

/// How loud the shots of a gun are with its usual round, as those of an enemy are, and whether
/// they go through a silencer.
fn loud(gun: &Gun) -> Result<(f32, bool)> {
    let weapon = gun.rules()?;
    let round = weapon.round(weapon.magazine.round);
    Ok((f32::from(round.noise) / f32::from(HEARD), round.muffled))
}

/// Metres that sound comes in a second.
const SOUND: f32 = 343.0;
/// What an enemy may have beside its voice: the sound of what it carries.
const GEAR: &str = "gear";
/// What a shot sounds like from far away. A gun without it is not heard there.
const FAR_SHOT: &str = "fire_far";

/// A shot far away that is still on its way to the ear.
#[derive(Clone, Copy, Debug)]
struct Rolling {
    /// The step it is heard at.
    due: u64,
    /// What it is fired with.
    source: Source,
    at: Vec3,
    loud: f32,
}

/// How far something is to the right, up and ahead of somebody who looks that way.
fn from_here(ears: Vec3, yaw: f32, at: Vec3) -> Vec3 {
    let to = at - ears;
    let (sin, cos) = yaw.to_radians().sin_cos();
    Vec3::new(to.x * cos + to.z * sin, to.y, to.x * sin - to.z * cos)
}

/// Whose shot it is, and where their head is. The sound of it comes from nearer by, if they are far away.
fn fired_by(source: Source, me: u8, now: &Snapshot) -> Option<(Shooter, Vec3)> {
    Some(match source {
        Source::Gun(_) => (Shooter::Player(me), now.players[me].eye()),
        Source::FriendGun { who, .. } => (Shooter::Player(who), now.players[who].eye()),
        Source::EnemyGun(who) => {
            let enemy = now.enemies.get(usize::from(who))?.as_ref()?;
            let eyes = Vec3::new(0.0, enemy.kind().eyes, 0.0);
            (Shooter::Enemy(who), enemy.position + eyes)
        }
        _ => return None,
    })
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

/// What the guns of the other players sound like. Several of them may have the same.
#[derive(Default)]
struct Friends {
    /// By their folders in the core pack.
    guns: Vec<(&'static str, Heard)>,
    /// Which of those somebody carries, by their number among the players.
    carried: [[Option<usize>; GUNS]; MOST_PLAYERS],
}

impl Friends {
    /// Somebody has this gun in one of the two places from now on, or none there.
    fn carry(&mut self, who: u8, place: usize, gun: Option<&Gun>, bank: &mut Load) -> Result<()> {
        let under = gun.map_or(Ok(None), Gun::launcher)?;
        self.hear(who, place + 2, under.as_ref(), bank)?;
        self.hear(who, place, gun, bank)
    }

    fn hear(&mut self, who: u8, place: usize, gun: Option<&Gun>, bank: &mut Load) -> Result<()> {
        let known = |guns: &[(&str, Heard)], gun: &Gun| {
            let mut all = guns.iter();
            all.position(|(folder, _)| *folder == gun.folder)
        };
        if let Some(gun) = gun
            && known(&self.guns, gun).is_none()
        {
            self.guns.push((gun.folder, Heard::new(gun, bank)?));
        }
        let which = gun.and_then(|gun| known(&self.guns, gun));
        self.carried[usize::from(who)][place] = which;
        Ok(())
    }

    fn gun(&self, who: u8, place: u8) -> Option<&Heard> {
        let which = self.carried.get(usize::from(who))?;
        let which = (*which.get(usize::from(place))?)?;
        self.guns.get(which).map(|(_, heard)| heard)
    }

    fn sounding(&self) -> [[Sounding; GUNS]; MOST_PLAYERS] {
        let of = |who: usize, place: usize| self.gun(who as u8, place as u8);
        std::array::from_fn(|who| {
            std::array::from_fn(|place| {
                of(who, place).map_or_else(Sounding::default, |gun| gun.sounding)
            })
        })
    }
}

/// Whose guns and voices are heard, and what there is beside them.
#[derive(Clone, Copy)]
pub struct Present<'a> {
    pub weapons: &'a [Option<Gun>; 2],
    /// Who plays, by their number, and the others with theirs.
    pub me: u8,
    pub friends: &'a [(u8, Appearance)],
    pub cast: Option<&'a Cast>,
    /// How loud the wind is.
    pub wind: f32,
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
    pub fn new(present: Present) -> Result<Self> {
        let mut folders = Vec::new();
        Sounds::with(present, &mut |folder| {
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
    pub fn done(self, present: Present) -> Result<Sounds> {
        let mut banks = self.banks.into_iter();
        Sounds::with(present, &mut |_| Ok(banks.next().unwrap_or_default()))
    }
}

/// Steps from one gust of wind to the next. Each fades out while the next fades in.
const GUSTS: u64 = STEP_RATE as u64 * 4;

/// Everything that can be heard in a raid. Without a sound device, that is nothing.
#[derive(Default)]
pub struct Sounds {
    guns: [Heard; GUNS],
    friends: Friends,
    cases: Bank,
    steps: Bank,
    portal: Bank,
    search: Bank,
    strike: Bank,
    /// What is thrown, and what goes off.
    blasts: Bank,
    /// The voice of whoever is badly hurt and has none of their own for that.
    injuries: Bank,
    echoes: Echoes,
    /// What blows all the time, and how loud.
    wind: (Bank, f32),
    /// How much of it gets to the ears, from 0 to 1.
    open: f32,
    /// The voices of the npcs, what they shoot with, and how loud that is.
    voices: Vec<(Bank, Bank, (f32, bool))>,
    cast: Option<Cast>,
    cues: Cues,
    rolling: Vec<Rolling>,
}

impl Sounds {
    /// `bank` is asked for each folder, always in the same order.
    fn with(present: Present, bank: &mut Load) -> Result<Self> {
        let Present {
            weapons,
            me,
            friends: others,
            cast,
            wind,
        } = present;
        let pack = paths::core_pack()?;
        let mut guns = <[Heard; GUNS]>::default();
        for (place, gun) in weapons.iter().enumerate() {
            let Some(gun) = gun else { continue };
            guns[place] = Heard::new(gun, bank)?;
            if let Some(under) = gun.launcher()? {
                guns[place + 2] = Heard::new(&under, bank)?;
            }
        }
        let mut friends = Friends::default();
        for (who, one) in others {
            for (place, gun) in one.guns.iter().enumerate() {
                friends.carry(*who, place, gun.as_ref(), bank)?;
            }
        }
        let mut voices = Vec::new();
        for npc in cast.iter().flat_map(|cast| &cast.npcs) {
            let gun = npc.fires()?;
            let own = gun.as_ref().map(loud).transpose()?;
            // What shoots without a gun of the pack has the sound of that beside its own, and so has
            // whoever lobs: how it goes off, flies and comes down.
            let folder = match gun {
                Some(gun) if !npc.lobs() => Some(pack.join(gun.folder).join("sounds")),
                _ => (npc.shoots() || npc.lobs()).then(|| pack.join(npc.sounds())),
            };
            let gun = folder.map(|folder| bank(&folder)).transpose()?;
            let voice = bank(&pack.join(npc.sounds()))?;
            voices.push((voice, gun.unwrap_or_default(), own.unwrap_or((1.0, false))));
        }
        let gusts = match wind > 0.0 {
            true => bank(&pack.join("sounds/wind"))?,
            false => Bank::default(),
        };
        Ok(Self {
            wind: (gusts, wind),
            open: 1.0,
            voices,
            cast: cast.cloned(),
            portal: bank(&pack.join("sounds/portal"))?,
            search: bank(&pack.join("sounds/search"))?,
            strike: bank(&pack.join("sounds/strike"))?,
            blasts: bank(&pack.join("sounds/blasts"))?,
            injuries: bank(&pack.join("sounds/injuries"))?,
            echoes: {
                let folder = pack.join(echo::FOLDER);
                Echoes::new([bank(&folder)?, bank(&folder)?])
            },
            guns,
            cues: Cues::new(me, friends.sounding()),
            friends,
            cases: bank(&pack.join("sounds/cases"))?,
            steps: bank(&pack.join("sounds/steps"))?,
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
        let under = gun.map_or(Ok(None), Gun::launcher)?;
        for (place, gun) in [(place, gun), (place + 2, under.as_ref())] {
            let heard = gun
                .zip(manager)
                .map(|(gun, manager)| Heard::new(gun, &mut |folder| Bank::load(folder, manager)));
            self.guns[place] = heard.transpose()?.unwrap_or_default();
        }
        Ok(())
    }

    /// The same for another player.
    pub fn friend_carries(
        &mut self,
        who: u8,
        place: usize,
        gun: Option<&Gun>,
        manager: Option<&Manager>,
    ) -> Result<()> {
        let Some(manager) = manager else {
            return Ok(());
        };
        let bank = &mut |folder: &Path| Bank::load(folder, manager);
        self.friends.carry(who, place, gun, bank)?;
        self.cues.friends = self.friends.sounding();
        Ok(())
    }

    /// Let only so much of the wind be heard from the next gust on, from 0, none, to 1.
    pub fn hush(&mut self, open: f32) {
        self.open = open;
    }

    /// The ears ring after a blast nearby.
    pub fn ring(&self, volume: f32) {
        if volume > 0.05 {
            self.blasts.play("ring", volume);
        }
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

    /// Play what begins at this step in a level. `fire` is whether the trigger is held.
    pub fn step(
        &mut self,
        level: &Level,
        [before, now]: [&Snapshot; 2],
        told: &[Told],
        fire: bool,
        yaw: f32,
        volume: f32,
    ) {
        let (gusts, loud) = &self.wind;
        if now.step % GUSTS == 1 {
            gusts.play("gust", volume * loud * self.open);
        }
        let me = self.cues.me;
        let ears = now.players[me].eye();
        let mut shots = Vec::new();
        let guns = std::array::from_fn(|i| self.guns[i].sounding);
        for cue in self.cues.step(before, now, told, fire, guns) {
            let voices = |who: u8| {
                let which = self.cast.as_ref()?.which(who.into());
                self.voices.get(which)
            };
            let bank = match cue.source {
                Source::Gun(weapon) => &self.guns[usize::from(weapon)].bank,
                Source::FriendGun { who, weapon } => match self.friends.gun(who, weapon) {
                    Some(gun) => &gun.bank,
                    None => continue,
                },
                Source::Cases => &self.cases,
                Source::Steps => &self.steps,
                Source::EnemySteps(who) => match voices(who) {
                    Some((voice, ..)) if voice.has("step") => voice,
                    _ => &self.steps,
                },
                Source::Portal => &self.portal,
                Source::Strike => &self.strike,
                Source::Blast => &self.blasts,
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
            let shot = is_shot(cue.name);
            // How loud the shot of a player is comes with its cue.
            let (loud, muffled) = match cue.source {
                Source::EnemyGun(who) => voices(who).map_or((1.0, false), |(.., loud)| *loud),
                _ => (1.0, cue.name == MUFFLED),
            };
            // A gun of a pack that has no such sound is only quieter.
            let name = match (shot, muffled && bank.has(MUFFLED)) {
                (true, true) => MUFFLED,
                (true, false) if cue.name == MUFFLED => "fire",
                _ => cue.name,
            };
            let share = if shot { SHOTS * loud } else { 1.0 };
            // Shots carry a lot further than steps.
            let share = match cue.source {
                Source::EnemyGun(_) => share * CARRIES,
                Source::FriendGun { .. } if shot => share * CARRIES,
                _ => share,
            };
            let share = match cue.source {
                Source::Gun(_) if muffled => share / SHOTS * OWN_MUFFLED,
                Source::Gun(_) if shot => share / SHOTS * cue.loud,
                _ => share * cue.loud,
            };
            let share = match cue.at {
                // Through a wall there is less of it.
                Some(at) if blasts::is_of_the_ground(cue.name) => {
                    let at = at + Vec3::new(0.0, 0.2, 0.0);
                    share * if level.is_open(at, ears) { 1.0 } else { BEHIND }
                }
                _ => share,
            };
            let from = cue.at.map(|at| from_here(ears, yaw, at));
            if let (Source::EnemyGun(_) | Source::FriendGun { .. }, Some(at), true) =
                (cue.source, cue.at, shot)
            {
                let far = (at - ears).length();
                if rolls(far) > 0.0 && bank.has(FAR_SHOT) {
                    self.rolling.push(Rolling {
                        due: now.step + (far / SOUND * STEP_RATE as f32) as u64,
                        source: cue.source,
                        at,
                        loud: volume * share * rolls(far),
                    });
                }
            }
            let share = match (name == MUFFLED, cue.source, from) {
                (true, Source::EnemyGun(_) | Source::FriendGun { .. }, Some(from)) => {
                    let far = from.length();
                    (OTHERS_MUFFLED * slaps(far)).min(OWN_MUFFLED / loudness(far))
                }
                _ => share,
            };
            let is_own = matches!(cue.source, Source::EnemySteps(_)) && bank.has("step");
            let name = if is_own { "step" } else { name };
            let is_voice = matches!(cue.source, Source::Enemy(_));
            let loud = volume * share;
            let played = bank.play_from(name, loud, from)
                || (is_voice && self.injuries.play_from(name, loud, from));
            if played {
                tracing::debug!(event = events::SOUND_PLAYED, sound = name);
            }
            if shot && let Some((by, at)) = fired_by(cue.source, me, now) {
                shots.push(Shot {
                    step: now.step,
                    by,
                    at,
                    from,
                    loud: share,
                    is_soft: muffled,
                });
            }
            // What hangs on them moves with every step.
            if let Source::EnemySteps(who) = cue.source
                && let Some((voice, ..)) = voices(who)
            {
                voice.play_from(GEAR, loud, from);
            }
        }
        for shot in shots {
            let ears = (Shooter::Player(me), ears);
            self.echoes.answer(level, &shot, ears, volume);
        }
        let (due, later) = self.rolling.iter().partition(|shot| shot.due <= now.step);
        self.rolling = later;
        self.roll(due, ears, yaw);
    }

    fn roll(&self, shots: Vec<Rolling>, ears: Vec3, yaw: f32) {
        for Rolling {
            source, at, loud, ..
        } in shots
        {
            let gun = match source {
                Source::EnemyGun(who) => {
                    let which = self.cast.as_ref().map(|cast| cast.which(who.into()));
                    let voices = which.and_then(|which| self.voices.get(which));
                    voices.map(|(_, gun, _)| gun)
                }
                Source::FriendGun { who, weapon } => {
                    self.friends.gun(who, weapon).map(|gun| &gun.bank)
                }
                _ => None,
            };
            let Some(gun) = gun else { continue };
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
