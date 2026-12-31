//! Raids on the moor and on Carpathia with everybody from the pack, played without a window: who hunts the player,
//! and the three ways out.

use std::time::Instant;

use backup::content::cast::Cast;
use backup::content::kit::Kit;
use backup::content::{maps, placeholders};
use backup_sim::STEP_RATE;
use backup_sim::enemies::{Mood, Role};
use backup_sim::health::Armour;
use backup_sim::level::Paths;
use backup_sim::player::{BODY, Posture};
use backup_sim::protocol::{Command, Did, Event};
use backup_sim::raid::Raid;
use backup_sim::utils::angle::Turn;
use backup_sim::utils::rng::Rng;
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
    kit: Kit,
    /// Where they are going while nobody is in sight.
    goal: Option<Vec3>,
}

fn raid(map: &str, chance: u64, skipped: usize, kit: &Kit) -> Raid {
    let maps = maps::open().unwrap();
    let map = maps.get(maps::Id::of(map).unwrap().number()).unwrap();
    let told = map.raid().unwrap();
    let cast = Cast::of_raid(&told, skipped, chance).unwrap();
    let kinds = cast.kinds().unwrap();
    let raid = Raid::new(map.build(chance).unwrap(), chance, &kit.rules().unwrap());
    cast.ends(raid.with_waves(cast.waves(&kinds)), &kinds)
}

impl Player {
    fn new(map: &str, chance: u64, skipped: usize) -> Self {
        let kit = Kit {
            weapons: [Some(placeholders::new_gun("weapons/smg9").unwrap()), None],
            magazines: vec![("core:smg9_magazine", "core:9mm"); 6],
            ..Kit::default()
        };
        let raid = raid(map, chance, skipped, &kit);
        let ways = Paths::new(raid.level(), BODY);
        Self {
            raid,
            ways,
            kit,
            goal: None,
        }
    }

    /// The nearest enemy who can be seen and hit from here.
    fn target(&self, within: f32) -> Option<Vec3> {
        let now = self.raid.state();
        let eye = now.players[0].eye();
        let alive = now.enemies.iter().flatten().filter(|one| !one.is_dead());
        let near = alive.map(|one| one.middle());
        let near = near.filter(|at| (*at - eye).length() < within);
        let seen = near.filter(|at| self.raid.level().is_seen(eye, *at));
        seen.min_by(|a, b| (*a - eye).length().total_cmp(&(*b - eye).length()))
    }

    /// Shoot at whoever is in sight and as near as this, three times a second, and otherwise go
    /// from one place to the next, if they do.
    fn fight(&mut self, within: f32, goes: bool) -> Vec<Event> {
        if self.raid.state().step % 600 == 1 {
            let new = self.kit.rules().unwrap();
            let now = self.raid.state().players[0].hands.loaded(0);
            let inside = [now.and_then(|loaded| loaded.magazine), None];
            let chambers = [now.and_then(|loaded| loaded.ready()), None];
            self.raid
                .restock(new.magazines.iter(), new.shells, inside, chambers);
        }
        let (step, eye) = (self.raid.state().step, self.raid.state().players[0].eye());
        let loaded = self.raid.state().players[0].hands.loaded(0);
        let magazine = loaded.and_then(|loaded| loaded.magazine);
        if magazine.is_none_or(|magazine| magazine.rounds == 0) {
            self.raid.wear(PROOF, [Armour::default(); 2]);
            let reload = step % 20 == 10;
            return self.raid.step(&Command {
                reload,
                ..Command::default()
            });
        }
        if let Some(at) = self.target(within) {
            self.raid.wear(PROOF, [Armour::default(); 2]);
            let to = at - eye;
            let flat = Vec3::new(to.x, 0.0, to.z).length();
            return self.raid.step(&Command {
                yaw: Turn::towards(to.x, to.z).unwrap_or_default(),
                pitch: Turn::towards(to.y, -flat).unwrap_or_default(),
                aiming: true,
                fire: step % 20 == 0,
                ..Command::default()
            });
        }
        if goes && self.goal.is_none_or(|goal| self.away(goal) < 3.0) {
            let places = &self.raid.level().arrivals.places;
            // A small level names none, or only a few that enemies come from.
            self.goal = match places.is_empty() {
                true => self.ways.anywhere(&mut Rng::new(step)),
                false => Some(places[(step as usize * 13 + 7) % places.len()]),
            };
        }
        let goal = self.goal.filter(|_| goes);
        self.step(goal, Posture::Standing, step % 900 < 400)
    }

    /// One step on the way to somewhere, or of standing there.
    fn step(&mut self, to: Option<Vec3>, posture: Posture, runs: bool) -> Vec<Event> {
        self.raid.wear(PROOF, [Armour::default(); 2]);
        self.go(to, posture, runs)
    }

    fn walk_bare(&mut self, to: Vec3) -> Vec<Event> {
        self.go(Some(to), Posture::Standing, false)
    }

    fn go(&mut self, to: Option<Vec3>, posture: Posture, runs: bool) -> Vec<Event> {
        let from = self.raid.state().players[0].position;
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
        (self.raid.state().players[0].position - to).length()
    }
}

/// The raid at the moment when a way out opens, which is once the time of the wave is over.
fn opened(map: &str, chance: u64) -> Player {
    let mut player = Player::new(map, chance, 0);
    for _ in 0..STEP_RATE * 60 * 12 {
        if player
            .fight(60.0, ["moor", "carpathia"].contains(&map))
            .contains(&Event::PortalOpened)
        {
            return player;
        }
    }
    panic!("{map} {chance}: no way out opens");
}

/// Where the ways out are that are open now.
fn ways_out(player: &Player) -> Vec<Vec3> {
    let open = player.raid.state().portals.iter().flatten();
    open.map(|portal| portal.position).collect()
}

/// How far it is to walk to each of them.
fn walks(player: &mut Player) -> Vec<f32> {
    let from = player.raid.state().players[0].position;
    let all = ways_out(player).into_iter();
    all.map(|to| {
        let far = player.ways.far(player.raid.level(), from, to);
        far.expect("there is a way to every one")
    })
    .collect()
}

#[test]
fn three_to_five_ways_out_open_far_from_each_other_and_one_is_never_far() {
    ways_out_open("moor", 220.0, 8);
    ways_out_open("carpathia", 90.0, 4);
}

/// Fewer, and each can be reached, on the land as well as below it.
#[test]
fn two_or_three_ways_out_open_in_the_quarry() {
    for chance in 0..6 {
        let mut player = opened("quarry", chance);
        let far = walks(&mut player);
        println!("quarry {chance}: {far:?} {:?}", ways_out(&player));
        assert!((2..=3).contains(&far.len()), "{chance}: {far:?}");
        let nearest = far.iter().copied().fold(f32::INFINITY, f32::min);
        assert!(nearest < 180.0, "{chance}: {far:?}");
    }
}

/// So far from each other, while at least so many hunters and snipers are about.
fn ways_out_open(map: &str, apart: f32, hunt: usize) {
    let mut all = Vec::new();
    for chance in 0..6 {
        let mut player = opened(map, chance);
        let now = player.raid.snapshot();
        let places = ways_out(&player);
        assert!((3..=5).contains(&places.len()), "{chance}: {places:?}");
        for (i, one) in places.iter().enumerate() {
            for other in &places[..i] {
                let far = (*one - *other).length();
                assert!(far >= apart, "{map} {chance}: {far} m from {one:?}");
            }
        }
        let far = walks(&mut player);
        // They do not keep the way out closed.
        let enemies = now.enemies.iter().flatten().filter(|one| !one.is_dead());
        assert!(enemies.filter(|one| one.kind().stalks.is_some()).count() >= hunt);
        let open = now.portals[0].unwrap().left / STEP_RATE;
        assert_eq!(open, 60);
        // Whoever walks and never runs gets to the nearest while it is open.
        let nearest = far.iter().copied().fold(f32::INFINITY, f32::min);
        println!("{map} {chance}: {far:?}");
        assert!(nearest < 3.0 * open as f32, "{map} {chance}: {far:?}");
        all.push(places);
    }
    assert_eq!(ways_out(&opened(map, 2)), all[2]);
    assert!(all.windows(2).all(|two| two[0] != two[1]), "{all:?}");
    let counts: std::collections::BTreeSet<_> = all.iter().map(Vec::len).collect();
    assert!(counts.len() > 1, "always {counts:?}");
}

#[test]
fn whoever_sets_out_at_once_gets_through_the_nearest() {
    for (map, chance) in [
        ("moor", 2),
        ("moor", 6),
        ("carpathia", 2),
        ("carpathia", 5),
        ("quarry", 2),
        ("quarry", 3),
    ] {
        let mut player = opened(map, chance);
        let far = walks(&mut player);
        let near = (0..far.len()).min_by(|a, b| far[*a].total_cmp(&far[*b]));
        let to = ways_out(&player)[near.unwrap()];
        let mut left = false;
        let mut steps = 0;
        while !left && player.raid.state().is_open() {
            let events = player.step(Some(to), Posture::Standing, steps % 600 < 300);
            left = events.contains(&Event::Escaped);
            steps += 1;
        }
        println!("{map} {chance}: {} s", steps / STEP_RATE);
        assert!(left, "{map} {chance}: {} m away", player.away(to));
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
        assert_eq!(all.len(), 16, "{chance}");
        for at in &all {
            assert!(player.away(*at) > 110.0, "{chance}: {at:?}");
        }
        let quiet = STEP_RATE * 89;
        for _ in 0..quiet {
            let events = player.step(None, Posture::Prone, false);
            let comes = events.iter().any(|e| matches!(e, Event::WaveComes { .. }));
            assert!(!comes, "{chance}");
        }
        assert_eq!(hunting(&player).len(), 16, "{chance}");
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

/// Whoever lies there can be searched, but not those of the flood.
#[test]
fn every_body_but_those_of_the_flood_can_be_searched() {
    let maps = maps::open().unwrap();
    let map = maps.get(maps::Id::of("moor").unwrap().number()).unwrap();
    let told = map.raid().unwrap();
    let cast = Cast::of_raid(&told, 0, 4).unwrap();
    // Nobody has nothing on them, whichever number they have.
    for who in 0..cast.most() {
        let npc = cast.npc(who);
        assert!(
            (0..9).any(|seed| npc.loot(seed).next().is_some()),
            "{}",
            npc.id
        );
    }
    let mut player = Player::new("moor", 4, 0);
    let mut searched = [0; 3];
    for _ in 0..STEP_RATE * 60 * 8 {
        player.fight(200.0, true);
        let now = player.raid.state();
        for enemy in now.enemies.iter().flatten().filter(|one| one.is_dead()) {
            assert_eq!(enemy.is_searchable(), enemy.since > 66);
        }
        let lie = now
            .enemies
            .iter()
            .flatten()
            .filter(|one| one.is_searchable());
        searched = lie.fold([0; 3], |mut all, one| {
            all[one
                .kind()
                .stalks
                .map_or(0, |stalks| 1 + usize::from(stalks.role == Role::Hunter))] += 1;
            all
        });
        if searched.iter().all(|count| *count > 0) {
            break;
        }
    }
    assert!(searched.iter().all(|count| *count > 0), "{searched:?}");
    let now = player.raid.snapshot();
    let lie = (0u8..).zip(&now.enemies);
    let lie = lie.filter(|(_, one)| one.is_some_and(|one| one.is_searchable()));
    for (who, _) in lie {
        let mut near = player.raid.clone();
        near.put_enemy(who.into(), now.players[0].position);
        assert_eq!(
            near.state().body_near(0, 2.0).map(|(who, _)| who),
            Some(who)
        );
    }
    // After the last wave only the flood comes.
    let mut late = Player::new("moor", 4, 99);
    let mut dead = 0;
    for _ in 0..STEP_RATE * 60 * 8 {
        late.fight(60.0, false);
        let now = late.raid.state();
        let flood = now.enemies.iter().flatten();
        let flood = flood.filter(|one| one.kind().stalks.is_none() && one.is_dead());
        for one in flood {
            assert!(!one.is_searchable());
            dead += 1;
        }
        let near = now.body_near(0, 1000.0);
        let near = near.and_then(|(who, _)| now.enemies[usize::from(who)]);
        if let Some(one) = near {
            assert!(one.kind().stalks.is_some());
        }
        if dead > 200 {
            break;
        }
    }
    assert!(dead > 200);
}

/// Without any armour, in the open, from whoever is up there.
#[test]
fn nobody_dies_of_the_first_shot_that_hits() {
    let mut hits = 0;
    for chance in 0..6 {
        let mut player = Player::new("moor", chance, 0);
        let places = player.raid.level().lookouts.clone();
        let goal = places[(chance as usize * 41 + 5) % places.len()];
        for _ in 0..STEP_RATE * 240 {
            let events = player.walk_bare(goal);
            let hurt = events.iter().find_map(|event| match event {
                Event::Hurt { wound, .. } => Some(*wound),
                _ => None,
            });
            if let Some(wound) = hurt {
                hits += 1;
                assert!(!wound.killed, "{chance}: {wound:?}");
                assert!(!player.raid.state().players[0].health.is_dead());
                break;
            }
        }
    }
    assert!(hits >= 4, "{hits}");
}

#[test]
#[ignore = "only prints numbers"]
fn how_long_the_waves_take() {
    for (name, within, goes) in [
        ("stands, 40 m", 40.0, false),
        ("walks, 40 m", 40.0, true),
        ("walks, 120 m", 120.0, true),
    ] {
        for chance in 0..3 {
            let mut player = Player::new("moor", chance, 0);
            let (mut began, mut took, mut most) = (0, Vec::new(), 0);
            let mut again = 0;
            while took.len() < 10 && !player.raid.is_over() {
                let events = player.fight(within, goes);
                let now = player.raid.state();
                let first = now.enemies[..player.raid.in_waves()].iter().flatten();
                again = again.max(first.clone().map(|one| one.before()).max().unwrap_or(0));
                most = most.max(first.filter(|one| !one.is_dead()).count());
                for event in events {
                    match event {
                        Event::WaveComes { .. } => began = now.step,
                        Event::PortalOpened => took.push((now.step - began) / 60),
                        _ => {}
                    }
                }
            }
            println!("{name}, {chance}: {took:?} s, {most} at once, again {again}");
        }
    }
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
                    if let Event::Crossfire { .. } = event {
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
    for (map, wave) in [
        ("dam", 9),
        ("moor", 0),
        ("moor", 9),
        ("carpathia", 0),
        ("carpathia", 9),
        ("quarry", 0),
        ("quarry", 9),
    ] {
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

/// What there is to see and hear of fights between factions, beside the same raids without any. `MAP`
/// is the only map then. The time of a step is only right with `ALONE`, one raid after the other.
#[test]
#[ignore = "only prints numbers"]
fn how_factions_fight() {
    let ways = [
        ("moor", true),
        ("forest", true),
        ("dam", true),
        ("factory", true),
    ];
    let mut all = Vec::new();
    for (map, goes) in ways {
        if std::env::var("MAP").is_ok_and(|only| only != map) {
            continue;
        }
        let chances = 4;
        for chance in 0..chances {
            for fights in [true, false] {
                let raid = move || faction_raid(map, goes, chance, fights);
                match std::env::var("ALONE") {
                    Ok(_) => println!("{}", raid()),
                    Err(_) => all.push(std::thread::spawn(raid)),
                }
            }
        }
    }
    for one in all {
        println!("{}", one.join().unwrap());
    }
}

fn faction_raid(map: &str, goes: bool, chance: u64, fights: bool) -> String {
    use backup_sim::enemies::Foe;
    let mut player = Player::new(map, chance, 0);
    if !fights {
        player.raid = raid_without_factions(map, chance, &player.kit);
    }
    // Whoever shoots at all in sight, and always hits, leaves nobody for the others.
    let within = if map == "moor" { 60.0 } else { 6.0 };
    let minutes = 6;
    let (mut own, mut others, mut hurt, mut crossed) = (0, 0, 0, 0);
    let (mut busy, mut near, mut begun, mut last) = (0, 0, 0, 0u32);
    let mut waves = 0;
    let steps = STEP_RATE * 60 * minutes;
    let since = Instant::now();
    for step in 0..steps {
        for event in player.fight(within, goes) {
            match event {
                Event::Wounded { wound, .. } if wound.killed => own += 1,
                Event::Crossfire { wound, .. } => {
                    crossed += 1;
                    others += u32::from(wound.killed);
                }
                Event::Hurt { .. } => hurt += 1,
                Event::WaveComes { .. } => waves += 1,
                _ => {}
            }
        }
        let now = player.raid.state();
        let mut fighting = now
            .enemies
            .iter()
            .flatten()
            .filter(|one| !one.is_dead() && one.foe() != Foe::Player(0))
            .map(|one| player.away(one.position))
            .fold(f32::MAX, f32::min);
        if fighting == f32::MAX {
            fighting = 9999.0
        } else {
            if step > last + STEP_RATE * 5 || last == 0 {
                begun += 1;
            }
            last = step;
            busy += 1;
        }
        near += u32::from(fighting < 80.0);
    }
    let share = |n: u32| n * 100 / steps;
    format!(
        "{map:8} goes {goes:5} {chance} factions {fights:5}: waves {waves}, player killed {own}, others {others} \
         ({crossed} hits), hurt {hurt}, fights {begun}, busy {}%, within 80 m {}%, step {:.3} ms",
        share(busy),
        share(near),
        since.elapsed().as_secs_f32() * 1000.0 / steps as f32
    )
}

/// How deer get on, and what is different for the player beside the same raids without any. The time
/// of a step is only right with `ALONE`.
#[test]
#[ignore = "only prints numbers"]
fn how_deer_live() {
    let mut all = Vec::new();
    for map in ["moor", "forest"] {
        for chance in 0..4 {
            for there in [true, false] {
                let raid = move || deer_raid(map, chance, there);
                match std::env::var("ALONE") {
                    Ok(_) => println!("{}", raid()),
                    Err(_) => all.push(std::thread::spawn(raid)),
                }
            }
        }
    }
    for one in all {
        println!("{}", one.join().unwrap());
    }
}

fn deer_raid(map: &str, chance: u64, there: bool) -> String {
    let mut player = Player::new(map, chance, 0);
    if !there {
        player.raid = raid_without_deer(map, chance, &player.kit);
    }
    let within = if map == "moor" { 60.0 } else { 6.0 };
    let deer = |raid: &Raid| -> Vec<(Vec3, Mood)> {
        let all = raid.state().enemies.iter().flatten();
        let alive = all.filter(|one| one.is_game() && !one.is_dead());
        alive.map(|one| (one.position, one.mood)).collect()
    };
    let first: Vec<_> = deer(&player.raid).iter().map(|one| one.0).collect();
    let (mut own, mut shot, mut hurt, mut ran, mut seen, mut alive) = (0, 0, 0, 0, 0, 0);
    let (steps, since) = (STEP_RATE * 60 * 6, Instant::now());
    for _ in 0..steps {
        for event in player.fight(within, true) {
            match event {
                Event::Wounded { wound, .. } if wound.killed => own += 1,
                Event::Crossfire { who, wound, .. } if wound.killed => {
                    let one = player.raid.state().enemies[usize::from(who)];
                    shot += u32::from(one.is_some_and(|one| one.is_game()));
                }
                Event::Hurt { .. } => hurt += 1,
                _ => {}
            }
        }
        let now = deer(&player.raid);
        alive += now.len();
        ran += now.iter().filter(|one| one.1 == Mood::Hunting).count();
        seen += u32::from(now.iter().any(|one| player.away(one.0) < 90.0));
    }
    let first: Vec<_> = first
        .iter()
        .map(|at| [at.x.round(), at.z.round()])
        .collect();
    format!(
        "{map:7} {chance} deer {there:5}: player killed {own}, hurt {hurt}; deer alive {:.1}, shot by hunters {shot}, \
         each runs {}%, within 90 m {}%, step {:.3} ms, at first {first:?}",
        alive as f32 / steps as f32,
        ran * 100 / alive.max(1),
        seen * 100 / steps,
        since.elapsed().as_secs_f32() * 1000.0 / steps as f32
    )
}

fn raid_without_deer(map: &str, chance: u64, kit: &Kit) -> Raid {
    let maps = maps::open().unwrap();
    let map = maps.get(maps::Id::of(map).unwrap().number()).unwrap();
    let mut raid = map.raid().unwrap();
    if let Some(roamers) = &mut raid.roamers {
        let is_deer = |of: &[String]| of.iter().any(|id| id == "core:hind");
        roamers.groups.retain(|group| !is_deer(&group.of));
    }
    let cast = Cast::of_raid(&raid, 0, chance).unwrap();
    let kinds = cast.kinds().unwrap();
    let raid = Raid::new(map.build(chance).unwrap(), chance, &kit.rules().unwrap());
    cast.ends(raid.with_waves(cast.waves(&kinds)), &kinds)
}

fn raid_without_factions(map: &str, chance: u64, kit: &Kit) -> Raid {
    let maps = maps::open().unwrap();
    let map = maps.get(maps::Id::of(map).unwrap().number()).unwrap();
    let cast = Cast::of_raid(&map.raid().unwrap(), 0, chance).unwrap();
    let mut kinds = cast.kinds().unwrap();
    for kind in &mut kinds {
        kind.faction = None;
    }
    let raid = Raid::new(map.build(chance).unwrap(), chance, &kit.rules().unwrap());
    cast.ends(raid.with_waves(cast.waves(&kinds)), &kinds)
}
