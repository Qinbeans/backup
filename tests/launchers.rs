//! How many rounds of a launcher it takes to beat each of the bosses, if every one of them hits.

use backup::content::cast::Cast;
use backup::content::kit::Kit;
use backup::content::placeholders;
use backup_sim::STEP_RATE;
use backup_sim::enemies::{Attack, Kind};
use backup_sim::health::Armour;
use backup_sim::level::{Block, Level};
use backup_sim::protocol::{Command, Event};
use backup_sim::raid::Raid;
use backup_sim::utils::angle::Turn;
use backup_sim::utils::vec3::Vec3;

const BOSSES: [&str; 5] = ["breaker_a", "breaker_b", "gunner_a", "gunner_b", "rick"];
const PROOF: [Armour; 4] = [Armour {
    holds: 9999,
    rating: 250,
}; 4];
/// What each shoots, and how fast that flies, in metres a second.
const WHAT: [(&str, &str, f32); 6] = [
    ("weapons/mk7", "core:6_8_spicy", 900.0),
    ("weapons/mkgl", "core:40mm_he", 76.0),
    ("weapons/mkgl", "core:40mm_dual", 76.0),
    ("weapons/c11", "core:35mm_he", 190.0),
    ("weapons/c11", "core:35mm_armour_piercing", 200.0),
    ("weapons/c11", "core:35mm_splinter", 185.0),
];
const FAR: f32 = 22.0;

fn field() -> Level {
    let mut level = Level::filled([120, 24, 120], Block::Air);
    level.fill([0, 0, 0], [120, 1, 120], Block::Concrete);
    level.spawn = Vec3::new(30.0, 0.5, 40.0);
    level
}

fn kit(gun: &'static str, round: &'static str) -> Kit {
    let mut kit = Kit {
        weapons: [Some(placeholders::new_gun(gun).unwrap()), None],
        magazines: Vec::new(),
        ..Kit::default()
    };
    match gun {
        "weapons/mk7" => kit.magazines = vec![("core:mk7_magazine", round); 12],
        "weapons/c11" => kit.magazines = vec![("core:c11_drum_magazine", round); 12],
        _ => kit.shells = vec![round; 12],
    }
    kit
}

/// How many rounds it takes and how many seconds, with him standing there.
fn beats(kind: Kind, gun: &'static str, round: &'static str, speed: f32) -> (u32, f32) {
    // He does not run up to where no round goes off, and does not get up again.
    let attack = Attack {
        charge: None,
        ..kind.attack
    };
    let still = Kind {
        hunts: 0.0,
        roams: 0.0,
        stalks: None,
        mends: None,
        attack,
        ..kind
    };
    let loadout = kit(gun, round).rules().unwrap();
    let at = Vec3::new(30.0, 0.5, 40.0 - FAR);
    let mut raid = Raid::new(field(), 3, &loadout).with_enemy_at(still, at, Turn(0x8000));
    let mut fired = 0;
    for step in 0..STEP_RATE * 240 {
        raid.wear(PROOF, [Armour::default(); 3]);
        let now = raid.snapshot();
        let him = now.enemies[0].unwrap();
        if him.is_dead() {
            return (fired, step as f32 / STEP_RATE as f32);
        }
        let to = him.middle() - now.players[0].eye();
        let flat = Vec3::new(to.x, 0.0, to.z).length();
        let falls = 9.81 / 2.0 * (flat / speed).powi(2);
        let loaded = now.players[0].hands.loaded(0);
        let is_empty = loaded.is_none_or(|loaded| loaded.ready().is_none());
        let command = Command {
            yaw: Turn::towards(to.x, to.z).unwrap_or_default(),
            pitch: Turn::towards(to.y + falls, -flat).unwrap_or_default(),
            aiming: !is_empty,
            fire: !is_empty && step % 8 == 0,
            reload: is_empty && step % 8 == 0,
            ..Command::default()
        };
        let events = raid.step(&command);
        let shots = events
            .iter()
            .filter(|one| matches!(one, Event::Fired { .. }));
        fired += shots.count() as u32;
    }
    (u32::MAX, f32::MAX)
}

#[test]
fn no_launcher_beats_a_boss_with_one_shot() {
    let one = |id: &str| {
        let kind = Cast::new(1, &[id.into()]).unwrap().kinds().unwrap()[0];
        for (gun, round, speed) in WHAT {
            let (rounds, seconds) = beats(kind, gun, round, speed);
            println!("{id} {round}: {rounds} rounds, {seconds:.0} s");
            // Bullets take long: Rick's apron stops most of them.
            assert!((2..150).contains(&rounds), "{id} {round}: {rounds}");
        }
    };
    std::thread::scope(|all| {
        for id in BOSSES {
            all.spawn(move || one(id));
        }
    });
}
