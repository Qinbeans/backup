//! For whom of several players an enemy goes.

use backup_sim::STEP_RATE;
use backup_sim::enemies::{Attack, Foe, Kind, Mood, Role, Spray, Stalks};
use backup_sim::protocol::{By, Command, Event};
use backup_sim::raid::{Flood, Raid, Roamer, Roamers, Wave};
use backup_sim::utils::vec3::Vec3;

use crate::people::*;

fn foe(raid: &Raid, number: usize) -> Foe {
    raid.state().enemies[number].unwrap().foe()
}

/// The first player behind the wall, and the second in front of it.
fn apart() -> Raid {
    let mut raid = party(2);
    raid.put_player(0, at(10.0, 50.0));
    raid.put_player(1, at(10.0, 20.0));
    raid
}

#[test]
fn it_goes_for_whom_it_sees() {
    for (places, seen) in [([50.0, 20.0], 1), ([20.0, 50.0], 0)] {
        let mut raid = party(2);
        for (who, z) in (0..).zip(places) {
            raid.put_player(who, at(10.0, z));
        }
        let mut raid = raid.with_enemy_at(gunner(), at(10.0, 8.0), SOUTH);
        let told = watch(&mut raid, &STILL, STEP_RATE * 4);
        assert_eq!(foe(&raid, 0), Foe::Player(seen));
        assert!(count(&told, seen, hurt) > 0, "{seen}");
        assert_eq!(count(&told, 1 - seen, hurt), 0);
    }
}

#[test]
fn it_goes_for_whom_it_hears() {
    // It looks away from both.
    let mut raid =
        apart().with_enemy_at(gunner(), at(10.0, 5.0), backup_sim::utils::angle::Turn(0));
    raid.put_player(1, at(20.0, 12.0));
    let told = watch(&mut raid, &STILL, 20);
    assert_eq!(count(&told, 1, hurt), 0);
    let fires = Command {
        fire: true,
        ..Command::default()
    };
    watch(&mut raid, &only(1, fires), 12);
    assert_eq!(foe(&raid, 0), Foe::Player(1));
    assert_ne!(raid.state().enemies[0].unwrap().mood, Mood::Standing);
}

#[test]
fn of_two_in_sight_it_takes_the_nearer_one() {
    let mut raid = party(2);
    raid.put_player(0, at(10.0, 22.0));
    raid.put_player(1, at(14.0, 12.0));
    let mut raid = raid.with_enemy_at(gunner(), at(11.0, 4.0), SOUTH);
    watch(&mut raid, &STILL, 60);
    assert_eq!(foe(&raid, 0), Foe::Player(1));
}

#[test]
fn it_turns_on_whoever_hits_it_and_does_not_go_to_and_fro() {
    let mut raid = party(2);
    raid.put_player(0, at(10.0, 16.0));
    raid.put_player(1, at(14.0, 18.0));
    let tough = Kind {
        health: backup_sim::health::Health::new([500; 6], gunner().health.armour),
        ..gunner()
    };
    let mut raid = raid.with_enemy_at(tough, at(11.0, 4.0), SOUTH);
    watch(&mut raid, &STILL, 60);
    assert_eq!(foe(&raid, 0), Foe::Player(0));
    let middle = |raid: &Raid| raid.state().enemies[0].unwrap().middle();
    // Both shoot at it all the time.
    let (mut turns, mut last) = (0, foe(&raid, 0));
    for step in 0..STEP_RATE * 6 {
        let mut all = STILL;
        for who in 0..2 {
            let fire = step % 20 < 2;
            all[usize::from(who)] = Some(Command {
                fire,
                ..look(&raid, who, middle(&raid))
            });
        }
        raid.step_all(&all);
        turns += u32::from(foe(&raid, 0) != last);
        last = foe(&raid, 0);
        if step == 40 {
            assert_eq!(last, Foe::Player(1), "it was hit by them");
        }
    }
    assert!((1..=4).contains(&turns), "{turns}");
}

#[test]
fn it_goes_for_the_next_one_when_the_first_is_dead_or_gone() {
    for gives_up in [false, true] {
        let mut raid = party(2);
        raid.put_player(0, at(10.0, 12.0));
        raid.put_player(1, at(14.0, 20.0));
        let deadly = Kind {
            attack: Attack {
                damage: 60,
                ..gunner().attack
            },
            ..gunner()
        };
        let mut raid = raid.with_enemy_at(deadly, at(11.0, 4.0), SOUTH);
        watch(&mut raid, &STILL, 40);
        assert_eq!(foe(&raid, 0), Foe::Player(0));
        if gives_up {
            raid.give_up(0);
        }
        let told = watch(&mut raid, &STILL, STEP_RATE * 20);
        assert!(!raid.state().players.get(0).unwrap().is_there());
        assert_eq!(foe(&raid, 0), Foe::Player(1));
        assert!(count(&told, 1, hurt) > 0, "{gives_up}");
        assert!(raid.is_over());
    }
}

/// All who come in a wave and in the flood are shared out among those who are there.
#[test]
fn nobody_has_all_of_them() {
    let come = vec![dummy(); 8];
    let flood = Flood {
        who: vec![dummy()],
        every: 10,
    };
    let mut raid = party(4)
        .with_waves(vec![Wave {
            lasts: 60,
            ..Wave::at_once(come)
        }])
        .with_flood(flood, 60);
    let shares = |raid: &Raid, from: usize, to: usize| {
        let mut shares = [0; 4];
        for one in raid.state().enemies[from..to].iter().flatten() {
            if let Foe::Player(who) = one.foe() {
                shares[usize::from(who)] += 1;
            }
        }
        shares
    };
    watch(&mut raid, &STILL, 5);
    assert_eq!(shares(&raid, 0, 8), [2; 4]);
    // The dead have no share.
    raid.give_up(2);
    watch(&mut raid, &STILL, STEP_RATE * 6);
    let shares = shares(&raid, 8, 16);
    assert_eq!(shares[2], 0, "{shares:?}");
    assert!([0, 1, 3].iter().all(|who| shares[*who] >= 2), "{shares:?}");
}

/// Whoever comes appears out of sight of everybody.
#[test]
fn nobody_appears_before_the_eyes_of_another_player() {
    for seed in 0..12 {
        let raid = Raid::new(hall(), seed, &loadout(20)).with_player(&loadout(20));
        let mut raid = raid.with_waves(vec![Wave::at_once(vec![dummy(); 2])]);
        // Behind the wall are only some places, and most of them are in sight of the other one.
        raid.put_player(1, at(5.0, 22.0));
        watch(&mut raid, &STILL, 1);
        let now = raid.state();
        for one in now.enemies.iter().flatten() {
            let head = one.position + Vec3::new(0.0, 1.6, 0.0);
            let eyes = [0, 1].map(|who| now.players[who].eye());
            let near = eyes.map(|eye| (eye - head).length());
            assert!(near.iter().all(|away| *away > 3.0), "{seed}: {near:?}");
        }
    }
}

#[test]
fn a_blow_hurts_only_whom_it_is_meant_for() {
    let mut raid = party(2);
    raid.put_player(0, at(10.0, 12.0));
    raid.put_player(1, at(10.7, 12.0));
    let mut raid = raid.with_enemy_at(brawler(), at(10.0, 9.0), SOUTH);
    let told = watch(&mut raid, &STILL, STEP_RATE * 6);
    let Foe::Player(who) = foe(&raid, 0) else {
        panic!("it is after an enemy");
    };
    assert!(count(&told, who, hurt) > 1);
    assert_eq!(count(&told, 1 - who, hurt), 0);
}

#[test]
fn whoever_is_in_the_way_of_a_shot_is_hit_by_it() {
    let mut raid = party(2);
    raid.put_player(0, at(10.0, 12.0));
    raid.put_player(1, at(30.0, 40.0));
    let mut raid = raid.with_enemy_at(gunner(), at(10.0, 4.0), SOUTH);
    let mut told = Vec::new();
    while raid.state().enemies[0].unwrap().mood != Mood::WindingUp {
        told.extend(raid.step_all(&STILL));
    }
    // They step in between just then.
    raid.put_player(1, at(10.0, 9.0));
    let told = watch(&mut raid, &STILL, 45);
    assert_eq!(count(&told, 1, hurt), 2, "{told:?}");
    assert_eq!(count(&told, 0, hurt), 0);
    let by = told.iter().find_map(|told| match told.event {
        Event::Hurt { by, .. } => Some(by),
        _ => None,
    });
    assert_eq!(by, Some(By::Enemy(0)));
}

#[test]
fn fire_burns_every_player_in_it() {
    let burner = Kind {
        startled: 1,
        attack: Attack {
            reach: 5.0,
            wind_up: 20,
            hits: None,
            spray: Some(Spray {
                reach: 6.0,
                lasts: 60,
                every: 10,
                wide: 0.9,
                turns: 100,
            }),
            ..gunner().attack
        },
        ..gunner()
    };
    let mut raid = party(3);
    raid.put_player(0, at(10.0, 12.0));
    raid.put_player(1, at(10.8, 12.0));
    raid.put_player(2, at(16.0, 9.0));
    let mut raid = raid.with_enemy_at(burner, at(10.0, 8.0), SOUTH);
    let told = watch(&mut raid, &STILL, 90);
    assert!(count(&told, 0, hurt) >= 3 && count(&told, 1, hurt) >= 3);
    assert_eq!(count(&told, 2, hurt), 0);
}

/// The first player never moves. The second walks away from beside them, and whoever hunts
/// goes after that trail.
#[test]
fn footprints_of_any_player_are_followed() {
    let hunter = Kind {
        stalks: Some(Stalks {
            role: Role::Hunter,
            notices: 120,
            hears_shots: 300,
            leaves_after: 3,
            speed: 900,
            holds: 30,
            reloads: 150,
        }),
        sees: 8.0,
        sees_in_dark: false,
        hears: 1.0,
        ..gunner()
    };
    let who = vec![Roamer {
        kind: hunter,
        party: 0,
        holds: false,
    }];
    // In a hall there is no place as far away as those want to have, so only the first one is there.
    let mut raid = party(2)
        .with_enemy_at(hunter, at(20.0, 56.0), SOUTH)
        .with_roamers(Roamers::new(who, 0));
    raid.put_player(0, at(2.0, 2.0));
    raid.put_player(1, at(20.0, 54.0));
    raid.put_enemy(0, at(38.0, 58.0));
    let walks = Command {
        forward: 1,
        ..Command::default()
    };
    // North, to the wall.
    watch(&mut raid, &only(1, walks), STEP_RATE * 9);
    raid.put_player(1, at(3.0, 28.0));
    raid.put_enemy(0, at(20.0, 57.0));
    let mut nearest = f32::MAX;
    for _ in 0..STEP_RATE * 25 {
        raid.step_all(&STILL);
        let hunter = raid.state().enemies[0].unwrap().position;
        nearest = nearest.min((hunter - at(20.0, 27.0)).length());
        if nearest < 4.0 {
            break;
        }
    }
    assert!(nearest < 4.0, "{nearest}");
    assert_eq!(foe(&raid, 0), Foe::Player(1));
}
