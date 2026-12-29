//! How many shots it takes to kill somebody, by what they hit. It only prints numbers.

use backup::content::cast::Cast;
use backup_sim::health::{Health, Region, Side};
use backup_sim::utils::angle::Turn;
use backup_sim::utils::rng::Rng;
use backup_sim::utils::vec3::Vec3;

const TIMES: usize = 4000;

/// Shots from the front, two draws around this height and to each side by so much, and what of
/// them hits.
fn shots(id: &str, (damage, penetration): (u16, u8), [high, off]: [f32; 2]) -> f32 {
    let kind = Cast::new(1, &[id.into()]).unwrap().kinds().unwrap()[0];
    let tall = kind.boxes.iter().map(|b| b.high.y).fold(0.0, f32::max);
    let mut rng = Rng::new(9);
    let mut all = 0;
    for _ in 0..TIMES {
        let mut health = kind.health;
        while !health.is_dead() {
            let mut near =
                |far: f32| (rng.below(1000) as f32 + rng.below(1000) as f32) / 1000.0 * far - far;
            let from = Vec3::new(near(off * 0.6), high * tall + near(off), -8.0);
            let ahead = Vec3::new(0.0, 0.0, 1.0);
            let Some((_, part)) = kind.boxes.first(Vec3::ZERO, Turn(0), from, ahead) else {
                continue;
            };
            let much = damage * u16::from(part.times);
            let stopped = part.guard.map_or(0, |guard| {
                let share = u32::from(much) * u32::from(guard.stops) / 100;
                (if penetration > guard.rating {
                    share / 5
                } else {
                    share
                }) as u16
            });
            health.hurt(part.limb, Side::Front, much - stopped, penetration);
            all += 1;
        }
    }
    all as f32 / TIMES as f32
}

#[test]
#[ignore = "only prints numbers"]
fn how_many_kill_an_enemy() {
    let ids = [
        "bandit_a",
        "raider_a",
        "raider_c",
        "elite_raider_mk7",
        "worker_a",
        "ugv_saw",
        "ugv_ram",
        "ugv_mast",
        "welder",
        "breaker_a",
        "gunner_a",
    ];
    println!(
        "{:23} {:>13} {:>18} {:>18}",
        "", "chest", "whole body", "legs"
    );
    for id in ids {
        for (name, round) in [
            ("9 mm", (40, 20)),
            ("5.56", (50, 29)),
            ("6.8 hybrid", (78, 44)),
        ] {
            let [chest, body, legs] =
                [[0.68, 0.3], [0.55, 0.9], [0.22, 0.3]].map(|at| shots(id, round, at));
            println!("{id:12} {name:10} {chest:13.2} {body:18.2} {legs:18.2}");
        }
    }
}

#[test]
#[ignore = "only prints numbers"]
fn how_many_kill_the_player() {
    for (damage, is_beside) in [12, 13, 20, 34]
        .into_iter()
        .flat_map(|d| [(d, false), (d, true)])
    {
        let mut rng = Rng::new(5);
        let mut all = 0;
        for _ in 0..TIMES {
            let mut health = Health::default();
            while !health.is_dead() {
                let limb = match rng.below(12) {
                    0 => Region::Head,
                    1..=6 => Region::Torso,
                    7..=9 => Region::Arms,
                    _ => Region::Legs,
                };
                // They stand in front, or to the left.
                let from = Vec3::new(
                    if is_beside { 1.0 } else { 0.0 },
                    0.0,
                    if is_beside { 0.0 } else { 1.0 },
                );
                let limb = limb.hit(from, Turn(0), rng.below(100));
                health.hurt(limb, Side::Front, damage, 20);
                all += 1;
            }
        }
        println!(
            "{damage}, beside: {is_beside}: {:.2}",
            all as f32 / TIMES as f32
        );
    }
}
