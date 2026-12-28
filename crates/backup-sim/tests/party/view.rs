//! What one player gets to know of a raid.

use backup_sim::level::{Block, Level};
use backup_sim::protocol::{Command, Event};
use backup_sim::raid::Raid;
use backup_sim::utils::vec3::Vec3;

use crate::people::*;

/// A long land with a wall in the middle.
fn land() -> Raid {
    let mut level = Level::filled([40, 12, 400], Block::Air);
    level.fill([0; 3], [40, 1, 400], Block::Grass);
    level.fill([0, 1, 200], [36, 12, 201], Block::Concrete);
    level.spawn = at(5.0, 190.0);
    let raid = Raid::new(level, 1, &loadout(20)).with_player(&loadout(20));
    let mut raid = raid
        .with_enemy_at(dummy(), at(5.0, 120.0), SOUTH)
        .with_enemy_at(dummy(), at(5.0, 20.0), SOUTH);
    raid.put_player(1, at(5.0, 80.0));
    raid
}

#[test]
fn enemies_are_shown_to_whoever_sees_them() {
    let raid = land();
    let shown = |who: u8| raid.view(who).enemies.map(|one| one.is_some());
    // The wall is between the two players, and one enemy is on either side of it.
    assert_eq!(shown(0)[..2], [true, false]);
    assert_eq!(shown(1)[..2], [false, true]);
    // Everybody knows of their friends.
    assert_eq!(raid.view(0).players[0], raid.state().players[0]);
    assert!(raid.view(0).players.get(1).is_some());
    // The raid itself is as it was.
    assert!(raid.state().enemies[1].is_some());
}

#[test]
fn whoever_is_near_is_known_even_behind_a_wall() {
    let mut raid = land();
    raid.put_player(1, at(5.0, 104.0));
    raid.put_enemy(1, at(5.0, 96.0));
    assert!(raid.view(1).enemies[1].is_some());
}

#[test]
fn the_dead_see_what_the_others_see() {
    let mut raid = land();
    raid.give_up(0);
    assert!(raid.view(0).enemies[1].is_some());
}

#[test]
fn events_go_to_whoever_sees_who_did_it() {
    let mut raid = land();
    let forward = Command {
        forward: 1,
        ..Command::default()
    };
    let told = watch(&mut raid, &only(1, forward), 60);
    let step = told.iter().find(|told| {
        let is_step = matches!(told.event, Event::Footstep { .. });
        is_step && told.who == Some(1)
    });
    let step = step.expect("they walk");
    assert!(raid.is_for(0, step), "friends are always heard of");
    let of_enemy = |who| backup_sim::protocol::Told {
        who: None,
        event: Event::Enemy {
            who,
            at: Vec3::ZERO,
            did: backup_sim::protocol::Did::Noticed,
        },
    };
    assert!(raid.is_for(0, &of_enemy(0)) && !raid.is_for(0, &of_enemy(1)));
    assert!(raid.is_for(1, &of_enemy(1)) && !raid.is_for(1, &of_enemy(5)));
}
