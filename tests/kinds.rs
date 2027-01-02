//! Every kind of enemy in the pack, one at a time, against a player who only stands there.

use backup::content::cast::Cast;
use backup::content::kit::Kit;
use backup::content::maps;
use backup_sim::STEP_RATE;
use backup_sim::enemies::Kind;
use backup_sim::health::{Limb, Region};
use backup_sim::protocol::{Command, Event, Harm};
use backup_sim::raid::Raid;

const KINDS: [&str; 11] = [
    "worker_a",
    "worker_b",
    "ugv_saw",
    "ugv_ram",
    "ugv_mast",
    "welder",
    "elite_raider_mk7",
    "elite_raider_mk4",
    "elite_raider_giselle",
    "elite_raider_hyna",
    "elite_raider_saba",
];

fn kind(id: &str) -> Kind {
    Cast::new(1, &[id.into()]).unwrap().kinds().unwrap()[0]
}

/// A raid with one of them somewhere, as they come into it.
fn raid(map: &str, id: &str, chance: u64) -> Raid {
    raid_with(map, kind(id), chance)
}

fn raid_with(map: &str, kind: Kind, chance: u64) -> Raid {
    let maps = maps::open().unwrap();
    let map = maps.get(maps::Id::of(map).unwrap().number()).unwrap();
    let level = map.build(chance).unwrap();
    Raid::new(level, chance, &Kit::default().rules().unwrap()).with_enemy(kind)
}

/// Also those who would have to find the player first know where they are here: it is about the way.
#[test]
fn each_of_them_gets_to_a_player() {
    for map in ["factory", "forest", "dam"] {
        for id in KINDS {
            for chance in 0..6 {
                let told = Kind {
                    tracks: true,
                    ..kind(id)
                };
                let mut raid = raid_with(map, told, chance);
                let from = raid.state().enemies[0].unwrap().position;
                let most = STEP_RATE * 90;
                let hurt = (0..most).find(|_| {
                    let events = raid.step(&Command::default());
                    let enemy = raid.state().enemies[0].unwrap();
                    let body = enemy.kind().body;
                    assert!(!body.is_stuck(raid.level(), enemy.position), "{id}");
                    let hurt = |event: &Event| matches!(event, Event::Hurt { .. });
                    events.iter().any(hurt)
                });
                assert!(hurt.is_some(), "{map} {chance}: {id} from {from:?}");
            }
        }
    }
}

#[test]
fn a_ugv_is_low_and_goes_for_legs() {
    let saw = kind("ugv_saw");
    let high = |kind: Kind| {
        kind.boxes
            .iter()
            .map(|part| part.high.y)
            .fold(0.0, f32::max)
    };
    assert!(high(saw) < 0.6 && high(kind("worker_a")) > 1.6);
    let mut limbs = Vec::new();
    for chance in 0..6 {
        let mut raid = raid("factory", "ugv_saw", chance);
        for _ in 0..STEP_RATE * 60 {
            for event in raid.step(&Command::default()) {
                if let Event::Hurt { how, wound, .. } = event {
                    assert_eq!(how, Harm::Blow);
                    limbs.push(wound.limb);
                }
            }
        }
    }
    let legs = limbs.iter().filter(|limb| limb.region() == Region::Legs);
    let legs = legs.count();
    assert!(
        legs * 2 > limbs.len() && !limbs.contains(&Limb::Head),
        "{limbs:?}"
    );
}
