//! The same seed and commands give the same raid, with any number of players.

use backup_sim::level::rooms::test_room;
use backup_sim::player::Posture;
use backup_sim::protocol::{Command, Commands, Event};
use backup_sim::raid::{Flood, Raid, Wave};
use backup_sim::utils::angle::Turn;
use backup_sim::utils::rng::Rng;

use crate::people::*;

/// Everybody does something else, and now and then somebody is not heard of.
fn commands(players: usize, seed: u64, steps: usize) -> Vec<Commands> {
    let mut rng = Rng::new(seed);
    let mut now: Commands = [None; 4];
    let mut gone = [0u32; 4];
    (0..steps)
        .map(|_| {
            for who in 0..players {
                gone[who] = gone[who].saturating_sub(1);
                if rng.below(500) == 0 {
                    gone[who] = rng.below(90);
                }
                let mut command = now[who].unwrap_or_default();
                if rng.below(30) == 0 {
                    command = Command {
                        forward: rng.below(3) as i8 - 1,
                        right: rng.below(3) as i8 - 1,
                        lean: rng.below(3) as i8 - 1,
                        sprint: rng.below(3) == 0,
                        jump: rng.below(5) == 0,
                        reload: rng.below(6) == 0,
                        strike: rng.below(8) == 0,
                        posture: match rng.below(5) {
                            0 => Posture::Prone,
                            1 => Posture::Crouching,
                            _ => Posture::Standing,
                        },
                        yaw: Turn(rng.below(1 << 16) as u16),
                        ..Command::default()
                    };
                }
                command.fire = rng.below(12) == 0;
                now[who] = Some(command);
            }
            let mut all = now;
            for (command, gone) in all.iter_mut().zip(gone) {
                if gone > 0 {
                    *command = None;
                }
            }
            all
        })
        .collect()
}

fn play(players: usize, seed: u64, commands: &[Commands]) -> (Raid, u64, usize) {
    let raid = Raid::new(test_room(seed), seed, &loadout(9));
    let raid = (1..players).fold(raid, |raid, _| raid.with_player(&loadout(9)));
    let wave = || Wave {
        lasts: 1200,
        ..Wave::at_once(vec![gunner(), brawler(), brawler()])
    };
    let flood = Flood {
        who: vec![gunner(), brawler()],
        every: 200,
    };
    let raid = raid.with_waves(vec![wave(), wave()]);
    let mut raid = raid.with_flood(flood, 300);
    let (mut sum, mut hurts) = (0u64, 0);
    for all in commands {
        let told = raid.step_all(all);
        hurts += told.iter().filter(|told| hurt(&told.event)).count();
        sum = sum.rotate_left(7) ^ raid.state().checksum();
        for (who, member) in raid.state().players.living() {
            let body = member.player.body();
            let is_stuck = body.is_stuck(raid.level(), member.player.position);
            assert!(!is_stuck, "{who} is stuck");
        }
    }
    (raid, sum, hurts)
}

#[test]
fn two_and_four_players_have_the_same_raid_every_time() {
    for players in [2, 4] {
        for seed in 0..3 {
            let commands = commands(players, seed, 4000);
            let (raid, sum, hurts) = play(players, seed, &commands);
            assert_eq!(sum, play(players, seed, &commands).1, "{players} {seed}");
            assert!(hurts > 3, "{players} {seed}: {hurts}");
            assert_eq!(raid.state().players.count(), players);
        }
    }
}

#[test]
fn every_player_matters() {
    let usual = commands(4, 7, 600);
    let (_, sum, _) = play(4, 7, &usual);
    for who in 0..4 {
        let mut other = usual.clone();
        for all in &mut other[300..340] {
            all[who] = Some(Command {
                forward: 1,
                yaw: Turn(9000 * (who as u16 + 1)),
                ..Command::default()
            });
        }
        assert_ne!(sum, play(4, 7, &other).1, "{who}");
    }
}

/// Pinned like the raids of one player in `repeatable.rs`.
#[test]
fn a_party_is_the_same_in_every_build() {
    let commands = commands(4, 1, 3000);
    let (_, sum, _) = play(4, 1, &commands);
    assert_eq!(sum, 10_517_908_527_224_910_375);
}

/// Alone it does not matter which way a step is asked for.
#[test]
fn a_party_of_one_is_a_raid_alone() {
    let new = || {
        let raid = Raid::new(hall(), 5, &loadout(20));
        raid.with_enemy_at(gunner(), at(12.0, 40.0), SOUTH)
    };
    let (mut one, mut other) = (new(), new());
    for step in 0..600u32 {
        let command = Command {
            forward: (step / 50 % 3) as i8 - 1,
            fire: step % 40 == 0,
            ..Command::default()
        };
        let told = one.step_all(&[Some(command), None, None, None]);
        let events: Vec<Event> = told.into_iter().map(|told| told.event).collect();
        assert_eq!(events, other.step(&command));
        assert_eq!(one.state().checksum(), other.state().checksum());
    }
}
