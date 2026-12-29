//! Raids of several players with everybody from the pack, played without a window.

use std::time::Instant;

use backup::content::cast::Cast;
use backup::content::kit::Kit;
use backup::content::{maps, placeholders};
use backup_sim::STEP_RATE;
use backup_sim::enemies::Foe;
use backup_sim::health::Armour;
use backup_sim::level::Paths;
use backup_sim::party::MOST_PLAYERS;
use backup_sim::player::BODY;
use backup_sim::protocol::{Change, Command, Commands, Event, Told};
use backup_sim::raid::Raid;
use backup_sim::utils::angle::Turn;
use backup_sim::utils::vec3::Vec3;
use backup_sim::wire::{Hears, Sends, write_told};

/// Nothing gets through this, for whoever has to see all of it.
const PROOF: [Armour; 4] = [Armour {
    holds: 9999,
    rating: 250,
}; 4];

/// People who go about on their own and shoot at whoever is near.
struct Friends {
    raid: Raid,
    ways: Paths,
    kit: Kit,
    goals: [Option<Vec3>; MOST_PLAYERS],
}

impl Friends {
    fn new(map: &str, chance: u64, count: usize) -> Self {
        let kit = Kit {
            weapons: [Some(placeholders::new_gun("weapons/smg9").unwrap()), None],
            magazines: vec![("core:smg9_magazine", "core:9mm"); 6],
            ..Kit::default()
        };
        let maps = maps::open().unwrap();
        let map = maps.get(maps::Id::of(map).unwrap().number()).unwrap();
        let cast = Cast::of_raid(&map.raid().unwrap(), 0, chance).unwrap();
        let kinds = cast.kinds().unwrap();
        let loadout = kit.rules().unwrap();
        let raid = Raid::new(map.build(chance).unwrap(), chance, &loadout);
        let raid = (1..count).fold(raid, |raid, _| raid.with_player(&loadout));
        let raid = cast.ends(raid.with_waves(cast.waves(&kinds)), &kinds);
        let ways = Paths::new(raid.level(), BODY);
        Self {
            raid,
            ways,
            kit,
            goals: [None; MOST_PLAYERS],
        }
    }

    /// One step of all, each as far as they see. The time that the raid itself took is added up.
    fn step(&mut self, within: f32, took: &mut f64) -> Vec<Told> {
        let step = self.raid.state().step;
        if step % 600 == 0 {
            let new = self.kit.rules().unwrap();
            for who in 0..self.raid.state().players.count() as u8 {
                let loaded = self.raid.state().players[who].hands.loaded(0);
                let inside = [loaded.and_then(|loaded| loaded.magazine), None];
                let chambers = [loaded.and_then(|loaded| loaded.ready()), None];
                let magazines = new.magazines.iter().collect();
                let shells = new.shells;
                self.raid.change(
                    who,
                    &Change::Restock {
                        magazines,
                        shells,
                        inside,
                        chambers,
                    },
                );
                let (armour, plates) = (PROOF, [Armour::default(); 2]);
                self.raid.change(who, &Change::Wear { armour, plates });
            }
        }
        let mut commands: Commands = [None; MOST_PLAYERS];
        for (who, command) in (0u8..).zip(&mut commands) {
            if self.raid.state().players.get(who).is_some() {
                *command = Some(self.wants(who, step, within));
            }
        }
        let since = Instant::now();
        let told = self.raid.step_all(&commands);
        *took += since.elapsed().as_secs_f64();
        told
    }

    fn wants(&mut self, who: u8, step: u64, within: f32) -> Command {
        let now = self.raid.state();
        let (eye, from) = (now.players[who].eye(), now.players[who].position);
        let loaded = now.players[who].hands.loaded(0);
        let magazine = loaded.and_then(|loaded| loaded.magazine);
        if magazine.is_none_or(|magazine| magazine.rounds == 0) {
            let reload = step % 20 == 10;
            return Command {
                reload,
                ..Command::default()
            };
        }
        let alive = now.enemies.iter().flatten().filter(|one| !one.is_dead());
        let near = alive.map(|one| one.middle());
        let near = near.filter(|at| (*at - eye).length() < within);
        let seen = near.filter(|at| self.raid.level().is_seen(eye, *at));
        let away = |at: &Vec3| (*at - eye).length();
        if let Some(at) = seen.min_by(|a, b| away(a).total_cmp(&away(b))) {
            let to = at - eye;
            let flat = Vec3::new(to.x, 0.0, to.z).length();
            return Command {
                yaw: Turn::towards(to.x, to.z).unwrap_or_default(),
                pitch: Turn::towards(to.y, -flat).unwrap_or_default(),
                aiming: true,
                fire: step % 20 == 0,
                ..Command::default()
            };
        }
        let goal = &mut self.goals[usize::from(who)];
        if goal.is_none_or(|goal| (goal - from).length() < 3.0) {
            let mut rng = backup_sim::utils::rng::Rng::new(step ^ u64::from(who) << 40);
            *goal = self.ways.anywhere_near(from, 60.0, &mut rng);
        }
        let to = goal.unwrap_or(from);
        let next = self.ways.next(self.raid.level(), from, to).unwrap_or(to) - from;
        Command {
            forward: 1,
            sprint: step % 900 < 300,
            yaw: Turn::towards(next.x, next.z).unwrap_or_default(),
            ..Command::default()
        }
    }
}

#[test]
fn four_friends_get_through_a_wave_together() {
    for map in ["factory", "forest"] {
        let mut friends = Friends::new(map, 1, 4);
        let (mut took, mut kills) = (0.0, [0; 4]);
        let mut opens = false;
        for _ in 0..STEP_RATE * 60 * 6 {
            for told in friends.step(25.0, &mut took) {
                let who = told.who.map(usize::from);
                match told.event {
                    Event::Wounded { wound, .. } if wound.killed => kills[who.unwrap()] += 1,
                    Event::PortalOpened => opens = true,
                    _ => {}
                }
            }
            if opens {
                break;
            }
        }
        assert!(opens, "{map}: {kills:?}");
        let some = kills.iter().filter(|kills| **kills > 0).count();
        assert!(some >= 2, "{map}: {kills:?}");
    }
}

/// How many bytes a view and what happens take, as one of four gets them 20 times a second.
#[test]
fn what_a_player_is_sent_is_small() {
    for (map, minutes) in [("factory", 3), ("moor", 2)] {
        let mut friends = Friends::new(map, 1, 4);
        let (mut sends, mut hears) = (Sends::new(), Hears::new());
        let (mut took, mut wrote, mut told) = (0.0, 0.0, Vec::new());
        let (mut sizes, mut events, mut most, mut whole) = (Vec::new(), 0, 0, 0);
        for step in 1..=STEP_RATE * 60 * minutes {
            let happened = friends.step(25.0, &mut took);
            told.extend(
                happened
                    .into_iter()
                    .filter(|told| friends.raid.is_for(0, told)),
            );
            if step % 3 != 0 {
                continue;
            }
            let view = friends.raid.view(0);
            let since = Instant::now();
            let bytes = sends.view(&view, step);
            wrote += since.elapsed().as_secs_f64();
            assert!(*hears.view(&bytes).unwrap().view == view, "{map}: {step}");
            sizes.push(bytes.len());
            events += write_told(step.into(), &told).len();
            told.clear();
            most = most.max(view.enemies.iter().flatten().count());
            whole = whole.max(Sends::new().view(&view, step).len());
        }
        let first = sizes[0];
        let count = sizes.len();
        let mean = sizes.iter().sum::<usize>() / count;
        sizes[1..].sort_unstable();
        let (usual, longest) = (sizes[count / 2], sizes[count - 1]);
        println!(
            "{map}: a view {mean} bytes, half of them under {usual}, the longest {longest}, the first \
             {first}, whole ones up to {whole} with {most} enemies; events {} bytes each time; \
             {:.0} us to write",
            events / count,
            wrote / count as f64 * 1e6,
        );
        assert!(mean < 700 && longest < 4_000 && whole < 12_000, "{map}");
    }
}

/// How long a step takes by how many there are, whom enemies go for and who kills them. Only one
/// raid at a time, so that the times are right. `MAP` is the only map then.
#[test]
#[ignore = "only prints numbers"]
fn how_a_party_fares() {
    for map in ["moor", "forest", "dam", "factory"] {
        if std::env::var("MAP").is_ok_and(|only| only != map) {
            continue;
        }
        for count in 1..=MOST_PLAYERS {
            let mut friends = Friends::new(map, 1, count);
            let (mut took, mut viewed, mut views) = (0.0, 0.0, 0);
            let (mut kills, mut hurt, mut shares, mut waves) = ([0; 4], [0; 4], [0; 4], 0);
            let (mut worst, mut shown) = (0.0f64, 0);
            let steps = STEP_RATE * 60 * 5;
            for step in 0..steps {
                let before = took;
                let within = if map == "moor" { 60.0 } else { 25.0 };
                for told in friends.step(within, &mut took) {
                    let who = told.who.map_or(0, usize::from);
                    match told.event {
                        Event::Wounded { wound, .. } if wound.killed => kills[who] += 1,
                        Event::Hurt { .. } => hurt[who] += 1,
                        Event::WaveComes { .. } => waves += 1,
                        _ => {}
                    }
                }
                worst = worst.max(took - before);
                if step % 60 != 0 {
                    continue;
                }
                let since = Instant::now();
                let view = friends.raid.view(0);
                viewed += since.elapsed().as_secs_f64();
                views += 1;
                shown += view.enemies.iter().flatten().count();
                for one in friends.raid.state().enemies.iter().flatten() {
                    if let (Foe::Player(who), false) = (one.foe(), one.is_dead()) {
                        shares[usize::from(who)] += 1;
                    }
                }
            }
            let step = took / f64::from(steps) * 1e6;
            println!(
                "{map} {count}: {step:.0} us a step, {:.1} ms at worst, a view {:.0} us with {:.0}; \
                 {waves} waves, kills {kills:?}, hurt {hurt:?}, after them {shares:?}",
                worst * 1e3,
                viewed / f64::from(views) * 1e6,
                f64::from(shown as u32) / f64::from(views),
            );
        }
    }
}
