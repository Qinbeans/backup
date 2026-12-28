//! Raids on the moor with everybody from the pack, played without a window: who hunts the player,
//! and the three ways out.

use std::time::Instant;

use backup::content::cast::Cast;
use backup::content::kit::Kit;
use backup::content::{maps, placeholders};
use backup_sim::STEP_RATE;
use backup_sim::enemies::Role;
use backup_sim::health::Armour;
use backup_sim::level::Paths;
use backup_sim::player::{BODY, Posture};
use backup_sim::protocol::{Command, Did, Event};
use backup_sim::raid::Raid;
use backup_sim::utils::angle::Turn;
use backup_sim::utils::vec3::Vec3;

/// Nothing gets through this, for whoever has to see all of it.
const PROOF: [Armour; 4] = [Armour {
    holds: 9999,
    rating: 250,
}; 4];

/// Somebody who goes about and does not shoot unless they are told to.
#[derive(Clone)]
struct Player {
    raid: Raid,
    ways: Paths,
}

fn raid(map: &str, chance: u64, skipped: usize) -> Raid {
    let maps = maps::open().unwrap();
    let map = maps.get(maps::Id::of(map).unwrap().number()).unwrap();
    let kit = Kit {
        weapons: [Some(placeholders::new_gun("weapons/smg9").unwrap()), None],
        magazines: vec![("core:smg9_magazine", "core:9mm"); 6],
        ..Kit::default()
    };
    let told = map.raid().unwrap();
    let cast = Cast::of_raid(&told, skipped, chance).unwrap();
    let kinds = cast.kinds().unwrap();
    let raid = Raid::new(map.build(chance).unwrap(), chance, &kit.rules().unwrap());
    cast.ends(raid.with_waves(cast.waves(&kinds)), &kinds)
}

impl Player {
    fn new(map: &str, chance: u64, skipped: usize) -> Self {
        let raid = raid(map, chance, skipped);
        let ways = Paths::new(raid.level(), BODY);
        Self { raid, ways }
    }

    /// One step on the way to somewhere, or of standing there.
    fn step(&mut self, to: Option<Vec3>, posture: Posture, runs: bool) -> Vec<Event> {
        self.raid.wear(PROOF, [Armour::default(); 2]);
        let from = self.raid.state().player.position;
        let mut command = Command {
            posture,
            sprint: runs,
            ..Command::default()
        };
        if let Some(to) = to {
            let next = self.ways.next(self.raid.level(), from, to).unwrap_or(to) - from;
            command.yaw = Turn::towards(next.x, next.z).unwrap_or_default();
            command.forward = 1;
        }
        self.raid.step(&command)
    }

    fn away(&self, to: Vec3) -> f32 {
        (self.raid.state().player.position - to).length()
    }
}

/// The raid at the moment when a way out opens, which is once the time of the wave is over.
fn opened(map: &str, chance: u64) -> Player {
    let mut player = Player::new(map, chance, 0);
    for _ in 0..STEP_RATE * 60 * 8 {
        if player
            .step(None, Posture::Standing, false)
            .contains(&Event::PortalOpened)
        {
            return player;
        }
    }
    panic!("{map} {chance}: no way out opens");
}

#[test]
fn three_ways_out_open_far_from_each_other_and_one_is_never_far() {
    let mut all = Vec::new();
    for chance in 0..3 {
        let mut player = opened("moor", chance);
        let now = player.raid.snapshot();
        let places = now.portals.map(|portal| portal.unwrap().position);
        for (i, one) in places.iter().enumerate() {
            for other in &places[..i] {
                let apart = (*one - *other).length();
                assert!(apart >= 220.0, "{chance}: {apart} m from {one:?}");
            }
        }
        let far = places.map(|to| {
            let level = player.raid.level();
            let far = player.ways.far(level, now.player.position, to);
            far.expect("there is a way to every one")
        });
        // They do not keep the way out closed.
        let enemies = now.enemies.iter().flatten().filter(|one| !one.is_dead());
        assert!(enemies.filter(|one| one.kind().stalks.is_some()).count() > 7);
        let open = now.portals[0].unwrap().left / STEP_RATE;
        // Whoever walks and never runs gets to the nearest while it is open.
        let nearest = far.into_iter().fold(f32::INFINITY, f32::min);
        assert!(nearest < 3.0 * open as f32, "{chance}: {far:?}");
        all.push(places);
    }
    let again = opened("moor", 2).raid.snapshot();
    assert_eq!(again.portals.map(|one| one.unwrap().position), all[2]);
    assert!(all.windows(2).all(|two| two[0] != two[1]), "{all:?}");
}

#[test]
fn one_can_leave_through_every_one_of_them() {
    let opened = opened("moor", 6);
    for which in 0..3 {
        let mut player = opened.clone();
        let to = player.raid.state().portals[which].unwrap().position;
        let mut left = false;
        let mut steps = 0;
        while !left && player.raid.state().is_open() {
            let events = player.step(Some(to), Posture::Standing, steps % 600 < 300);
            left = events.contains(&Event::Escaped);
            steps += 1;
        }
        println!("{which}: {} s", steps / STEP_RATE);
        assert!(left, "{which}: {} m away", player.away(to));
        assert!(player.raid.is_over());
    }
}

#[test]
fn everywhere_else_there_is_one_and_nobody_who_hunts() {
    for map in ["factory", "forest", "dam"] {
        let player = opened(map, 2);
        let now = player.raid.state();
        assert_eq!(now.portals.iter().flatten().count(), 1, "{map}");
        let hunts = now.enemies.iter().flatten();
        let hunts = hunts.filter(|one| one.kind().stalks.is_some());
        assert_eq!(hunts.count(), 0, "{map}");
    }
}

#[test]
fn they_hunt_from_the_beginning_and_between_the_waves() {
    let hunting = |player: &Player| {
        let enemies = player.raid.state().enemies.iter().flatten();
        let enemies = enemies.filter(|one| one.kind().stalks.is_some() && !one.is_dead());
        enemies.map(|one| one.position).collect::<Vec<_>>()
    };
    for chance in 0..2 {
        let mut player = Player::new("moor", chance, 0);
        let all = hunting(&player);
        assert_eq!(all.len(), 15, "{chance}");
        for at in &all {
            assert!(player.away(*at) > 110.0, "{chance}: {at:?}");
        }
        let quiet = STEP_RATE * 89;
        for _ in 0..quiet {
            let events = player.step(None, Posture::Prone, false);
            let comes = events.iter().any(|e| matches!(e, Event::WaveComes { .. }));
            assert!(!comes, "{chance}");
        }
        assert_eq!(hunting(&player).len(), 15, "{chance}");
    }
}

#[test]
fn the_same_seed_gives_the_same_hunt() {
    let play = || {
        let mut player = Player::new("moor", 9, 0);
        let goal = player.raid.level().arrivals.places[300];
        for step in 0..STEP_RATE * 200 {
            player.step(Some(goal), Posture::Standing, step % 900 < 400);
        }
        player.raid.state().checksum()
    };
    assert_eq!(play(), play());
}

#[test]
#[ignore = "only prints numbers"]
fn how_the_hunt_goes() {
    type Way = (&'static str, bool, bool, Posture, bool);
    let ways: [Way; 5] = [
        ("stands", false, false, Posture::Standing, false),
        ("lies", false, false, Posture::Prone, false),
        ("walks", true, false, Posture::Standing, false),
        ("runs", true, true, Posture::Standing, false),
        ("shoots", false, false, Posture::Crouching, true),
    ];
    for (name, goes, runs, posture, shoots) in ways {
        for chance in 0..3 {
            let mut player = Player::new("moor", chance, 0);
            let places = player.raid.level().arrivals.places.clone();
            let mut goal = places[(chance as usize * 97 + 31) % places.len()];
            let mut told = [[0u32; 4]; 2];
            let mut first = [[0f32; 3]; 2];
            let (mut hurt, mut nearest, mut longest) = (0, [f32::MAX; 2], 0f32);
            let mut furthest = 0f32;
            let mut friends = 0;
            let since = Instant::now();
            let steps = STEP_RATE * 270;
            for step in 0..steps {
                if goes && player.away(goal) < 3.0 {
                    goal = places[(step as usize * 13 + 7) % places.len()];
                }
                let began = Instant::now();
                let events = if shoots && step % 600 == 0 {
                    let one = Command {
                        fire: true,
                        posture,
                        ..Command::default()
                    };
                    player.raid.wear(PROOF, [Armour::default(); 2]);
                    player.raid.step(&one)
                } else {
                    player.step(goes.then_some(goal), posture, runs)
                };
                longest = longest.max(began.elapsed().as_secs_f32() * 1000.0);
                let seconds = step as f32 / STEP_RATE as f32;
                let now = player.raid.state();
                let role = |who: u8| {
                    let one = now.enemies[usize::from(who)].as_ref()?;
                    Some(one.kind().stalks?.role)
                };
                for event in &events {
                    if let Event::FriendlyFire { .. } = event {
                        friends += 1;
                    }
                    if let Event::Hurt { .. } = event {
                        hurt += 1;
                    }
                    let Event::Enemy { who, did, at } = event else {
                        continue;
                    };
                    let Some(role) = role(*who) else { continue };
                    let which = match did {
                        Did::Noticed => 0,
                        Did::WoundUp => 1,
                        Did::Fired => 2,
                        _ => continue,
                    };
                    let i = usize::from(role == Role::Hunter);
                    told[i][which] += 1;
                    if told[i][which] == 1 {
                        first[i][which] = seconds;
                    }
                    if which == 2 {
                        furthest = furthest.max(player.away(*at));
                    }
                }
                for one in now.enemies.iter().flatten().filter(|one| !one.is_dead()) {
                    if let Some(stalks) = one.kind().stalks {
                        let i = usize::from(stalks.role == Role::Hunter);
                        nearest[i] = nearest[i].min(player.away(one.position));
                    }
                }
            }
            let took = since.elapsed().as_secs_f32() * 1000.0 / steps as f32;
            println!(
                "{name} {chance}: snipers noticed/aimed/fired {:?} first {:.0?}, hunters {:?} first {:.0?}, \
                 hurt {hurt}, friends {friends}, nearest {nearest:.0?}, furthest shot {furthest:.0}, step {took:.3} ms, longest {longest:.1} ms",
                &told[0][..3],
                first[0],
                &told[1][..3],
                first[1]
            );
        }
    }
}

/// Whole waves at once, as nobody shoots at them.
#[test]
#[ignore = "only prints numbers"]
fn how_long_a_step_takes() {
    for (map, wave) in [("dam", 0), ("dam", 9), ("moor", 0), ("moor", 9)] {
        let mut player = Player::new(map, 5, wave);
        let (mut most, mut all) = (0, Vec::new());
        for _ in 0..STEP_RATE * 180 {
            let began = Instant::now();
            player.step(None, Posture::Standing, false);
            all.push(began.elapsed().as_secs_f32() * 1000.0);
            let enemies = player.raid.state().enemies.iter().flatten();
            most = most.max(enemies.filter(|one| !one.is_dead()).count());
        }
        let mean = all.iter().sum::<f32>() / all.len() as f32;
        all.sort_by(f32::total_cmp);
        let [half, few, one] = [2, 100, 1000].map(|of| all[all.len() - 1 - all.len() / of]);
        println!(
            "{map}, wave {}: at most {most} alive, a step takes {mean:.3} ms, the middle {half:.3}, \
             one of 100 {few:.2}, one of 1000 {one:.2}, the longest {:.1}",
            wave + 1,
            all[all.len() - 1]
        );
    }
}
