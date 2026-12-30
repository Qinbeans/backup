//! The Engineer in the Dam: that he keeps to the turbine hall, what his current does, and that his guards stand
//! before him.

#[path = "shared/boss_fight.rs"]
mod boss_fight;

use backup::content::cast::Cast;
use backup::content::kit::Kit;
use backup::content::maps;
use backup_sim::STEP_RATE;
use backup_sim::enemies::{Enemy, Kind, Mood, is_live};
use backup_sim::health::{Armour, Limb};
use backup_sim::level::Level;
use backup_sim::protocol::{Command, Did, Event, Harm};
use backup_sim::raid::{Boss, Place, Raid};
use backup_sim::utils::angle::Turn;
use backup_sim::utils::vec3::Vec3;

const PROOF: [Armour; 4] = [Armour {
    holds: 9999,
    rating: 250,
}; 4];
/// As in the raid of the Dam.
const HOME: Vec3 = Vec3::new(61.0, 3.5, 36.5);
const GUARDS: [&str; 4] = [
    "engineer_guard_saba",
    "engineer_guard_mk4",
    "engineer_guard_giselle",
    "engineer_guard_mk7",
];
/// On the catwalk across the hall, and on its dry floor.
const CATWALK: Vec3 = Vec3::new(63.5, 8.5, 32.5);
const FLOOR: Vec3 = Vec3::new(70.0, 3.5, 39.5);

fn kind(id: &str) -> Kind {
    Cast::new(1, &[id.into()]).unwrap().kinds().unwrap()[0]
}

fn dam() -> Level {
    let maps = maps::open().unwrap();
    let map = maps.get(maps::Id::of("dam").unwrap().number()).unwrap();
    map.build(1).unwrap()
}

fn raid() -> Raid {
    Raid::new(dam(), 3, &Kit::default().rules().unwrap())
}

fn alone() -> Raid {
    raid()
        .with_enemy_at(kind("engineer"), HOME, Turn::default())
        .with_all_together()
}

fn he(raid: &Raid) -> Enemy {
    let mut all = raid.state().enemies.iter().flatten();
    *all.find(|one| one.kind().keeps > 0).unwrap()
}

#[test]
fn he_comes_with_four_who_stay_with_him_and_keeps_to_the_hall() {
    let who = std::iter::once("engineer")
        .chain(GUARDS)
        .map(kind)
        .collect();
    let mut raid = raid().with_boss(Boss::new(who, vec![0], Place::At(HOME)));
    let places = raid.level().arrivals.places.clone();
    let mut together = 0;
    for step in 0..STEP_RATE * 240 {
        raid.wear(PROOF, [Armour::default(); 2]);
        if step % (STEP_RATE * 12) == 0 {
            // Somewhere else, near and far.
            let at = [FLOOR, CATWALK, places[step as usize % places.len()]];
            raid.put_player(0, at[(step / STEP_RATE / 12) as usize % 3]);
        }
        raid.step(&Command::default());
        if step < STEP_RATE {
            continue;
        }
        let he = he(&raid);
        let away = (he.position - HOME).length();
        assert!(away < 28.0, "{away} m off after {step} steps");
        let guards = raid.state().enemies.iter().flatten();
        let guards = guards.filter(|one| one.kind().keeps == 0 && !one.is_dead());
        let near = guards.filter(|one| (one.position - he.position).length() < 20.0);
        together += near.count();
    }
    let mean = together as f32 / (STEP_RATE * 239) as f32;
    println!("{mean} of four are with him");
    assert!(mean > 3.0, "{mean}");
}

/// How often the current hurts somebody who stands there, in so many seconds, and how often he sends it.
fn shocks(at: Vec3, seconds: u32, breaks: bool) -> (u32, u32) {
    let mut raid = alone();
    if breaks {
        raid = raid.with_broken_coils();
    }
    let (mut hurt, mut sent) = (0, 0);
    for _ in 0..STEP_RATE * seconds {
        raid.wear(PROOF, [Armour::default(); 2]);
        raid.put_player(0, at);
        for event in raid.step(&Command::default()) {
            match event {
                Event::Hurt {
                    how: Harm::Quake, ..
                } => hurt += 1,
                Event::Enemy {
                    did: Did::Quaked, ..
                } => sent += 1,
                _ => {}
            }
        }
        if raid.state().players[0].health.is_dead() {
            break;
        }
    }
    (hurt, sent)
}

#[test]
fn the_catwalks_are_live_for_a_moment_and_the_dry_floor_never_is() {
    let level = dam();
    assert!(is_live(&level, CATWALK) && !is_live(&level, FLOOR));
    let (hurt, sent) = shocks(CATWALK, 20, false);
    println!("hurt {hurt} times by {sent}");
    assert!(sent >= 1 && hurt >= 4, "{hurt} by {sent}");
    assert_eq!(shocks(FLOOR, 20, false), (0, 0));
    assert_eq!(shocks(CATWALK, 20, true), (0, 0), "with broken coils");
}

#[test]
fn he_warns_long_enough_to_get_off_it() {
    let mut raid = alone();
    let mut braced = None;
    for step in 0..STEP_RATE * 30 {
        raid.wear(PROOF, [Armour::default(); 2]);
        raid.put_player(0, CATWALK);
        raid.step(&Command::default());
        match (he(&raid).mood, braced) {
            (Mood::Bracing, None) => braced = Some(step),
            (Mood::Quaking, Some(since)) => {
                assert!(step - since >= STEP_RATE * 3 / 2);
                return;
            }
            _ => {}
        }
    }
    panic!("he never did it");
}

/// All of them near him, and somebody whom they see across the hall. How near they come to that one.
fn nearest(hurt: bool) -> f32 {
    let mut raid = alone();
    if hurt {
        raid = raid.with_hurt_enemies(Limb::Torso, 500);
    }
    for (i, id) in GUARDS.iter().enumerate() {
        let at = HOME + Vec3::new(i as f32 * 1.5 - 2.0, 0.0, 2.5);
        raid = raid.with_enemy_at(kind(id), at, Turn::default());
    }
    raid = raid.with_all_together();
    let mut nearest = f32::MAX;
    for _ in 0..STEP_RATE * 25 {
        raid.wear(PROOF, [Armour::default(); 2]);
        raid.put_player(0, FLOOR);
        raid.step(&Command::default());
        let guards = raid.state().enemies[1..].iter().flatten();
        let away = guards.map(|one| (one.position - FLOOR).length());
        nearest = away.fold(nearest, f32::min);
    }
    nearest
}

#[test]
fn once_he_is_badly_hurt_they_run_at_whoever_did_that() {
    let (whole, hurt) = (nearest(false), nearest(true));
    println!("as near as {whole} m, and {hurt} m once he is hurt");
    assert!(hurt < 5.5 && hurt < whole, "{whole} {hurt}");
}

/// By the script for all of them.
#[test]
#[ignore = "only prints numbers"]
fn how_hard_he_is() {
    let whom = |guards| boss_fight::Whom {
        map: "dam",
        boss: "engineer",
        guards,
        away: [[10.0, 16.0], [14.0, 30.0]],
    };
    boss_fight::measure_all(&[whom(&GUARDS), whom(&[])]);
}
