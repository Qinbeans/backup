//! The same seed and commands give the same raid, bit for bit.

use backup_sim::level::rooms::test_room;
use backup_sim::player::{Action, BODY, Loadout, Magazine, Magazines, Recoil, Reload, Weapon};
use backup_sim::protocol::{Command, Event};
use backup_sim::raid::Raid;
use backup_sim::utils::angle::Turn;
use backup_sim::utils::rng::Rng;

/// Ten minutes.
const STEPS: usize = 60 * 600;

const MAGAZINE: Magazine = Magazine {
    kind: 0,
    holds: 15,
    rounds: 15,
};

/// One that can be fired, and one that can only be held.
fn loadout() -> Loadout {
    let action = Action {
        magazine: MAGAZINE,
        between_shots: 9,
        recoil: Recoil {
            up: 250,
            side: 60,
            recover: 11,
        },
        spread: [400, 30],
        reload: Reload {
            magazine_out: 30,
            magazine_in: 42,
            slide_forward: 18,
            check: 60,
        },
    };
    Loadout {
        weapons: [
            Some(Weapon {
                aim_steps: 12,
                action: Some(action),
            }),
            Some(Weapon {
                aim_steps: 24,
                action: None,
            }),
        ],
        magazines: Magazines::new([MAGAZINE; 8]),
    }
}

/// Somebody who keeps changing their mind.
fn commands(seed: u64) -> Vec<Command> {
    let mut rng = Rng::new(seed);
    let mut command = Command::default();
    let mut turning = 0;
    (0..STEPS)
        .map(|_| {
            if rng.below(40) == 0 {
                command.forward = rng.below(3) as i8 - 1;
                command.right = rng.below(3) as i8 - 1;
                command.aiming = rng.below(2) == 0;
                command.weapon = rng.below(3) as u8;
                command.reload = rng.below(4) == 0;
                command.pitch = Turn(rng.below(16000) as u16).turned(-8000);
                turning = rng.below(800) as i16 - 400;
            }
            command.fire = rng.below(30) == 0;
            command.yaw = Turn(command.yaw.0.wrapping_add_signed(turning));
            command
        })
        .collect()
}

/// The checksum after every step, and everything that happened.
fn play(seed: u64, commands: &[Command]) -> (Vec<u64>, Vec<Event>) {
    let mut raid = Raid::new(test_room(seed), seed, &loadout());
    let mut events = Vec::new();
    let sums = commands
        .iter()
        .map(|command| {
            events.extend(raid.step(command));
            let player = raid.snapshot().player;
            assert!(
                !BODY.is_stuck(raid.level(), player.position),
                "stuck: {player:?}"
            );
            raid.snapshot().checksum()
        })
        .collect();
    (sums, events)
}

#[test]
fn same_seed_and_commands_give_the_same_raid() {
    for seed in 0..5 {
        let commands = commands(seed);
        let (sums, events) = play(seed, &commands);
        assert_eq!(
            (&sums, &events),
            (&play(seed, &commands).0, &play(seed, &commands).1)
        );
        let steps = |e: &&Event| matches!(e, Event::Footstep { .. });
        assert!(events.iter().filter(steps).count() > 100, "hardly walked");
        let count = |wanted: fn(&Event) -> bool| events.iter().filter(|e| wanted(e)).count();
        assert!(count(|e| matches!(e, Event::Bumped { .. })) > 0);
        assert!(count(|e| matches!(e, Event::Fired { .. })) > 30);
        assert!(count(|e| matches!(e, Event::Handled { .. })) > 10);
    }
}

#[test]
fn another_seed_or_command_gives_another_raid() {
    let commands = commands(1);
    let last = |seed, commands: &[Command]| *play(seed, commands).0.last().unwrap();
    let usual = last(1, &commands);
    assert_ne!(usual, last(2, &commands), "another seed");
    let mut other = commands.clone();
    // An eighth of a turn: a quarter could be made up for by the other keys.
    other[100].yaw.0 ^= 0x2000;
    other[100].forward = 1;
    assert_ne!(usual, last(1, &other), "one other command");
}

/// Pinned, so that a compiler, a machine or an optimised build that rounds otherwise is
/// noticed. A deliberate change of the rules or the room changes it too: update it then.
#[test]
fn is_the_same_in_every_build() {
    let (sums, events) = play(1, &commands(1));
    let hits = events.iter().filter_map(|event| match event {
        Event::Fired { hit, .. } => Some([hit.at.x, hit.at.y, hit.at.z]),
        _ => None,
    });
    let hits = hits.flatten().fold(0, |sum: u64, at| {
        sum.rotate_left(5) ^ u64::from(at.to_bits())
    });
    assert_eq!(
        (sums.last(), hits),
        (Some(&12_173_841_117_278_087_314), 7_958_098_364_556_762_709)
    );
}
