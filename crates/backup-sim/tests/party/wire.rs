//! A raid on its way to a player and back, and what becomes of nonsense.

use backup_sim::party::Ahead;
use backup_sim::player::Posture;
use backup_sim::protocol::{Command, Commands, Event, MOST_ENEMIES, Told};
use backup_sim::raid::Raid;
use backup_sim::utils::angle::Turn;
use backup_sim::utils::rng::Rng;
use backup_sim::wire::{self, Hears, MOST_COMMANDS, Sends, What};

use crate::people::*;

/// Anything that a client could send, sense or not.
fn anything(rng: &mut Rng) -> Command {
    let mut is = |of: u32| rng.below(of) == 0;
    let (sprint, jump, aiming, fire) = (is(3), is(5), is(3), is(2));
    let (mode, reload, look_over, count) = (is(9), is(9), is(9), is(9));
    let (chamber, adjust, canted, magnifier) = (is(9), is(9), is(9), is(9));
    let (fold, strike, light) = (is(9), is(9), is(2));
    let goggles = is(2);
    let (throw, choose, under) = (is(3), is(9), is(9));
    let mut any = |of: u32| rng.below(of);
    Command {
        forward: any(256) as u8 as i8,
        right: any(256) as u8 as i8,
        yaw: Turn(any(1 << 16) as u16),
        pitch: Turn(any(1 << 16) as u16),
        lean: any(256) as u8 as i8,
        posture: [Posture::Standing, Posture::Crouching, Posture::Prone][any(3) as usize],
        turn: any(256) as u8 as i8,
        elevate: any(256) as u8 as i8,
        weapon: any(256) as u8,
        sprint,
        jump,
        aiming,
        fire,
        mode,
        reload,
        look_over,
        count,
        chamber,
        adjust,
        canted,
        magnifier,
        fold,
        strike,
        light,
        goggles,
        throw,
        choose,
        under,
    }
}

fn fight() -> Raid {
    let raid = party(4).with_enemy_at(gunner(), at(8.0, 30.0), SOUTH);
    raid.with_enemy_at(brawler(), at(12.0, 36.0), SOUTH)
}

/// Lets everybody do anything, and calls `then` after each step. What they do goes over the wire too.
fn run(raid: &mut Raid, steps: u32, mut then: impl FnMut(&Raid, u32, Vec<Told>)) {
    let mut rng = Rng::new(7);
    for step in 1..=steps {
        let commands: Commands = std::array::from_fn(|_| {
            let bytes = wire::write_commands(step, &[anything(&mut rng)]);
            let (first, commands) = wire::read_commands(&bytes).unwrap();
            assert_eq!((first, commands.len()), (step, 1));
            Some(commands[0])
        });
        let told = raid.step_all(&commands);
        then(raid, step, told);
    }
}

#[test]
fn views_arrive_as_they_were_made() {
    let mut raid = fight();
    let mut ways: Vec<_> = (0..4u8).map(|_| (Sends::new(), Hears::new())).collect();
    run(&mut raid, 1500, |raid, step, _| {
        for (who, (sends, hears)) in (0u8..).zip(&mut ways) {
            // Everybody gets them at another pace, and one of them in fits and starts.
            let is_time = match who {
                3 => step % 97 < 3,
                who => step % (u32::from(who) + 1) == 0,
            };
            if is_time {
                let view = raid.view(who);
                let seen = hears.view(&sends.view(&view, step)).unwrap();
                assert_eq!(seen.done, step);
                assert!(*seen.view == view, "step {step} for {who}");
                let (own, theirs) = (&seen.view.players[who], &raid.state().players[who]);
                assert_eq!(own, theirs);
            }
        }
    });
}

#[test]
fn one_can_go_on_from_a_view_that_has_arrived() {
    let mut raid = fight();
    let (mut sends, mut hears) = (Sends::new(), Hears::new());
    let level = raid.level().clone();
    run(&mut raid, 200, |raid, step, _| {
        let seen = hears.view(&sends.view(&raid.view(2), step)).unwrap();
        let mut ahead = Ahead::new(&seen.view, 2, 1).unwrap();
        ahead.step(&level, &seen.view, &Command::default());
        assert_eq!(ahead.steps(), 1);
    });
}

#[test]
fn nothing_can_be_read_after_one_that_is_missing() {
    let mut raid = fight();
    let (mut sends, mut hears) = (Sends::new(), Hears::new());
    let mut next = |sends: &mut Sends| {
        raid.step_all(&STILL);
        sends.view(&raid.view(0), 0)
    };
    assert!(hears.view(&next(&mut sends)).is_some());
    let _lost = next(&mut sends);
    assert!(hears.view(&next(&mut sends)).is_none());
    assert!(hears.view(&next(&mut sends)).is_none());
    // Whoever comes back begins again, on both sides or only on this one.
    let mut sends = Sends::new();
    assert!(hears.view(&next(&mut sends)).is_some());
    let mut sends = Sends::new();
    assert!(hears.view(&next(&mut sends)).is_some());
    assert!(hears.view(&next(&mut sends)).is_some());
}

#[test]
fn everything_that_happens_arrives() {
    let mut raid = fight();
    let mut kinds = std::collections::BTreeSet::new();
    run(&mut raid, 1500, |raid, _, told| {
        let step = raid.state().step;
        let bytes = wire::write_told(step, &told);
        assert_eq!(wire::what(&bytes), Some(What::Told));
        let name = |told: &Told| format!("{:?}", told.event);
        kinds.extend(told.iter().map(|one| {
            let name = name(one);
            name[..name.find(' ').unwrap_or(name.len())].to_owned()
        }));
        assert_eq!(wire::read_told(&bytes), Some((step, told)));
    });
    assert!(kinds.len() >= 14, "too little happens: {kinds:?}");
}

#[test]
fn several_commands_go_together_and_none_is_impossible() {
    let mut rng = Rng::new(3);
    let commands: Vec<_> = (0..MOST_COMMANDS).map(|_| anything(&mut rng)).collect();
    let (first, read) = wire::read_commands(&wire::write_commands(9, &commands)).unwrap();
    assert_eq!((first, read.len()), (9, MOST_COMMANDS));
    for (one, was) in read.iter().zip(&commands) {
        assert_eq!((one.yaw, one.fire), (was.yaw, was.fire));
        assert!(one.weapon < 2 && one.forward == was.forward.signum());
        assert!((one.pitch.0 as i16).unsigned_abs() <= 1 << 14);
    }
    // Reading them again changes nothing.
    let again = wire::write_commands(9, &read);
    assert_eq!(wire::read_commands(&again).unwrap().1, read);
    // The keys of somebody who walks and looks around take next to nothing.
    let walks = |i: u16| Command {
        forward: 1,
        yaw: Turn(i * 90),
        ..Command::default()
    };
    let one = wire::write_commands(100_000, &[walks(1)]);
    let six: Vec<_> = (1..=6).map(walks).collect();
    let six = wire::write_commands(100_000, &six);
    assert!(one.len() <= 16 && six.len() <= 48, "{one:?} {six:?}");
    // More than there may be are left out, and refused if somebody says so anyway.
    let many = wire::write_commands(0, &[Command::default(); 200]);
    assert_eq!(wire::read_commands(&many).unwrap().1.len(), MOST_COMMANDS);
}

/// Messages of all kinds, one after the other.
fn messages() -> Vec<Vec<u8>> {
    let mut raid = fight();
    let mut sends = Sends::new();
    let mut all = Vec::new();
    run(&mut raid, 120, |raid, step, told| {
        if step % 20 == 0 {
            all.push(sends.view(&raid.view(0), step));
        }
        if told.len() > 2 {
            all.push(wire::write_told(step.into(), &told));
        }
    });
    let mut rng = Rng::new(5);
    let commands: Vec<_> = (0..9).map(|_| anything(&mut rng)).collect();
    all.push(wire::write_commands(4, &commands));
    all
}

/// Reads it as everything. It may give anything but a panic.
fn read_all(bytes: &[u8], hears: &mut Hears) -> bool {
    let commands = wire::read_commands(bytes);
    if let Some((_, commands)) = &commands {
        assert!(commands.len() <= MOST_COMMANDS);
    }
    let told = wire::read_told(bytes);
    let seen = hears.view(bytes);
    commands.is_some() || told.is_some() || seen.is_some()
}

#[test]
fn messages_that_end_too_soon_are_refused() {
    for message in messages() {
        for end in 0..message.len() {
            // The views need the ones before them, but without those they are refused anyway.
            assert!(!read_all(&message[..end], &mut Hears::new()), "{end}");
        }
        let longer = [&message[..], &[0]].concat();
        assert!(!read_all(&longer, &mut Hears::new()));
    }
}

#[test]
fn nonsense_harms_nobody() {
    let mut rng = Rng::new(11);
    let messages = messages();
    for round in 0..30_000 {
        // One after another, so that the views also have something before them.
        let mut hears = Hears::new();
        if round % 10 == 0 {
            assert!(hears.view(&messages[first_view(&messages)]).is_some());
        }
        let mut bytes = messages[rng.below(messages.len() as u32) as usize].clone();
        if round % 2 == 0 {
            for _ in 0..=rng.below(3) {
                let at = 2 + rng.below(bytes.len() as u32 - 2) as usize;
                bytes[at] ^= 1 << rng.below(8);
            }
        } else {
            bytes.truncate(2 + rng.below(200) as usize);
            for byte in &mut bytes[2..] {
                *byte = rng.next_u64() as u8;
            }
        }
        read_all(&bytes, &mut hears);
    }
    for bytes in [vec![], vec![wire::VERSION], vec![wire::VERSION + 1, 1, 0]] {
        assert_eq!(wire::what(&bytes), None);
        assert!(!read_all(&bytes, &mut Hears::new()));
    }
    let long = [&[wire::VERSION, 3][..], &vec![0xff; wire::MOST_BYTES]].concat();
    assert!(!read_all(&long, &mut Hears::new()));
}

fn first_view(messages: &[Vec<u8>]) -> usize {
    let is_view = |bytes: &Vec<u8>| wire::what(bytes) == Some(What::View);
    messages.iter().position(is_view).unwrap()
}

#[test]
fn nobody_hears_what_others_find_in_their_guns() {
    let raid = fight();
    let told = Told {
        who: Some(1),
        event: Event::Counted { magazine: None },
    };
    assert!(raid.is_for(1, &told) && !raid.is_for(0, &told));
    let view = raid.view(0);
    assert_eq!(view.players[1].hands.magazines().iter().count(), 0);
    assert!(view.players[0].hands.magazines().iter().count() > 0);
}

#[test]
fn as_many_enemies_as_there_can_be_still_fit() {
    let mut raid = party(4);
    for i in 0..MOST_ENEMIES as u16 {
        let place = at(
            2.0 + f32::from(i % 20) * 1.8,
            26.0 + f32::from(i / 20) * 1.9,
        );
        let kind = [gunner(), brawler(), dummy()][usize::from(i) % 3];
        raid = raid.with_enemy_at(kind, place, Turn(i * 97));
    }
    let mut sends = Sends::new();
    let (mut first, mut longest) = (0, 0);
    run(&mut raid, 300, |raid, step, _| {
        if step % 3 == 0 {
            let view = raid.view(0);
            assert_eq!(view.enemies.iter().flatten().count(), MOST_ENEMIES);
            let bytes = sends.view(&view, step).len();
            if first == 0 {
                first = bytes
            } else {
                longest = longest.max(bytes)
            }
        }
    });
    println!("the first {first} bytes, the longest after it {longest}");
    assert!(first < wire::MOST_BYTES / 2 && longest < 6_000);
}
