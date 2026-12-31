//! Raids in the factory with everybody from the pack, played without a window.

use std::time::Instant;

use backup::content::cast::Cast;
use backup::content::pack;
use backup_sim::STEP_RATE;
use backup_sim::enemies::Enemy;
use backup_sim::health::Armour;
use backup_sim::level::rooms::factory;
use backup_sim::level::{Level, Paths};
use backup_sim::player::{BODY, EYE_HEIGHT, Loadout};
use backup_sim::protocol::{Command, MOST_ENEMIES};
use backup_sim::raid::{Flood, Raid, Wave};
use backup_sim::utils::angle::Turn;
use backup_sim::utils::rng::Rng;
use backup_sim::utils::vec3::Vec3;

/// Where somebody may wait for them: by the lift, in the channel, between the pumps, in the
/// corridors, in the rooms, on the catwalks and in the control room.
const PLACES: [[f32; 3]; 10] = [
    [2.5, 1.5, 22.0],
    [24.0, 0.5, 22.5],
    [26.0, 1.5, 15.0],
    [30.0, 1.5, 3.5],
    [30.0, 1.5, 40.5],
    [4.0, 1.5, 12.0],
    [55.0, 1.5, 12.0],
    [27.0, 5.5, 26.0],
    [30.0, 5.5, 6.5],
    [54.0, 5.5, 17.0],
];

/// After so many waves there is only the flood.
const FLOOD: usize = 10;

/// Nothing gets through this, for whoever only watches.
const PROOF: [Armour; 4] = [Armour {
    holds: 9999,
    rating: 250,
}; 4];

/// The factory, with somebody who stands at a place, or as near to it as they can: a crate may
/// be there.
fn level(seed: u64, at: [f32; 3]) -> Level {
    let mut level = factory(seed);
    let [x, y, z] = at;
    let at = Vec3::new(x, y, z);
    let paths = Paths::new(&level, BODY);
    let away = |place: &Vec3| (*place - at).length();
    let nearest = paths.places().min_by(|a, b| away(a).total_cmp(&away(b)));
    level.spawn = nearest.unwrap();
    level
}

/// The raid from this wave on, with somebody who stands at a place.
fn raid(skipped: usize, chance: u64, at: [f32; 3]) -> Raid {
    let level = level(chance, at);
    let waves = pack::Raid::load("factory").unwrap();
    let cast = Cast::of_raid(&waves, skipped, chance).unwrap();
    let kinds = cast.kinds().unwrap();
    let raid = Raid::new(level, chance, &Loadout::default());
    let raid = raid.with_waves(cast.waves(&kinds));
    raid.with_flood(cast.flood(&kinds), cast.stays)
}

fn alive(raid: &Raid) -> Vec<Enemy> {
    let enemies = raid.snapshot().enemies.into_iter().flatten();
    enemies.filter(|enemy| !enemy.is_dead()).collect()
}

/// Whether one of them sees the player, or the other way round.
fn is_met(raid: &Raid, enemy: &Enemy) -> bool {
    let player = raid.snapshot().players[0].position;
    let eye = player + Vec3::new(0.0, EYE_HEIGHT, 0.0);
    let away = (enemy.position - player).length();
    away < 14.0
        && raid
            .level()
            .is_open(eye, enemy.position + Vec3::new(0.0, 1.5, 0.0))
}

/// Whoever knows where the player is gets there from everywhere, up and down the stairs, and
/// about as fast as they can walk.
#[test]
fn they_come_from_everywhere_to_everywhere() {
    let cast = Cast::new(1, &["raider_a".into()]).unwrap();
    let mut kind = cast.kinds().unwrap()[0];
    kind.tracks = true;
    // With bare hands, so that they come all the way.
    kind.attack.reach = 1.4;
    kind.attack.hits = None;
    for at in [PLACES[0], PLACES[4], PLACES[9]] {
        let level = level(2, at);
        let mut paths = Paths::new(&level, kind.body);
        for from in level.arrivals.places.clone() {
            let far = paths.far(&level, from, level.spawn).unwrap();
            let mut raid = Raid::new(level.clone(), 1, &Loadout::default());
            raid = raid.with_enemy_at(kind, from, Turn::default());
            let there = (0..STEP_RATE * 90).find(|_| {
                raid.step(&Command::default());
                let enemy = alive(&raid)[0];
                (enemy.position - raid.level().spawn).length() < 1.5
            });
            let seconds = there.map(|step| step as f32 / STEP_RATE as f32);
            let most = 5.0 + far / kind.hunts * 1.3;
            assert!(
                seconds.is_some_and(|s| s < most),
                "{from:?} to {at:?}, {far} m: {seconds:?} s"
            );
        }
    }
}

/// Somebody who runs whenever they have the breath gets from the lift to every place, up the
/// stairs too, and back to it.
#[test]
fn one_runs_from_the_lift_to_everywhere_and_back() {
    for place in &PLACES[1..] {
        let lift = level(1, PLACES[0]);
        let end = level(1, *place).spawn;
        let mut paths = Paths::new(&lift, BODY);
        let mut raid = Raid::new(lift.clone(), 1, &Loadout::default());
        for goal in [end, lift.spawn] {
            let there = (0..STEP_RATE * 60).find(|_| {
                let at = raid.snapshot().players[0].position;
                let ahead = paths.next(&lift, at, goal).unwrap_or(goal) - at;
                raid.step(&Command {
                    forward: 1,
                    sprint: true,
                    yaw: Turn::towards(ahead.x, ahead.z).unwrap_or_default(),
                    ..Command::default()
                });
                (at - goal).length() < 1.0
            });
            let seconds = there.map(|step| step as f32 / STEP_RATE as f32);
            assert!(
                seconds.is_some_and(|s| s < 25.0),
                "{place:?}: {seconds:?} s"
            );
        }
    }
}

/// Wherever somebody waits, those who come do so out of sight and not right beside them.
#[test]
fn nobody_appears_before_ones_eyes() {
    for (chance, at) in (0..).zip(PLACES) {
        let mut raid = raid(FLOOD, chance, at);
        let (mut before, mut came) = ([false; MOST_ENEMIES], 0);
        for _ in 0..STEP_RATE * 40 {
            raid.wear(PROOF, [Armour::default(); 3]);
            raid.step(&Command::default());
            let now = raid.snapshot();
            for (was, enemy) in before.iter_mut().zip(&now.enemies) {
                if let Some(enemy) = enemy.as_ref().filter(|_| !*was) {
                    let away = (enemy.position - now.players[0].position).length();
                    assert!(away > 12.0, "{at:?}: {away} m, {:?}", enemy.position);
                    assert!(!is_met(&raid, enemy), "{at:?}: {:?}", enemy.position);
                    came += 1;
                }
                *was = enemy.is_some();
            }
        }
        assert!(came >= 7, "{at:?}: only {came}");
    }
}

#[test]
fn the_way_out_opens_on_both_floors_and_near_enough() {
    let cast = Cast::new(1, &["bandit_a".into()]).unwrap();
    let kinds = cast.kinds().unwrap();
    let flood = Flood {
        who: kinds,
        every: 1,
    };
    let mut floors = [0; 2];
    for (chance, at) in (0..).zip(PLACES.into_iter().cycle().take(40)) {
        let level = level(chance, at);
        let mut paths = Paths::new(&level, BODY);
        // Nobody comes in this one, so it is over at once.
        let empty = Wave::at_once(Vec::new());
        let raid = Raid::new(level.clone(), chance, &Loadout::default());
        let mut raid = raid.with_waves(vec![empty]).with_flood(flood.clone(), 600);
        raid.step(&Command::default());
        let portal = raid.snapshot().portals[0].expect("there is a way out");
        let far = paths.far(&level, level.spawn, portal.position).unwrap();
        assert!((3.0..41.0).contains(&far), "{at:?}: {far} m");
        floors[usize::from(portal.position.y > 4.0)] += 1;
    }
    assert!(floors.iter().all(|count| *count >= 4), "{floors:?}");
}

#[test]
#[ignore = "only prints numbers"]
fn who_of_the_flood_gets_lost() {
    for at in PLACES {
        let mut raid = raid(FLOOD, 1, at);
        let mut all = Vec::new();
        for step in 0..STEP_RATE * 120 {
            raid.step(&Command::default());
            raid.wear(PROOF, [Armour::default(); 3]);
            if step % STEP_RATE == 0 && step > STEP_RATE * 80 {
                let lost = |enemy: &&Enemy| !is_met(&raid, enemy);
                all.push(alive(&raid).iter().filter(lost).count());
            }
        }
        let where_: Vec<_> = alive(&raid).iter().map(|e| (e.position, e.mood)).collect();
        println!("{at:?}: out of sight each second {all:?}\n  {where_:?}");
    }
}

#[test]
#[ignore = "only prints numbers"]
fn how_long_it_takes_them() {
    for wave in 0..=FLOOD {
        for at in PLACES {
            let mut seconds = Vec::new();
            let mut nearest = f32::INFINITY;
            for chance in 0..6 {
                let mut raid = raid(wave, chance, at);
                raid.step(&Command::default());
                for enemy in alive(&raid) {
                    assert!(!is_met(&raid, &enemy));
                    nearest = nearest.min((enemy.position - raid.level().spawn).length());
                }
                let met = (0..STEP_RATE * 240).find(|_| {
                    raid.step(&Command::default());
                    alive(&raid).iter().any(|enemy| is_met(&raid, enemy))
                });
                seconds.push(met.map_or(999, |step| step / STEP_RATE));
            }
            println!("wave {wave} {at:?}: met after {seconds:?} s, nearest {nearest:.0} m");
        }
    }
}

#[test]
#[ignore = "only prints numbers"]
fn how_long_a_step_takes() {
    for wave in [2, 9, FLOOD] {
        let mut raid = raid(wave, 3, PLACES[0]);
        let mut rng = Rng::new(1);
        let mut command = Command::default();
        let (mut all, mut most) = (Vec::new(), 0);
        for _ in 0..STEP_RATE * 120 {
            if rng.below(60) == 0 {
                command.forward = 1;
                command.sprint = rng.below(2) == 0;
                command.yaw = command.yaw.turned(rng.below(30000) as i32 - 15000);
            }
            let begun = Instant::now();
            raid.step(&command);
            all.push(begun.elapsed().as_secs_f64() * 1e6);
            raid.wear(PROOF, [Armour::default(); 3]);
            most = most.max(alive(&raid).len());
        }
        let mean = all.iter().sum::<f64>() / all.len() as f64;
        all.sort_by(f64::total_cmp);
        let at = |part: usize| all[all.len() * part / 1000];
        println!(
            "wave {wave}, up to {most} at once: mean {mean:.0} us, median {:.0}, p99 {:.0}, p99.9 {:.0}, worst {:.0}; dead: {}",
            at(500),
            at(990),
            at(999),
            all[all.len() - 1],
            raid.snapshot().players[0].health.is_dead()
        );
    }
}
