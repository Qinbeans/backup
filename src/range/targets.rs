//! Targets that are shaped like people. To the rules they are enemies who have no mind: they are
//! hit, hurt and killed like any other, and what moves them is here.

use anyhow::{Context, Result};
use backup_sim::STEP;
use backup_sim::enemies::{Enemy, Kind, Mood};
use backup_sim::raid::Raid;
use backup_sim::utils::angle::Turn;

use super::lane;
use crate::content::cast::Cast;
use crate::content::pack;

/// Steps for which one is seen to flinch.
const FLINCHES: u64 = 8;
/// Whoever is faster than this runs, in metres a second.
const RUNS: f32 = 2.0;

struct Target {
    kind: Kind,
    name: String,
    /// Where it stands.
    away: f32,
    across: f32,
    moves: Option<pack::Moves>,
    /// How far it has gone in all, in metres.
    went: f32,
    /// The step in which it was hit last.
    hit: u64,
}

/// All that there are, by their numbers in the rules.
pub struct Targets(Vec<Target>);

impl Target {
    /// Where it is now, how far across, and where it looks, in degrees.
    fn stands(&self) -> (f32, f32) {
        let Some(pack::Moves { to, .. }) = self.moves else {
            // At whoever shoots.
            return (self.across, -90.0);
        };
        let way = to - self.across;
        let along = self.went % (2.0 * way.abs());
        let goes = along < way.abs();
        let along = if goes { along } else { 2.0 * way.abs() - along };
        let is_right = goes == (way > 0.0);
        let facing = if is_right { 180.0 } else { 0.0 };
        (self.across + along * way.signum(), facing)
    }

    fn mood(&self) -> Mood {
        match self.moves {
            Some(moves) if moves.speed > RUNS => Mood::Hunting,
            Some(_) => Mood::Roaming,
            None => Mood::Standing,
        }
    }

    /// A new one, that nobody has hit yet.
    fn enemy(&self) -> Enemy {
        let (across, facing) = self.stands();
        let at = lane::place(self.away, across);
        let mut enemy = Enemy::new(self.kind, at, Turn::from_degrees(facing));
        enemy.mood = self.mood();
        enemy
    }
}

impl Targets {
    /// Which npcs those of a range are, by their numbers.
    pub fn cast(range: &pack::Range) -> Result<Cast> {
        let who: Vec<&str> = range.targets.iter().map(|one| one.npc.as_str()).collect();
        Cast::only(&who)
    }

    pub fn new(range: &pack::Range, cast: &Cast) -> Result<Self> {
        let kinds = cast.kinds().context("targets")?;
        let all = range.targets.iter().zip(kinds).enumerate();
        let all = all.map(|(who, (one, kind))| Target {
            kind,
            name: cast.npc(who).name.clone(),
            away: one.away,
            across: one.across,
            moves: one.moves,
            went: 0.0,
            hit: 0,
        });
        Ok(Self(all.collect()))
    }

    /// Have all of them stand there again as if nobody had hit them.
    pub fn set_up(&self, raid: &mut Raid) {
        let mut now = raid.snapshot();
        for (target, enemy) in self.0.iter().zip(&mut now.enemies) {
            *enemy = Some(target.enemy());
        }
        raid.show(&now);
    }

    /// What this one is called: by its armour.
    pub fn name(&self, who: u8) -> &str {
        self.0.get(usize::from(who)).map_or("", |one| &one.name)
    }

    pub fn is_hit(&mut self, who: u8, step: u64) {
        if let Some(target) = self.0.get_mut(usize::from(who)) {
            target.hit = step;
        }
    }

    /// After each step of the raid.
    pub fn step(&mut self, raid: &mut Raid) {
        let mut now = raid.snapshot();
        for (target, slot) in self.0.iter_mut().zip(&mut now.enemies) {
            let Some(enemy) = slot else { continue };
            if enemy.is_dead() {
                enemy.since = enemy.since.saturating_add(1);
                continue;
            }
            if target.hit > 0 && now.step < target.hit + FLINCHES {
                continue;
            }
            if enemy.is_flinching() || enemy.mood != target.mood() {
                // It goes on as before, with what is left of it.
                let mut anew = target.enemy();
                anew.health = enemy.health;
                anew.injuries = enemy.injuries;
                anew.steps = enemy.steps;
                *enemy = anew;
            }
            let Some(pack::Moves { speed, .. }) = target.moves else {
                continue;
            };
            let far = speed * STEP;
            target.went += far;
            enemy.steps += far / target.kind.strides[usize::from(speed > RUNS)];
            let (across, facing) = target.stands();
            enemy.position = lane::place(target.away, across);
            enemy.facing = Turn::from_degrees(facing);
        }
        raid.show(&now);
    }
}

#[cfg(test)]
mod tests {
    use backup_sim::protocol::{Command, Commands, Event};
    use backup_sim::utils::vec3::Vec3;

    use super::*;
    use crate::content::kit::{Gun, Kit};

    fn range() -> (Raid, Targets, pack::Range) {
        let range = pack::Range::load().unwrap();
        let kit = Kit {
            weapons: [Some(Gun::new("weapons/mk4")), None],
            ..Kit::default()
        };
        let mut raid = Raid::new(lane::level(&range.boards), 1, &kit.rules().unwrap());
        let targets = Targets::new(&range, &Targets::cast(&range).unwrap()).unwrap();
        targets.set_up(&mut raid);
        (raid, targets, range)
    }

    fn step(raid: &mut Raid, targets: &mut Targets, command: Command) -> Vec<Event> {
        let mut commands = Commands::default();
        commands[0] = Some(command);
        let told = raid.step_all(&commands);
        for one in &told {
            if let Event::Wounded { who, .. } = one.event {
                targets.is_hit(who, raid.state().step);
            }
        }
        targets.step(raid);
        told.into_iter().map(|told| told.event).collect()
    }

    #[test]
    fn they_do_nothing_but_what_they_are_told() {
        let (mut raid, mut targets, range) = range();
        let before = raid.snapshot();
        let mut furthest = vec![0.0f32; range.targets.len()];
        for _ in 0..1200 {
            let told = step(&mut raid, &mut targets, Command::default());
            assert!(
                told.iter()
                    .all(|event| !matches!(event, Event::Hurt { .. }))
            );
            for (who, far) in furthest.iter_mut().enumerate() {
                let enemy = raid.state().enemies[who].as_ref().unwrap();
                let was = before.enemies[who].as_ref().unwrap();
                *far = far.max((enemy.position - was.position).length());
                assert_eq!(enemy.health, was.health);
            }
        }
        for (one, far) in range.targets.iter().zip(furthest) {
            let wants = one.moves.map_or(0.0, |moves| (moves.to - one.across).abs());
            assert!((far - wants).abs() < 0.1, "{one:?} went {far}");
        }
        let player = &raid.state().players[0u8];
        assert_eq!(player.health, before.players[0u8].health);
    }

    /// By the rules of a raid: the armour wears, they die, and stand there new again.
    #[test]
    fn they_are_hit_like_anybody_and_stand_again() {
        let (mut raid, mut targets, range) = range();
        let who = (range.targets.iter()).position(|one| one.npc == "core:target_iv");
        let who = who.unwrap();
        let (mut wounds, mut stopped) = (0, 0);
        for i in 0..1500u32 {
            let enemy = raid.state().enemies[who].as_ref().unwrap();
            if enemy.is_dead() {
                break;
            }
            let eye = raid.state().players[0u8].eye();
            let to = enemy.position + Vec3::new(0.0, 1.2, 0.0) - eye;
            let command = Command {
                yaw: Turn::from_degrees(to.x.atan2(-to.z).to_degrees()),
                pitch: Turn::from_degrees(to.y.atan2(to.x.hypot(to.z)).to_degrees()),
                aiming: true,
                fire: i > 60 && i % 20 == 0,
                ..Command::default()
            };
            for event in step(&mut raid, &mut targets, command) {
                if let Event::Wounded {
                    who: hit, wound, ..
                } = event
                {
                    assert_eq!(usize::from(hit), who);
                    (wounds, stopped) = (wounds + 1, stopped + wound.stopped);
                }
            }
        }
        let enemy = raid.state().enemies[who].as_ref().unwrap();
        assert!(
            enemy.is_dead() && wounds > 1 && stopped > 0,
            "{wounds} {stopped}"
        );
        targets.set_up(&mut raid);
        let enemy = raid.state().enemies[who].as_ref().unwrap();
        assert!(!enemy.is_dead());
        assert_eq!(enemy.health, enemy.kind().health);
    }

    #[test]
    fn there_is_one_of_each_level_and_one_without() {
        let (_, targets, _) = range();
        let near = targets.0.iter().filter(|one| one.away == 15.0);
        let names: Vec<_> = near.map(|one| one.name.as_str()).collect();
        assert_eq!(names, ["Bare", "IIA", "IIIA", "III", "III+", "IV"]);
    }
}
