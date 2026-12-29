//! What becomes of a party: kills, deaths, and the ways out.

use backup_sim::STEP_RATE;
use backup_sim::level::rooms::{carpathia, dam, factory, forest, moor, test_room};
use backup_sim::party::Out;
use backup_sim::player::BODY;
use backup_sim::protocol::{By, Change, Command, Event};
use backup_sim::raid::{Flood, Hunt, Raid, Wave};

use crate::people::*;

#[test]
fn all_begin_beside_each_other_on_every_map() {
    let maps = [test_room, factory, forest, dam, moor, carpathia];
    for (number, map) in maps.into_iter().enumerate() {
        let level = map(3);
        let raid = Raid::new(level, 3, &loadout(20));
        let raid = (0..3).fold(raid, |raid, _| raid.with_player(&loadout(20)));
        let places: Vec<_> = (raid.state().players.iter())
            .map(|(_, one)| one.player.position)
            .collect();
        assert_eq!(places.len(), 4);
        for (i, one) in places.iter().enumerate() {
            assert!(!BODY.is_stuck(raid.level(), *one), "{number}: {i}");
            for other in &places[..i] {
                let apart = (*one - *other).length();
                assert!((0.8..8.0).contains(&apart), "{number}: {places:?}");
            }
        }
    }
}

/// A wave that is over after so many kills, of enemies who do nothing.
fn hunt(players: usize, kills: u16) -> Raid {
    let wave = Wave {
        hunt: Some(Hunt { kills, most: 4 }),
        ..Wave::at_once(vec![dummy(); 4])
    };
    let flood = Flood {
        who: vec![dummy()],
        every: 600,
    };
    let raid = party(players).with_waves(vec![wave]);
    raid.with_flood(flood, STEP_RATE * 30)
}

/// This player kills one who is alive.
fn kill(raid: &mut Raid, who: u8) -> Vec<backup_sim::protocol::Told> {
    let alive = raid.state().enemies.iter().position(|one| {
        let one = one.as_ref();
        one.is_some_and(|one| !one.is_dead())
    });
    let victim = alive.expect("somebody is there");
    let mut told = Vec::new();
    for step in 0..STEP_RATE * 5 {
        let near = raid.state().players[who].position;
        raid.put_enemy(victim, at(near.x + 4.0 + f32::from(who), near.z - 6.0));
        let aims = look(raid, who, raid.state().enemies[victim].unwrap().middle());
        let fire = step % 10 == 5;
        told.extend(raid.step_all(&only(who, Command { fire, ..aims })));
        if raid.state().enemies[victim].unwrap().is_dead() {
            return told;
        }
    }
    panic!("nobody died");
}

#[test]
fn a_wave_is_over_after_the_kills_of_all_and_each_has_their_own() {
    let mut raid = hunt(3, 3);
    watch(&mut raid, &STILL, 10);
    assert_eq!(raid.state().kills_left, Some(3));
    for who in 0..3 {
        let told = kill(&mut raid, who);
        for other in 0..3 {
            let own = usize::from(other == who);
            assert_eq!(count(&told, other, killed), own, "{who}: {other}");
        }
        let left = 2 - u16::from(who);
        assert_eq!(raid.state().kills_left, Some(left));
    }
    let told = watch(&mut raid, &STILL, STEP_RATE * 4);
    assert!(told.iter().any(|told| told.event == Event::PortalOpened));
}

#[test]
fn whoever_leaves_does_so_alone_and_it_stays_open_for_the_others() {
    let mut raid = hunt(3, 1);
    watch(&mut raid, &STILL, 10);
    kill(&mut raid, 1);
    watch(&mut raid, &STILL, STEP_RATE * 4);
    let portal = raid.state().portals[0].expect("it is open");
    raid.put_player(2, portal.position);
    let told = watch(&mut raid, &STILL, 1);
    let escaped = |event: &Event| *event == Event::Escaped;
    assert_eq!(count(&told, 2, escaped), 1);
    let out = |raid: &Raid, who| raid.state().players.get(who).unwrap().out;
    assert_eq!(out(&raid, 2), Some(Out::Escaped));
    assert!(!raid.is_over() && raid.state().is_open());
    // The body is gone with them, and does nothing any more.
    let forward = Command {
        forward: 1,
        ..Command::default()
    };
    let told = watch(&mut raid, &only(2, forward), 60);
    assert_eq!(count(&told, 2, |_| true), 0);
    raid.put_player(0, portal.position);
    watch(&mut raid, &STILL, 1);
    assert_eq!(out(&raid, 0), Some(Out::Escaped));
    // The last one misses it. It goes on for them until they are dead.
    let told = watch(&mut raid, &STILL, STEP_RATE * 32);
    let has = |event| told.iter().any(|told| told.event == event);
    assert!(has(Event::PortalClosed) && has(Event::FloodComes));
    assert!(!raid.is_over());
    raid.give_up(1);
    assert!(raid.is_over());
    let step = raid.state().step;
    assert!(watch(&mut raid, &STILL, 60).is_empty());
    assert_eq!(raid.state().step, step + 60);
}

#[test]
fn a_shot_hurts_a_friend_and_a_blow_does_not() {
    let mut raid = party(2);
    raid.put_player(0, at(10.0, 50.0));
    raid.put_player(1, at(10.0, 45.0));
    let aims = look(
        &raid,
        0,
        at(10.0, 45.0) + backup_sim::utils::vec3::Vec3::new(0.0, 1.2, 0.0),
    );
    watch(&mut raid, &STILL, 10);
    let fires = Command { fire: true, ..aims };
    let mut told = watch(&mut raid, &only(0, fires), 1);
    told.extend(watch(&mut raid, &STILL, 10));
    assert_eq!(count(&told, 1, hurt), 1, "{told:?}");
    let by = told.iter().find_map(|told| match told.event {
        Event::Hurt { by, .. } => Some(by),
        _ => None,
    });
    assert_eq!(by, Some(By::Player(0)));
    assert!(!raid.state().players[1].health.is_whole());
    assert!(raid.state().players[0].health.is_whole());
    raid.put_player(1, at(10.0, 49.2));
    let strikes = Command {
        strike: true,
        ..aims
    };
    let told = watch(&mut raid, &only(0, strikes), 60);
    assert_eq!(count(&told, 0, |event| *event == Event::Swung), 1);
    assert_eq!(count(&told, 1, hurt), 0);
}

#[test]
fn one_is_dead_and_the_others_go_on() {
    let mut raid = hunt(2, 2);
    watch(&mut raid, &STILL, 10);
    // It takes a few shots of the other one.
    raid.put_player(1, at(10.0, 46.0));
    raid.put_player(0, at(10.0, 50.0));
    for step in 0..200 {
        let to = raid.state().players[1].eye();
        let fire = step % 10 == 5;
        let aims = look(&raid, 0, to);
        raid.step_all(&only(0, Command { fire, ..aims }));
    }
    assert!(raid.state().players[1].health.is_dead());
    assert!(!raid.is_over());
    let lies = raid.state().players[1].position;
    let forward = Command {
        forward: 1,
        fire: true,
        ..Command::default()
    };
    let told = watch(&mut raid, &only(1, forward), 60);
    assert_eq!(count(&told, 1, |_| true), 0);
    assert_eq!(raid.state().players[1].position, lies);
    // Nobody can do anything for them any more, or walk into them.
    let medicine = backup_sim::health::Medicine {
        heals: 50,
        mends: true,
        takes: 10,
    };
    assert!(!raid.change(1, &Change::Treat(medicine)));
    kill(&mut raid, 0);
    kill(&mut raid, 0);
    let told = watch(&mut raid, &STILL, STEP_RATE * 4);
    assert!(told.iter().any(|told| told.event == Event::PortalOpened));
}

#[test]
fn friends_make_way_but_nobody_blocks_a_door() {
    let mut raid = party(2);
    raid.put_player(0, at(10.0, 50.0));
    raid.put_player(1, at(10.0, 48.0));
    let forward = Command {
        forward: 1,
        ..Command::default()
    };
    watch(&mut raid, &only(0, forward), STEP_RATE * 3);
    let places = [0, 1].map(|who| raid.state().players[who].position);
    assert!(places[0].z < 46.0, "{places:?}");
    // And they do not stay in each other.
    raid.put_player(0, places[1]);
    raid.put_player(
        0,
        places[1] + backup_sim::utils::vec3::Vec3::new(0.1, 0.0, 0.0),
    );
    watch(&mut raid, &STILL, 60);
    let [one, other] = [0, 1].map(|who| raid.state().players[who].position);
    assert!((one - other).length() > 0.55, "{one:?} {other:?}");
}

#[test]
fn everybody_has_their_own_things() {
    let mut raid = party(2);
    raid.change(1, &Change::Burden(30_000));
    raid.change(
        1,
        &Change::Restock {
            magazines: Vec::new(),
            shells: [0; backup_sim::player::KINDS],
            inside: [None; 2],
            chambers: [None; 2],
        },
    );
    let rounds = |raid: &Raid, who| {
        let loaded = raid.state().players[who].hands.loaded(0).unwrap();
        loaded.magazine.map_or(0, |magazine| magazine.rounds)
    };
    assert!(rounds(&raid, 0) > 0 && rounds(&raid, 1) == 0);
    assert!(!raid.change(3, &Change::Burden(0)), "there is nobody");
    let forward = Command {
        forward: 1,
        ..Command::default()
    };
    let mut both = only(0, forward);
    both[1] = Some(forward);
    raid.put_player(0, at(10.0, 50.0));
    raid.put_player(1, at(15.0, 50.0));
    watch(&mut raid, &both, 120);
    let [one, other] = [0, 1].map(|who| raid.state().players[who].position.z);
    assert!(one < other, "the other one carries much: {one} {other}");
}
