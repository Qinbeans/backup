//! The bosses, each on the maps that he is in: he gets everywhere he has to, and can be beaten.

use backup::content::cast::Cast;
use backup::content::kit::Kit;
use backup::content::maps;
use backup_sim::STEP_RATE;
use backup_sim::enemies::{Kind, Mood};
use backup_sim::health::Armour;
use backup_sim::level::Paths;
use backup_sim::player::BODY;
use backup_sim::protocol::{Command, Did, Event};
use backup_sim::raid::Raid;
use backup_sim::utils::angle::Turn;
use backup_sim::utils::vec3::Vec3;

const BOSSES: [(&str, &str); 5] = [
    ("factory", "breaker_a"),
    ("factory", "gunner_a"),
    ("forest", "breaker_b"),
    ("forest", "gunner_b"),
    ("quarry", "raw_tank"),
];
const PROOF: [Armour; 4] = [Armour {
    holds: 9999,
    rating: 250,
}; 4];

fn kind(id: &str) -> Kind {
    Cast::new(1, &[id.into()]).unwrap().kinds().unwrap()[0]
}

/// Without a place to stay at, so that he goes wherever he can.
fn raid(map: &str, id: &str, chance: u64) -> Raid {
    let maps = maps::open().unwrap();
    let map = maps.get(maps::Id::of(map).unwrap().number()).unwrap();
    let level = map.build(chance).unwrap();
    let free = Kind {
        keeps: 0,
        ..kind(id)
    };
    Raid::new(level, chance, &Kit::default().rules().unwrap()).with_enemy(free)
}

/// Somebody who runs from one end of the map to the other, and cannot be hurt.
fn runs(raid: &Raid, ways: &mut Paths, to: Vec3) -> Command {
    let from = raid.state().players[0].position;
    let next = ways.next(raid.level(), from, to).unwrap_or(to);
    let away = next - from;
    Command {
        yaw: Turn::towards(away.x, away.z).unwrap_or_default(),
        forward: 1,
        ..Command::default()
    }
}

#[test]
fn he_comes_to_a_player_who_runs_about_and_is_never_stuck() {
    for (map, id) in BOSSES {
        for chance in if map == "quarry" { 0..6 } else { 0..3 } {
            let mut raid = raid(map, id, chance);
            let mut ways = Paths::new(raid.level(), BODY);
            let places: Vec<Vec3> = ways.places().collect();
            let (mut attacks, mut stood, mut most) = (0, 0u32, 0u32);
            // Since when he has got no further than two metres from there, and where that is.
            let (mut stays_since, mut there, mut longest) = (0, Vec3::ZERO, 0);
            // There the ways are the longest, and he is slow.
            let (lasts, stays) = if map == "quarry" {
                (450, 150)
            } else {
                (150, 20)
            };
            for step in 0..STEP_RATE * lasts {
                raid.wear(PROOF, [Armour::default(); 3]);
                // Every so often to somewhere else, and there they wait for him.
                let to = places[(step / (STEP_RATE * stays)) as usize * 7919 % places.len()];
                let is_there = (to - raid.state().players[0].position).length() < 1.0;
                let command = match is_there {
                    true => Command::default(),
                    false => runs(&raid, &mut ways, to),
                };
                let before = raid.state().enemies[0].unwrap();
                for event in raid.step(&command) {
                    if let Event::Enemy { did, .. } = event {
                        let warns = matches!(
                            did,
                            Did::WoundUp | Did::Braced | Did::Reared | Did::Levelled
                        );
                        attacks += u32::from(warns);
                    }
                }
                let now = raid.state().enemies[0].unwrap();
                let body = now.kind().body;
                let level = raid.level();
                assert!(!body.is_stuck(level, now.position), "{map} {chance}: {id}");
                // Not even his hair.
                let top = now.position + Vec3::new(0.0, body.height - 0.01, 0.0);
                assert!(!level.block_at(top).is_solid(), "{map} {chance}: {id}");
                // He is on his way, but for when he does something else, or sees nobody to go to.
                let goes = (now.position - before.position).length() > 1e-4;
                let hunts = now.mood == Mood::Hunting && before.facing == now.facing;
                stood = if hunts && !goes { stood + 1 } else { 0 };
                most = most.max(stood);
                let away = (raid.state().players[0].position - now.position).length();
                let is_off = (now.position - there).length() > 2.0;
                if is_off || away < 8.0 || now.mood != Mood::Hunting {
                    (stays_since, there) = (step, now.position);
                }
                longest = longest.max(step - stays_since);
            }
            println!("{map} {chance}: {id} attacks {attacks} times, stands {most} steps");
            assert!(
                longest < STEP_RATE * 10,
                "{map} {chance}: {id} stays for {longest} steps"
            );
            assert!(attacks >= 3, "{map} {chance}: {id} attacks {attacks} times");
        }
    }
}

#[test]
fn he_gets_near_enough_to_most_places() {
    for (map, id, share) in [
        ("factory", "breaker_a", 0.97),
        ("forest", "breaker_b", 0.90),
        ("factory", "gunner_a", 0.97),
        ("forest", "gunner_b", 0.90),
        // Through all of the mines.
        ("quarry", "raw_tank", 0.95),
    ] {
        let raid = raid(map, id, 1);
        let kind = kind(id);
        let own: Vec<Vec3> = Paths::new(raid.level(), kind.body).places().collect();
        let player = Paths::new(raid.level(), BODY);
        // Every so many, for there are thousands.
        let all: Vec<Vec3> = player.places().step_by(37).collect();
        let reach = if kind.attack.hits.is_some() {
            6.0
        } else {
            kind.attack.reach
        };
        let near = |at: &&Vec3| own.iter().any(|own| (*own - **at).length() < reach);
        let found = all.iter().filter(near).count() as f32 / all.len() as f32;
        println!("{map}: {id} {found}");
        assert!(found >= share, "{map}: {id} {found}");
    }
}
