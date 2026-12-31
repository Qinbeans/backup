//! The same seed and commands give the same raid, bit for bit.

use backup_sim::explosives::{Burst, GRENADES, Grenade, Grenades, Splinters};
use backup_sim::level::rooms::test_room;
use backup_sim::level::{BLOCK_SIZE, Block, Level};
use backup_sim::player::{
    Loading, Loadout, Magazine, Magazines, Mixed, Mode, Posture, Recoil, Round, Stage, Weapon,
};
use backup_sim::protocol::{Command, Event, Pace};
use backup_sim::raid::Raid;
use backup_sim::utils::angle::Turn;
use backup_sim::utils::rng::Rng;
use backup_sim::utils::vec3::Vec3;

/// Ten minutes.
const STEPS: usize = 60 * 600;

const MAGAZINE: Magazine = Magazine {
    kind: 0,
    holds: 15,
    rounds: 15,
    round: 0,
    mixed: Mixed::NONE,
    change: 100,
    raise: 100,
    id: None,
};

const BALL: Round = Round {
    kind: 0,
    pellets: 1,
    pattern: [0; 2],
    damage: 40,
    penetration: 20,
    kick: 100,
    speed: 360,
    noise: 36,
    muffled: false,
    slows: 1_300,
    traces: [0; 2],
    bursts: None,
};

/// One with a fuse, and one that goes off where it hits something. Neither hurts much, so that the raid
/// goes on.
fn grenades() -> Grenades {
    let one = |kind, wakes| Grenade {
        kind,
        burst: Burst {
            damage: 3,
            wide: 30,
            splinters: Splinters {
                count: 80,
                damage: 1,
                penetration: 10,
                reach: 100,
            },
        },
        fuse: 240,
        wakes,
        speed: 180,
    };
    let mut kinds = [None; GRENADES];
    (kinds[0], kinds[1]) = (Some(one(0, 0)), Some(one(1, 60)));
    let mut left = [0; GRENADES];
    (left[0], left[1]) = (40, 40);
    Grenades::new(kinds, left)
}

/// One that takes magazines, and one that takes shells.
fn loadout() -> Loadout {
    let automatic = Weapon {
        aim_steps: 12,
        draw: 27,
        stow: 21,
        magazine: MAGAZINE,
        loading: Loading::Magazines {
            out: 30,
            back_in: 42,
            slide_forward: 18,
        },
        selector: [Mode::Safe, Mode::Semi, Mode::Burst(3), Mode::Auto].map(Some),
        between_shots: 4,
        recoil: Recoil {
            up: 250,
            side: 60,
            recover: 11,
        },
        spread: [400, 30],
        rounds: [Some(BALL), None, None, None, None, None, None, None],
        check: 60,
        settings: 2,
        ranges: 1,
        finds: 0,
        seen: 150,
        grip: 0,
        barrel: 0,
        is_whole: true,
        swing: None,
        fold: Some(backup_sim::player::Fold {
            takes: 40,
            aim: 80,
            draw: 75,
            recoil: 160,
            spread: [110, 190],
        }),
        again: Some(backup_sim::player::Again {
            between_shots: 5,
            recoil: 130,
            spread: [130, 180],
        }),
        canted: Some(backup_sim::player::Canted {
            aim_steps: 9,
            spread: 60,
        }),
        magnifier: Some(backup_sim::player::Magnifier {
            aim: 120,
            spread: 80,
        }),
        grams: 2_400,
    };
    let pump = Weapon {
        aim_steps: 24,
        draw: 42,
        stow: 30,
        magazine: Magazine {
            kind: 0,
            holds: 5,
            rounds: 5,
            round: 0,
            mixed: Mixed::NONE,
            change: 100,
            raise: 100,
            id: None,
        },
        loading: Loading::Shells { each: 36, pump: 33 },
        selector: [Some(Mode::Pump), Some(Mode::Semi), None, None],
        rounds: [
            Some(Round {
                pellets: 9,
                pattern: [300; 2],
                ..BALL
            }),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
        ],
        ..automatic
    };
    Loadout {
        weapons: [Some(automatic), Some(pump)],
        magazines: Magazines::new([MAGAZINE; 8]),
        shells: std::array::from_fn(|kind| if kind == 0 { 60 } else { 0 }),
        grenades: grenades(),
        ..Loadout::default()
    }
}

/// Somebody who keeps changing their mind.
fn commands(seed: u64) -> Vec<Command> {
    let mut rng = Rng::new(seed);
    // Its own, so that a new key leaves the rest of what they do as it was.
    let mut sight = Rng::new(seed + 1000);
    let mut second = Rng::new(seed + 6000);
    let mut blows = Rng::new(seed + 4000);
    let mut grenades = Rng::new(seed + 9000);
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
                command.mode = rng.below(6) == 0;
                command.look_over = rng.below(6) == 0;
                command.count = rng.below(3) == 0;
                command.chamber = rng.below(8) == 0;
                command.adjust = sight.below(8) == 0;
                command.canted = second.below(3) == 0;
                command.magnifier = second.below(5) == 0;
                command.fold = sight.below(12) == 0;
                command.strike = blows.below(20) == 0 && !command.chamber;
                command.throw = grenades.below(25) == 0;
                command.choose = grenades.below(6) == 0;
                command.turn = match blows.below(30) {
                    0 => 1,
                    1 => -1,
                    _ => 0,
                };
                command.lean = rng.below(3) as i8 - 1;
                command.posture = match rng.below(6) {
                    0 => Posture::Prone,
                    1 => Posture::Crouching,
                    _ => Posture::Standing,
                };
                command.sprint = rng.below(3) == 0;
                command.jump = rng.below(4) == 0;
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
            let player = raid.snapshot().players[0];
            assert!(
                !player.body().is_stuck(raid.level(), player.position),
                "stuck: {player:?}"
            );
            let [x, y, z] = [0, 1, 2].map(|axis| player.eye()[axis]);
            let cell = [x, y, z].map(|at| (at / BLOCK_SIZE).floor() as i32);
            let around = raid.level().block(cell);
            assert!(!around.is_solid(), "the eye is in a wall: {player:?}");
            raid.snapshot().checksum()
        })
        .collect();
    (sums, events)
}

#[test]
fn same_seed_and_commands_give_the_same_raid() {
    // It takes so long that something mostly breaks it off.
    let (mut counted, mut folded, mut struck) = (false, false, false);
    let mut blasts = 0;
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
        assert!(count(|e| matches!(e, Event::Jumped)) > 5);
        assert!(
            count(|e| matches!(
                e,
                Event::Footstep {
                    pace: Pace::Runs,
                    ..
                }
            )) > 5
        );
        assert!(count(|e| matches!(e, Event::Fired { .. })) > 30);
        assert!(count(|e| matches!(e, Event::Struck { .. })) > 60);
        for wanted in [
            Stage::MagazineIn,
            Stage::Shell,
            Stage::Pump,
            Stage::Check,
            Stage::Chamber,
            Stage::Adjust,
            Stage::Cant,
        ] {
            let done = |e: &&Event| matches!(e, Event::Handled { stage } if *stage == wanted);
            assert!(events.iter().any(|e| done(&e)), "seed {seed}: {wanted:?}");
        }
        counted |= events.iter().any(|e| matches!(e, Event::Counted { .. }));
        let folds = |e: &Event| matches!(e, Event::Handled { stage } if *stage == Stage::Fold);
        folded |= events.iter().any(folds);
        struck |= events.contains(&Event::Swung);
        blasts += count(|e| matches!(e, Event::Exploded { .. }));
    }
    assert!(counted && folded && struck);
    assert!(blasts > 10, "{blasts} went off");
}

/// With a trigger that is pushed forward again by each shot. The gun begins on semi.
#[test]
fn a_trigger_that_is_held_gives_the_same_raid() {
    let commands: Vec<_> = commands(3)
        .into_iter()
        .take(600)
        .enumerate()
        .map(|(step, command)| Command {
            forward: command.forward,
            right: command.right,
            yaw: command.yaw,
            pitch: command.pitch,
            aiming: command.aiming,
            fire: step % 100 >= 40,
            ..Command::default()
        })
        .collect();
    let first = play(3, &commands);
    assert_eq!(first, play(3, &commands));
    let fired = first.1.iter().filter(|e| matches!(e, Event::Fired { .. }));
    // All that is in it, from less than two pulls.
    assert_eq!(fired.count(), 15);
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
        Event::Struck { hit } => Some([hit.at.x, hit.at.y, hit.at.z]),
        _ => None,
    });
    let hits = hits.flatten().fold(0, |sum: u64, at| {
        sum.rotate_left(5) ^ u64::from(at.to_bits())
    });
    assert_eq!(
        (sums.last(), hits),
        (Some(&3_529_615_901_722_276_942), 9_209_078_842_859_970_861)
    );
}

/// Behind the corner of a pillar one is safe, and still hits what is on the other side.
#[test]
fn one_can_shoot_round_a_corner_by_leaning() {
    let mut level = Level::filled([20, 6, 30], Block::Air);
    // The edge of it is just to the right of the eye.
    level.fill([0, 0, 10], [10, 6, 12], Block::Concrete);
    level.fill([8, 0, 0], [12, 6, 1], Block::Crate);
    level.spawn = Vec3::new(4.8, 0.0, 6.5);
    let shoot = |lean| {
        let mut raid = Raid::new(level.clone(), 1, &loadout());
        let aim = Command {
            aiming: true,
            lean,
            ..Command::default()
        };
        for _ in 0..40 {
            raid.step(&aim);
        }
        let mut events = raid.step(&Command { fire: true, ..aim });
        // It takes a moment to get there.
        for _ in 0..10 {
            events.extend(raid.step(&aim));
        }
        let hit = events.iter().find_map(|event| match event {
            Event::Struck { hit } => Some(hit.block),
            _ => None,
        });
        hit.unwrap()
    };
    assert_eq!(shoot(0), Block::Concrete);
    assert_eq!(shoot(-1), Block::Concrete);
    assert_eq!(shoot(1), Block::Crate);
}
