//! One's own player, worked out before the raid has answered.

use std::collections::VecDeque;

use backup_sim::party::Ahead;
use backup_sim::protocol::{Change, Command, Event, Snapshot};
use backup_sim::raid::Raid;
use backup_sim::utils::angle::Turn;
use backup_sim::utils::rng::Rng;

use crate::people::*;

/// Steps from a command to the answer of the raid, and steps between two answers.
const THERE_AND_BACK: usize = 12;
const EVERY: u32 = 3;

fn command(rng: &mut Rng, before: Command) -> Command {
    if rng.below(25) != 0 {
        return Command {
            yaw: before.yaw.turned(120),
            ..before
        };
    }
    Command {
        forward: rng.below(3) as i8 - 1,
        right: rng.below(3) as i8 - 1,
        sprint: rng.below(3) == 0,
        jump: rng.below(3) == 0,
        aiming: rng.below(3) == 0,
        fire: rng.below(2) == 0,
        reload: rng.below(5) == 0,
        yaw: Turn(rng.below(1 << 16) as u16),
        ..Command::default()
    }
}

/// The second player of a raid, who hears of everything too late. Returns how often and how far they
/// were wrong at most.
fn play(mut raid: Raid, steps: u32, mut meddle: impl FnMut(&mut Raid, u32)) -> (usize, f32) {
    let who = 1;
    let level = raid.level().clone();
    let mut view = raid.view(who);
    let mut ahead = Ahead::new(&view, who, 1).unwrap();
    let mut rng = Rng::new(4);
    let mut last = Command::default();
    let mut on_the_way: VecDeque<(u32, Snapshot, Vec<Event>)> = VecDeque::new();
    let mut own = VecDeque::new();
    let (mut wrong, mut furthest) = (0, 0.0f32);
    for step in 1..=steps {
        last = command(&mut rng, last);
        own.push_back(ahead.step(&level, &view, &last));
        assert_eq!(ahead.steps(), step);
        // The raid does the same some time later, but here at once: only the answer is late.
        meddle(&mut raid, step);
        let told = raid.step_all(&only(who, last));
        let events = told.iter().filter(|told| told.who == Some(who));
        let events = events.map(|told| told.event).collect();
        on_the_way.push_back((step, raid.view(who), events));
        if on_the_way.len() > THERE_AND_BACK {
            let (done, then, events) = on_the_way.pop_front().unwrap();
            let expected: Vec<Event> = own.pop_front().unwrap();
            if expected != events {
                // What the raid alone knows is left out.
                let is_own =
                    |event: &&Event| !matches!(event, Event::Struck { .. } | Event::Hurt { .. });
                let theirs: Vec<_> = events.iter().filter(is_own).collect();
                wrong += usize::from(theirs != expected.iter().collect::<Vec<_>>());
            }
            if done % EVERY == 0 {
                view = then;
                furthest = furthest.max(ahead.correct(&level, &view, done));
            }
        }
    }
    (wrong, furthest)
}

#[test]
fn alone_with_a_friend_it_is_never_wrong() {
    let mut raid = party(2);
    raid.put_player(0, at(38.0, 58.0));
    let (wrong, furthest) = play(raid, 3000, |_, _| {});
    assert_eq!((wrong, furthest), (0, 0.0));
}

#[test]
fn what_the_raid_did_to_them_is_put_right() {
    let mut raid = party(2);
    raid.put_player(0, at(38.0, 58.0));
    let (_, furthest) = play(raid, 600, |raid, step| {
        if step == 300 {
            raid.put_player(1, at(20.0, 40.0));
        }
    });
    assert!(furthest > 1.0, "{furthest}");
}

#[test]
fn a_change_is_done_once_more_as_well() {
    let mut raid = party(2);
    raid.put_player(0, at(38.0, 58.0));
    let level = raid.level().clone();
    let view = raid.view(1);
    let mut ahead = Ahead::new(&view, 1, 1).unwrap();
    let walks = Command {
        forward: 1,
        ..Command::default()
    };
    for step in 0..60 {
        if step == 20 {
            let heavy = Change::Burden(35_000);
            assert!(ahead.change(&heavy) && raid.change(1, &heavy));
        }
        ahead.step(&level, &view, &walks);
        raid.step_all(&only(1, walks));
    }
    assert_eq!(ahead.player(), &raid.state().players[1]);
    // As if nothing had been heard since the beginning.
    assert_eq!(ahead.correct(&level, &view, 0), 0.0);
    assert_eq!(ahead.player(), &raid.state().players[1]);
    // Or all of it.
    let now = raid.view(1);
    assert_eq!(ahead.correct(&level, &now, 60), 0.0);
    assert_eq!(ahead.player(), &raid.state().players[1]);
}

#[test]
fn a_change_that_comes_late_is_not_forgotten() {
    let mut raid = party(2);
    let level = raid.level().clone();
    // Numbers as those of the raid's own steps.
    for _ in 0..100 {
        raid.step_all(&only(1, Command::default()));
    }
    let mut ahead = Ahead::new(&raid.view(1), 1, 1).unwrap().after(100, 7);
    let heavy = Change::Burden(35_000);
    assert!(ahead.change(&heavy));
    assert_eq!(ahead.changes(), 8);
    ahead.step(&level, &raid.view(1), &Command::default());
    assert_eq!(ahead.steps(), 101);
    let own = *ahead.player();
    raid.step_all(&only(1, Command::default()));
    ahead.correct_both(&level, &raid.view(1), [101, 7]);
    assert_eq!(*ahead.player(), own, "the raid has not heard of it yet");
    assert!(raid.change(1, &heavy));
    raid.step_all(&only(1, Command::default()));
    ahead.step(&level, &raid.view(1), &Command::default());
    ahead.correct_both(&level, &raid.view(1), [102, 8]);
    assert_eq!(ahead.player(), &raid.state().players[1]);
}
