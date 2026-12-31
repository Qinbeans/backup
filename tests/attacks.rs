//! How a welder and a breaker attack, and how one gets away from that. With those from the pack,
//! in an empty hall.

use backup::content::cast::Cast;
use backup::content::kit::Kit;
use backup::content::placeholders;
use backup_sim::STEP_RATE;
use backup_sim::enemies::{Kind, Mood};
use backup_sim::health::{Armour, Wound};
use backup_sim::level::{Block, Level};
use backup_sim::protocol::{Command, Did, Event, Harm};
use backup_sim::raid::Raid;
use backup_sim::utils::angle::Turn;
use backup_sim::utils::vec3::Vec3;

const PROOF: [Armour; 4] = [Armour {
    holds: 9999,
    rating: 250,
}; 4];

fn kind(id: &str) -> Kind {
    Cast::new(1, &[id.into()]).unwrap().kinds().unwrap()[0]
}

/// 20 m wide and 30 m long. The player is in the middle, and looks along it.
fn hall() -> Level {
    let mut level = Level::filled([40, 8, 60], Block::Air);
    level.spawn = Vec3::new(10.0, 0.0, 15.0);
    level
}

/// Somebody so far ahead of the player, who looks at them or away.
fn raid(level: Level, id: &str, away: f32, looks: bool) -> Raid {
    let kit = Kit {
        weapons: [Some(placeholders::new_gun("weapons/smg9").unwrap()), None],
        ..Kit::default()
    };
    let at = level.spawn - Vec3::new(0.0, 0.0, away);
    let facing = Turn::from_degrees(if looks { 180.0 } else { 0.0 });
    Raid::new(level, 1, &kit.rules().unwrap()).with_enemy_at(kind(id), at, facing)
}

fn did(events: &[Event], what: Did) -> bool {
    let is_it = |event: &Event| matches!(event, Event::Enemy { did, .. } if *did == what);
    events.iter().any(is_it)
}

fn is_hurt(events: &[Event], by: Harm) -> bool {
    let is_it = |event: &Event| matches!(event, Event::Hurt { how, .. } if *how == by);
    events.iter().any(is_it)
}

#[test]
fn fire_burns_whoever_stays_in_it_and_walls_stop_it() {
    // A wall that ends just beside the player, half way to him.
    let mut level = hall();
    level.fill([10, 0, 26], [19, 8, 27], Block::Concrete);
    let mut raid = raid(level, "welder", 4.0, true);
    let (mut warned, mut burnt, mut behind) = (0, 0, 0);
    for _ in 0..STEP_RATE * 8 {
        raid.wear(PROOF, [Armour::default(); 3]);
        let enemy = raid.state().enemies[0].unwrap();
        let sprays = enemy.mood == Mood::Spraying;
        // They wait for the first of it, and then get behind the wall.
        let hides = burnt > 1;
        let command = Command {
            right: if hides { -1 } else { 0 },
            ..Command::default()
        };
        let eye = raid.state().players[0].eye();
        let knees = raid.state().players[0].position + Vec3::new(0.0, 0.4, 0.0);
        let mut both = [eye, knees].into_iter();
        let is_hidden = both.all(|at| !raid.level().is_seen(enemy.nozzle(), at));
        let events = raid.step(&command);
        warned += u32::from(enemy.mood == Mood::WindingUp && burnt == 0);
        burnt += u32::from(is_hurt(&events, Harm::Fire));
        if sprays && is_hidden {
            behind += 1;
            assert!(!is_hurt(&events, Harm::Fire), "through the wall");
        }
        if behind > 0 && !sprays {
            break;
        }
    }
    assert!(warned >= STEP_RATE * 4 / 5, "warned for {warned} steps");
    assert!(burnt > 1 && behind > STEP_RATE / 2, "{burnt} {behind}");
}

#[test]
fn whoever_keeps_away_from_a_welder_is_not_burnt() {
    let mut raid = raid(hall(), "welder", 9.0, true);
    for _ in 0..STEP_RATE * 12 {
        let now = raid.state();
        let away = (now.enemies[0].unwrap().position - now.players[0].position).length();
        let command = Command {
            forward: if away < 7.0 { -1 } else { 0 },
            ..Command::default()
        };
        let events = raid.step(&command);
        assert!(!is_hurt(&events, Harm::Fire));
    }
}

/// What one shot at that height does.
fn shot(id: &str, height: f32, looks: bool) -> (Wound, bool) {
    let mut raid = raid(hall(), id, 5.0, looks);
    for step in 0..STEP_RATE {
        let now = raid.state();
        let to =
            now.enemies[0].unwrap().position + Vec3::new(0.0, height, 0.0) - now.players[0].eye();
        let command = Command {
            pitch: Turn::towards(to.y, to.z).unwrap(),
            aiming: true,
            fire: step == 30,
            ..Command::default()
        };
        for event in raid.step(&command) {
            if let Event::Wounded { wound, weak, .. } = event {
                return (wound, weak);
            }
        }
    }
    panic!("{id} was not hit at {height}");
}

#[test]
fn a_welder_is_hard_in_front_and_weak_behind() {
    let (front, _) = shot("welder", 1.15, true);
    let (back, is_weak) = shot("welder", 1.3, false);
    assert!(front.stopped > front.damage * 2, "{front:?}");
    assert!(is_weak && back.damage >= front.damage * 10, "{back:?}");
}

#[test]
fn a_breaker_is_soft_behind_and_a_gunner_is_not() {
    for (id, height) in [("breaker_a", 1.6), ("breaker_b", 2.3)] {
        let (front, _) = shot(id, height, true);
        let (back, _) = shot(id, height, false);
        assert!(back.damage >= front.damage * 3, "{id}: {front:?} {back:?}");
    }
    for (id, height) in [("gunner_a", 1.65), ("gunner_b", 2.3)] {
        let (front, _) = shot(id, height, true);
        let (back, _) = shot(id, height, false);
        assert!(front.damage > back.damage, "{id}: {front:?} {back:?}");
    }
}

/// Steps from bracing to the start of the charge, whether it hit, and steps until he stands up
/// again if a wall ended it.
fn charge(id: &str, away: f32, dodges: bool) -> (u32, bool, Option<u32>) {
    let mut level = hall();
    level.fill([0, 0, 40], [40, 8, 41], Block::Concrete);
    let mut raid = raid(level, id, away, true);
    let (mut braced, mut charged, mut crashed) = (None, None, None);
    for step in 0..STEP_RATE * 15 {
        raid.wear(PROOF, [Armour::default(); 3]);
        // Whoever dodges walks to the side when he has begun to run, and no sooner.
        let command = Command {
            right: i8::from(dodges && charged.is_some()),
            ..Command::default()
        };
        let events = raid.step(&command);
        if did(&events, Did::Braced) {
            braced.get_or_insert(step);
        }
        if did(&events, Did::Charged) {
            charged.get_or_insert(step);
        }
        let took = || charged.unwrap() - braced.unwrap();
        if charged.is_some() && is_hurt(&events, Harm::Blow) {
            return (took(), true, None);
        }
        if did(&events, Did::Crashed) {
            crashed = Some(step);
        }
        let mood = raid.state().enemies[0].unwrap().mood;
        if let Some(crashed) = crashed.filter(|_| mood == Mood::Hunting) {
            return (took(), false, Some(step - crashed));
        }
    }
    panic!("{id}: {braced:?} {charged:?} {crashed:?}");
}

#[test]
fn a_charge_is_announced_and_whoever_steps_aside_leaves_him_dazed_at_the_wall() {
    for id in ["breaker_a", "breaker_b"] {
        for away in [6.0, 10.0] {
            let (took, hit, _) = charge(id, away, false);
            assert!(
                took >= STEP_RATE * 9 / 10 && hit,
                "{id} {away}: {took} {hit}"
            );
            let (_, hit, dazed) = charge(id, away, true);
            assert!(!hit, "{id} {away}");
            assert!(dazed.unwrap() >= STEP_RATE * 2, "{id} {away}: {dazed:?}");
        }
    }
}

/// The UGV Mast calls others unless its camera breaks before that.
#[test]
fn a_mast_that_is_shot_in_time_calls_nobody() {
    for shoots in [false, true] {
        let mut raid = raid(hall(), "ugv_mast", 8.0, true);
        let (mut signs, mut calls) = (0, 0);
        for _ in 0..STEP_RATE * 6 {
            let now = raid.snapshot();
            let mast = now.enemies[0].unwrap();
            let to = mast.feet() + Vec3::new(0.0, mast.kind().eyes, 0.0) - now.players[0].eye();
            let flat = Vec3::new(to.x, 0.0, to.z).length();
            let events = raid.step(&Command {
                yaw: Turn::towards(to.x, to.z).unwrap_or_default(),
                pitch: Turn::towards(to.y, -flat).unwrap_or_default(),
                aiming: true,
                fire: shoots && mast.mood == Mood::Calling && now.step % 12 == 0,
                ..Command::default()
            });
            signs += usize::from(did(&events, Did::Signalled));
            calls += usize::from(did(&events, Did::Called));
        }
        let is_dead = raid.snapshot().enemies[0].unwrap().is_dead();
        assert!(signs > 0);
        assert_eq!((is_dead, calls), (shoots, usize::from(!shoots)));
    }
}
