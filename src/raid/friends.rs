//! Friends who are only made up, to try a raid with several players on one computer: they stay with whoever
//! plays and shoot at what they see, or do what a script says.

use anyhow::{Result, anyhow, ensure};
use backup_sim::character::Stats;
use backup_sim::party::MOST_PLAYERS;
use backup_sim::player::BODY;
use backup_sim::protocol::{Command, Commands};
use backup_sim::raid::Raid;
use backup_sim::stash::{Place, Slot, Stash};
use backup_sim::utils::angle::Turn;
use backup_sim::utils::vec3::Vec3;

use super::input::Aim;
use super::scene::stands;
use super::script::Script;
use crate::content::appearance::Appearance;
use crate::content::looks::{self, Kind, Looks};
use crate::content::placeholders;
use crate::loot::{Ask, Deed, Store};
use crate::online::book;
use crate::storage::keeping::ROOM;
use crate::storage::stash::Locker;

/// What somebody who is made up has with them, by the names of the core pack.
struct Made {
    /// With what is on it beside what it comes with.
    guns: [(&'static str, &'static [(&'static str, &'static str)]); 2],
    helmet: &'static str,
    goggles: Option<&'static str>,
    vest: &'static str,
    /// What is in the backpack.
    magazines: [&'static str; 2],
}

const PISTOL: (&str, &[(&str, &str)]) = ("g9", &[]);
const MADE: [Made; MOST_PLAYERS - 1] = [
    Made {
        guns: [
            (
                "smg9",
                &[
                    ("left", "shurfire_torch"),
                    ("right", "lazer_box"),
                    ("canted", "side_eye"),
                ],
            ),
            PISTOL,
        ],
        helmet: "combat_helmet",
        goggles: Some("hoot_31"),
        vest: "plate_carrier",
        magazines: ["smg9_magazine", "g9_magazine"],
    },
    Made {
        guns: [("bernard", &[]), PISTOL],
        helmet: "hard_hat",
        goggles: None,
        vest: "small_vest",
        magazines: ["g9_magazine", "00_buck"],
    },
    Made {
        guns: [("mk16", &[]), ("breakers_hammer", &[])],
        helmet: "helmet",
        goggles: None,
        vest: "soft_vest",
        magazines: ["stanag_magazine", "stanag_magazine"],
    },
];
/// How many of the magazines they have at most, and how many bandages.
const MAGAZINES: usize = 5;
const BANDAGES: usize = 2;
/// And one of each of these, to throw.
const GRENADES: [&str; 3] = ["mk67", "mk2", "g5"];
/// How far they let one go ahead, and from where on they run, in metres.
const STAYS: f32 = 3.5;
const RUNS: f32 = 9.0;
/// How far off they shoot at somebody, in metres.
const SHOOTS: f32 = 35.0;
/// How far they turn in a step at most, and how near they aim before they shoot, in degrees.
const TURNS: f32 = 5.0;
const AIMED: f32 = 2.5;
/// Steps from one pull of the trigger to the next, and for how many it is held.
const PULLS: [u64; 2] = [16, 5];
/// Where those stand who have a script: so far ahead of whoever plays, or wherever else there is room,
/// and from each other, in metres.
const AHEAD: [f32; 6] = [3.5, 3.0, 4.0, 2.5, 4.5, 5.5];
const APART: f32 = 1.3;
/// What they put down, one after another, if their script says so.
const PUTS_DOWN: [Slot; 2] = [Slot::Helmet, Slot::FirstWeapon];

/// What they do, and with what.
#[derive(Clone, Debug)]
pub struct Acting {
    packs: Vec<(u8, Locker, Looks)>,
    /// Without it, they look after themselves.
    script: Option<Script>,
    /// How far they are turned to the right of where whoever plays looks at first, in degrees.
    turned: f32,
    /// Where each of them looks.
    aims: Vec<Aim>,
}

fn looks(number: usize) -> Looks {
    Kind::ALL.into_iter().fold(Looks::default(), |all, kind| {
        let many = looks::all(kind).len().max(1);
        all.with(kind, number % many)
    })
}

impl Made {
    fn pack(&self) -> Result<Locker> {
        let mut pack = Locker::unsaved()?;
        pack.stash = Stash::new(ROOM);
        let Locker {
            stash, catalogue, ..
        } = &mut pack;
        let kind = |name: &str| format!("placeholder:{name}");
        let guns = [Slot::FirstWeapon, Slot::SecondWeapon];
        for ((gun, more), slot) in self.guns.into_iter().zip(guns) {
            let gun = kind(gun);
            let item = catalogue.new_item(&gun);
            let id = stash.add(item, Place::Worn(slot), catalogue);
            let id = id.map_err(|why| anyhow!("nobody can wear {gun}: {why:?}"))?;
            placeholders::fit_usual(stash, id, catalogue)?;
            for (place, part) in more {
                placeholders::fit(stash, id, place, &kind(part), catalogue)?;
            }
        }
        for (thing, slot) in [
            (self.helmet, Slot::Helmet),
            (self.vest, Slot::Vest),
            ("backpack", Slot::Backpack),
        ] {
            let item = catalogue.new_item(&kind(thing));
            let id = stash.add(item, Place::Worn(slot), catalogue);
            let id = id.map_err(|why| anyhow!("nobody can wear {thing}: {why:?}"))?;
            if let Some(goggles) = self.goggles.filter(|_| slot == Slot::Helmet) {
                placeholders::fit(stash, id, "goggles", &kind(goggles), catalogue)?;
            }
        }
        let magazines = std::iter::repeat_n(self.magazines, MAGAZINES).flatten();
        let more = std::iter::repeat_n("bandage", BANDAGES).chain(GRENADES);
        for thing in more.chain(magazines) {
            // They have as many as there is room for.
            let _ = stash.add_along(&catalogue.new_item(&kind(thing)), catalogue);
        }
        Ok(pack)
    }
}

impl Acting {
    /// So many of them, by the numbers that they will have.
    pub fn new(
        count: usize,
        script: Option<Script>,
        turned: f32,
    ) -> Result<(Vec<(u8, Appearance)>, Self)> {
        let (mut friends, mut packs) = (Vec::new(), Vec::new());
        for (number, made) in (1..).zip(MADE.iter().take(count)) {
            let (who, looks) = (number as u8, looks(number));
            let pack = Store::numbered(who, made.pack()?);
            friends.push((who, pack.appearance(looks)));
            packs.push((who, pack, looks));
        }
        let acting = Self {
            aims: vec![Aim::new(0.0, 0.0); packs.len()],
            packs,
            script,
            turned,
        };
        Ok((friends, acting))
    }

    /// What each of them has with them, and how they look.
    pub(super) fn packs(&self) -> impl Iterator<Item = (u8, &Locker, Looks)> {
        let all = self.packs.iter();
        all.map(|(who, pack, looks)| (*who, pack, *looks))
    }

    /// Bring them into a raid, whose first player looks that way.
    pub(super) fn join(&mut self, raid: Raid, yaw: f32) -> Result<Raid> {
        let mut raid = raid;
        let first = raid.level().spawn;
        for (number, (_, pack, _)) in self.packs.iter().enumerate() {
            let who = raid.state().players.count() as u8;
            ensure!(usize::from(who) == number + 1, "somebody else is there");
            raid = raid.with_player(&book::loadout(pack, Stats::default())?);
            self.aims[number] = Aim::new(yaw + self.turned, 0.0);
            if self.script.is_none() {
                continue;
            }
            let ahead = Aim::new(yaw, 0.0).ahead();
            let right = Aim::new(yaw + 90.0, 0.0).ahead();
            let aside = (number as f32 - (self.packs.len() - 1) as f32 / 2.0) * APART;
            let mut places = AHEAD.into_iter().filter_map(|far| {
                let at = first + ahead * far + right * aside;
                stands(raid.level(), BODY, [at.x, at.y, at.z])
            });
            // Without room there they stay beside whoever plays.
            if let Some(at) = places.find(|at| (at.y - first.y).abs() < 0.3) {
                raid.put_player(who, at);
            }
        }
        Ok(raid)
    }

    /// What they put down at a step with `drop` in the script: the first of `PUTS_DOWN` that they still wear.
    pub(super) fn puts_down(&self, step: u64, things: &Store) -> Vec<(u8, [(u32, Ask); 3])> {
        if !self.script.as_ref().is_some_and(|one| one.drops(step)) {
            return Vec::new();
        }
        let all = self.packs.iter().filter_map(|(who, ..)| {
            let stash = &things.pack(*who)?.stash;
            let mut slots = PUTS_DOWN.into_iter().map(Place::Worn);
            let worn = |place| stash.things().find(|(_, thing)| thing.place == place);
            let (id, _) = slots.find_map(worn)?;
            let asks = [Ask::Open(None), Ask::Do(Deed::Across(id)), Ask::Close];
            // Those of every step have to be higher than those before.
            let mut numbers = step as u32 * 3..;
            let asks = asks.map(|ask| (numbers.next().unwrap_or_default(), ask));
            Some((*who, asks))
        });
        all.collect()
    }

    /// What they do in the coming step.
    pub(super) fn command(&mut self, raid: &Raid, me: u8, commands: &mut Commands) {
        for (number, aim) in self.aims.iter_mut().enumerate() {
            let who = number as u8 + 1;
            let command = match &self.script {
                Some(script) => {
                    let mut command = Command::default();
                    script.press(raid.state().step + 1, &mut command);
                    command
                }
                None => follows(raid, who, me, aim),
            };
            commands[usize::from(who)] = Some(Command {
                yaw: Turn::from_degrees(aim.yaw),
                pitch: Turn::from_degrees(aim.pitch),
                ..command
            });
        }
    }
}

/// Which way it is from one place to another.
fn towards(from: Vec3, to: Vec3) -> Aim {
    let to = to - from;
    let pitch = to.y.atan2(to.x.hypot(to.z)).to_degrees();
    Aim::new(to.x.atan2(-to.z).to_degrees(), pitch)
}

/// Turn that way for a step. Returns how far it still is, in degrees.
fn turn(aim: &mut Aim, to: Aim) -> f32 {
    let right = (to.yaw - aim.yaw + 180.0).rem_euclid(360.0) - 180.0;
    let up = to.pitch - aim.pitch;
    let most = |left: f32| left.clamp(-TURNS, TURNS);
    *aim = Aim::new(aim.yaw + most(right), aim.pitch + most(up));
    (right - most(right)).hypot(up - most(up))
}

/// Stay with this player, and shoot at whoever is in sight.
fn follows(raid: &Raid, who: u8, me: u8, aim: &mut Aim) -> Command {
    let now = raid.state();
    let (Some(own), Some(first)) = (now.players.get(who), now.players.get(me)) else {
        return Command::default();
    };
    let eye = own.player.eye();
    let empty = own.player.hands.magazine().is_some_and(|m| m.rounds == 0);
    let mut command = Command {
        posture: first.wants.posture,
        reload: empty && now.step % 60 < 3,
        ..Command::default()
    };
    let enemies = now.enemies.iter().flatten().filter(|one| !one.is_dead());
    let seen = enemies.map(|one| one.middle()).filter(|at| {
        let is_near = (*at - eye).length() < SHOOTS;
        is_near && raid.level().is_seen(eye, *at)
    });
    let nearest = seen.min_by(|a, b| (*a - eye).length().total_cmp(&(*b - eye).length()));
    if let Some(at) = nearest {
        let left = turn(aim, towards(eye, at));
        let [every, held] = PULLS;
        command.aiming = true;
        command.fire = !empty && left < AIMED && (now.step + u64::from(who) * 5) % every < held;
        return command;
    }
    let way = first.player.position - own.player.position;
    let away = way.x.hypot(way.z);
    if away > STAYS {
        let left = turn(aim, towards(eye, first.player.eye()));
        command.forward = i8::from(left < 45.0);
        command.sprint = away > RUNS;
        return command;
    }
    // Each of them looks another way, as friends should.
    let aside = f32::from(who) * 70.0 - 140.0;
    let looks = f32::from(first.wants.yaw.0) * 360.0 / 65536.0;
    turn(aim, Aim::new(looks + aside, 0.0));
    command
}

#[cfg(test)]
mod tests {
    use backup_sim::level::rooms::test_room;
    use backup_sim::player::Loadout;

    use super::*;

    /// Whoever sees them has to be told, as they are drawn anew then.
    #[test]
    fn they_put_down_what_they_wear() {
        let script = "5:drop*2".parse().unwrap();
        let (_, mut acting) = Acting::new(1, Some(script), 0.0).unwrap();
        let raid = Raid::new(test_room(1), 1, &Loadout::default());
        let raid = acting.join(raid, 90.0).unwrap();
        let mut things = Store::new(1, None, raid.level()).unwrap();
        for (who, pack, looks) in acting.packs() {
            things.enter(who, pack.clone(), looks).unwrap();
        }
        let mut raid = raid;
        let mut told = Vec::new();
        for step in 1..10 {
            for (who, asks) in acting.puts_down(step, &things) {
                told.extend(things.hear(who, &asks, &mut raid).unwrap());
            }
            told.extend(things.step(&mut raid).unwrap());
        }
        let stash = &things.pack(1).unwrap().stash;
        let left = PUTS_DOWN.map(|slot| stash.worn(slot).is_some());
        assert_eq!(left, [false; 2]);
        let looks = |(_, answer): &&_| matches!(answer, crate::loot::Answer::Looks { who: 1, .. });
        assert_eq!(told.iter().filter(looks).count(), 2);
    }

    /// Three of them, who follow somebody who runs, and one enemy who does not get far.
    #[test]
    fn they_stay_with_whoever_plays_and_fight() {
        let (friends, mut acting) = Acting::new(9, None, 0.0).unwrap();
        assert_eq!(friends.len(), 3);
        assert_ne!(friends[0].1.worn.looks, friends[1].1.worn.looks);
        let raid = Raid::new(test_room(1), 1, &Loadout::default());
        let mut raid = acting.join(raid, 90.0).unwrap();
        let walk = Command {
            forward: 1,
            yaw: Turn::from_degrees(90.0),
            ..Command::default()
        };
        for _ in 0..600 {
            let mut commands = Commands::default();
            commands[0] = Some(walk);
            acting.command(&raid, 0, &mut commands);
            raid.step_all(&commands);
        }
        let players = &raid.state().players;
        for who in 1..4 {
            let away = players[who].position - players[0].position;
            assert!(away.length() < RUNS, "{who} is {away:?} away");
        }
    }
}
