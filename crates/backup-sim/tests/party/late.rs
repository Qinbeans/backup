//! Commands that do not arrive, and players who are gone for a while.

use backup_sim::party::HOLDS_ON;
use backup_sim::protocol::{Command, Commands, Event};
use backup_sim::raid::Raid;
use backup_sim::utils::angle::Turn;

use crate::people::*;

const WALKS: Command = Command {
    forward: 1,
    ..match STILL[0] {
        Some(still) => still,
        None => panic!(),
    }
};

fn place(raid: &Raid, who: u8) -> f32 {
    raid.state().players[who].position.z
}

#[test]
fn a_few_missing_commands_change_nothing_for_whoever_goes_straight_on() {
    let run = |is_late: fn(u32) -> bool| {
        let mut raid = party(2);
        let walks = only(1, WALKS);
        for step in 0..200 {
            let mut commands = walks;
            if is_late(step) {
                commands[1] = None;
            }
            raid.step_all(&commands);
        }
        raid.step_all(&walks);
        raid.state().checksum()
    };
    let always = run(|_| false);
    assert_eq!(always, run(|step| step % 7 != 0));
    assert_eq!(
        always,
        run(|step| (100..100 + u32::from(HOLDS_ON)).contains(&step))
    );
    assert_ne!(always, run(|step| (100..130).contains(&step)));
}

#[test]
fn whoever_is_gone_stands_there_and_comes_back() {
    let mut raid = party(2);
    let looks = Command {
        yaw: Turn(3000),
        fire: true,
        ..WALKS
    };
    watch(&mut raid, &only(1, looks), 30);
    assert!(!raid.state().players.get(1).unwrap().is_away());
    let gone: Commands = [Some(Command::default()), None, None, None];
    watch(&mut raid, &gone, 60);
    let member = *raid.state().players.get(1).unwrap();
    assert!(member.is_away() && member.is_there());
    assert_eq!((member.wants.yaw, member.wants.fire), (Turn(3000), false));
    let stands = place(&raid, 1);
    let told = watch(&mut raid, &gone, 600);
    assert_eq!(place(&raid, 1), stands);
    assert_eq!(count(&told, 1, |_| true), 0);
    // The other one is not kept from anything.
    let mut walks = gone;
    walks[0] = Some(WALKS);
    let before = place(&raid, 0);
    watch(&mut raid, &walks, 60);
    assert!(place(&raid, 0) < before - 1.0);
    watch(&mut raid, &only(1, WALKS), 60);
    assert!(!raid.state().players.get(1).unwrap().is_away());
    assert!(place(&raid, 1) < stands - 1.0);
}

#[test]
fn whoever_is_gone_can_still_be_hurt() {
    let mut raid = party(2);
    raid.put_player(0, at(30.0, 50.0));
    raid.put_player(1, at(10.0, 14.0));
    let mut raid = raid.with_enemy_at(gunner(), at(10.0, 4.0), SOUTH);
    let gone: Commands = [Some(Command::default()), None, None, None];
    let told = watch(&mut raid, &gone, 300);
    assert!(count(&told, 1, hurt) > 0);
}

#[test]
fn a_scope_is_not_turned_on_by_missing_commands() {
    // Whatever is done once for each command is not done again for a missing one.
    let turn = Command {
        elevate: 1,
        fire: true,
        ..Command::default()
    };
    let mut raid = party(1);
    raid.step_all(&only(0, turn));
    raid.step_all(&[None; 4]);
    let wants = raid.state().players.get(0).unwrap().wants;
    assert_eq!((wants.elevate, wants.fire), (0, true));
    let told = watch(&mut raid, &[None; 4], 60);
    let fired = count(&told, 0, |event| matches!(event, Event::Fired { .. }));
    assert!((2..=4).contains(&fired), "for a moment it goes on: {fired}");
}
