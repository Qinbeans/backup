//! Whole raids, all ten waves of them, with everybody from the pack, played without a window.

use backup::content::cast::Cast;
use backup::content::kit::Kit;
use backup::content::{maps, placeholders};
use backup_sim::STEP_RATE;
use backup_sim::enemies::{Enemy, Faction, Role};
use backup_sim::health::Armour;
use backup_sim::level::Paths;
use backup_sim::player::BODY;
use backup_sim::protocol::{Command, Did, Event, Snapshot};
use backup_sim::raid::Raid;
use backup_sim::utils::angle::Turn;
use backup_sim::utils::vec3::Vec3;

/// Nothing gets through this, for whoever has to see all of it.
const PROOF: [Armour; 4] = [Armour {
    holds: 9999,
    rating: 250,
}; 4];

const WAVES: u8 = 10;
/// Steps for which the way out is open here. In the game it is a minute, of nothing.
const OPEN: u32 = STEP_RATE * 20;

/// Somebody with an SMG9 who never runs out of magazines and cannot be hurt. They wait for whoever
/// comes, and shoot at who is in sight.
struct Player {
    raid: Raid,
    ways: Paths,
    kit: Kit,
}

impl Player {
    fn new(map: &str, chance: u64) -> Self {
        let maps = maps::open().unwrap();
        let map = maps.get(maps::Id::of(map).unwrap().number()).unwrap();
        let level = map.build(chance).unwrap();
        let ways = Paths::new(&level, BODY);
        let kit = Kit {
            weapons: [Some(placeholders::new_gun("weapons/smg9").unwrap()), None],
            magazines: vec![("core:smg9_magazine", "core:9mm"); 6],
            ..Kit::default()
        };
        let mut cast = Cast::of_raid(&map.raid().unwrap(), 0, chance).unwrap();
        cast.stays = OPEN;
        let kinds = cast.kinds().unwrap();
        let raid = Raid::new(level, chance, &kit.rules().unwrap());
        let raid = raid.with_waves(cast.waves(&kinds));
        Self {
            raid: cast.ends(raid, &kinds),
            ways,
            kit,
        }
    }

    /// The nearest one that a shot would get to, and where to aim.
    fn target(&self) -> Option<Vec3> {
        let now = self.raid.state();
        let eye = now.players[0].eye();
        let alive = now.enemies.iter().flatten().filter(|one| !one.is_dead());
        // The body, or else the head that looks over something.
        let seen = alive.filter_map(|one| {
            let head = one.feet() + Vec3::new(0.0, one.kind().eyes, 0.0);
            let is_open =
                |at: &Vec3| (*at - eye).length() < 30.0 && self.raid.level().is_seen(eye, *at);
            [one.middle(), head].into_iter().find(is_open)
        });
        seen.min_by(|a, b| (*a - eye).length().total_cmp(&(*b - eye).length()))
    }

    /// What they do now, and if they want to get out, where they go.
    fn command(&mut self, leaves: bool) -> Command {
        let now = self.raid.snapshot();
        let mut command = Command {
            // Three shots a second, as fast as somebody aims.
            reload: now.step % 20 == 10 && is_empty(&now),
            aiming: true,
            ..Command::default()
        };
        let look = |command: &mut Command, to: Vec3| {
            let flat = Vec3::new(to.x, 0.0, to.z).length();
            command.yaw = Turn::towards(to.x, to.z).unwrap_or_default();
            command.pitch = Turn::towards(to.y, -flat).unwrap_or_default();
        };
        // Some may be left when a wave is over: whoever wants to leave does not wait for them.
        let is_off = leaves && now.is_open();
        if let Some(at) = self.target().filter(|_| !is_off) {
            look(&mut command, at - now.players[0].eye());
            command.fire = now.step % 20 == 0;
        } else if let Some(portal) = now
            .nearest_portal(now.players[0].position)
            .filter(|_| leaves)
        {
            let from = now.players[0].position;
            let next = self.ways.next(self.raid.level(), from, portal.position);
            let mut to = next.unwrap_or(portal.position) - from;
            to.y = 0.0;
            look(&mut command, to);
            command.forward = 1;
        }
        command
    }

    fn step(&mut self, leaves: bool) -> Vec<Event> {
        self.raid.wear(PROOF, [Armour::default(); 3]);
        if self.raid.state().step % 600 == 1 {
            let new = self.kit.rules().unwrap();
            let now = self.raid.state().players[0].hands.loaded(0);
            let inside = [now.and_then(|loaded| loaded.magazine), None];
            let chambers = [now.and_then(|loaded| loaded.ready()), None];
            self.raid
                .restock(new.magazines.iter(), new.shells, inside, chambers);
        }
        let command = self.command(leaves);
        self.raid.step(&command)
    }
}

/// Whether the gun has nothing left to fire.
fn is_empty(now: &Snapshot) -> bool {
    let loaded = now.players[0].hands.loaded(0);
    loaded.is_some_and(|loaded| loaded.magazine.is_none_or(|magazine| magazine.rounds == 0))
}

/// What became of one wave.
#[derive(Debug, Default)]
struct Played {
    seconds: u32,
    /// Seconds until the first of them was in sight.
    met: Option<u32>,
    came: usize,
    /// The most that were alive at the same time.
    at_once: usize,
    /// How many are left when it is over.
    left: usize,
}

/// Every wave, until the way out after the last one, or into the flood.
fn play(map: &str, chance: u64, leaves: bool) -> (Vec<Played>, Vec<Event>) {
    let mut player = Player::new(map, chance);
    let (mut all, mut told) = (Vec::<Played>::new(), Vec::new());
    let mut began = 0;
    for _ in 0..STEP_RATE * 60 * 40 {
        let last = player.raid.state().wave + 1 >= WAVES;
        let events = player.step(leaves && last);
        let now = player.raid.state();
        let alive = || now.enemies.iter().flatten().filter(|one| !one.is_dead());
        for enemy in alive() {
            let body = enemy.kind().body;
            assert!(!body.is_stuck(player.raid.level(), enemy.position));
        }
        for event in &events {
            match event {
                Event::WaveComes { .. } => {
                    began = now.step;
                    all.push(Played::default());
                }
                Event::PortalOpened => {
                    let wave = all.last_mut().unwrap();
                    wave.seconds = ((now.step - began) / u64::from(STEP_RATE)) as u32;
                    wave.came = now.enemies.iter().flatten().count();
                    // Deer are of no wave, and no wave waits for a boss who keeps to a place, and their guards.
                    let guards = |one: &Enemy| {
                        let stalks = one.kind().stalks;
                        stalks.is_some_and(|stalks| matches!(stalks.role, Role::Guard { .. }))
                    };
                    let is_kept = alive().any(|one| one.kind().keeps > 0);
                    let stays = |one: &Enemy| one.kind().keeps > 0 || is_kept && guards(one);
                    wave.left = alive().filter(|one| !one.is_game() && !stays(one)).count();
                }
                Event::PortalClosed | Event::FloodComes | Event::Escaped => {}
                _ => continue,
            }
            told.push(*event);
        }
        let is_met = player.target().is_some();
        let now = player.raid.state();
        if let Some(wave) = all.last_mut().filter(|_| !now.is_open()) {
            let alive = now.enemies.iter().flatten().filter(|one| !one.is_dead());
            wave.at_once = wave.at_once.max(alive.count());
            if is_met {
                let seconds = (now.step - began) / u64::from(STEP_RATE);
                wave.met.get_or_insert(seconds as u32);
            }
        }
        if matches!(told.last(), Some(Event::FloodComes | Event::Escaped)) {
            break;
        }
    }
    (all, told)
}

/// Asked for: whoever is killed by another faction is nobody's kill, and no wave gets any shorter by it.
#[test]
fn only_what_a_player_kills_counts_for_a_wave() {
    let raids = ["factory", "forest", "dam", "moor", "carpathia", "quarry"].map(|map| {
        std::thread::spawn(move || {
            let mut raid = Player::new(map, 2).raid;
            let (mut fell, mut first) = (0, None);
            for _ in 0..STEP_RATE * 240 {
                raid.wear(PROOF, [Armour::default(); 3]);
                let events = raid.step(&Command::default());
                let killed = |event: &&Event| matches!(event, Event::Crossfire { wound, .. } if wound.killed);
                if let Some(left) = raid.state().kills_left {
                    fell += events.iter().filter(killed).count();
                    assert_eq!(*first.get_or_insert(left), left, "{map}");
                }
            }
            assert_eq!(raid.state().wave, 0, "{map}");
            println!("{map}: {fell} killed by others, {first:?} left");
            (first.is_some(), fell)
        })
    });
    let raids = raids.map(|raid| raid.join().unwrap());
    assert!(raids.iter().all(|(begins, _)| *begins));
    assert!(
        raids.iter().map(|(_, fell)| fell).sum::<usize>() >= 6,
        "{raids:?}"
    );
}

/// So nobody has to beat them to get on, and whoever wants to knows where to look.
#[test]
fn the_boss_of_a_map_stays_around_their_own_place() {
    let maps = maps::open().unwrap();
    let all = [
        ("factory", [44.0, 1.5, 12.0]),
        ("forest", [64.0, 3.0, 57.0]),
        ("quarry", [164.0, 12.0, 172.0]),
    ];
    for (map, [x, y, z]) in all {
        let place = Vec3::new(x, y, z);
        let map_of = maps.get(maps::Id::of(map).unwrap().number()).unwrap();
        for chance in 0..3 {
            let cast = Cast::of_raid(&map_of.raid().unwrap(), 4, chance).unwrap();
            let kinds = cast.kinds().unwrap();
            let level = map_of.build(chance).unwrap();
            let raid = Raid::new(level, chance, &Kit::default().rules().unwrap());
            let mut raid = cast.ends(raid.with_waves(cast.waves(&kinds)), &kinds);
            let boss = cast.first_boss();
            // No way out opens there, and nobody has to go past them.
            assert!(raid.level().is_guarded(place), "{map}");
            assert!(!raid.level().is_guarded(raid.level().spawn), "{map}");
            let keeps = f32::from(kinds[boss].keeps);
            let mut far = Vec::new();
            for step in 0..STEP_RATE * 90 {
                raid.wear(PROOF, [Armour::default(); 3]);
                raid.step(&Command::default());
                let one = raid.state().enemies[boss];
                if let Some(one) = one.filter(|_| step % STEP_RATE == 0) {
                    far.push((one.position - place).length());
                }
                let guards = raid.state().enemies.iter().skip(boss + 1).take(4).flatten();
                for one in guards.filter(|one| !one.is_dead() && step % STEP_RATE == 0) {
                    let away = (one.position - place).length();
                    assert!(
                        away < keeps + 26.0,
                        "{map} {chance}: a guard is {away} m off"
                    );
                }
            }
            println!("{map} {chance}: {far:.0?}");
            assert!(far.len() > 60, "{map} {chance}: nobody comes");
            assert!(far[0] < 16.0, "{map} {chance}: {far:?}");
            assert!(
                far.iter().all(|far| *far < keeps + 12.0),
                "{map} {chance}: {far:?}"
            );
        }
    }
}

#[test]
fn ten_waves_can_be_played_to_the_end() {
    // One raid in twelve or so ends before this player is at the way out: not these.
    for (map, chance, leaves) in [("factory", 3, true), ("forest", 3, false), ("dam", 4, true)] {
        let (waves, told) = play(map, chance, leaves);
        let mut expected = Vec::new();
        for number in 1..=WAVES {
            expected.push(Event::WaveComes { number });
            expected.extend([Event::PortalOpened, Event::PortalClosed]);
        }
        if leaves {
            expected.pop();
            expected.push(Event::Escaped);
        } else {
            expected.push(Event::FloodComes);
        }
        assert_eq!(told, expected, "{map}");
        for (number, wave) in (1..).zip(&waves) {
            // It ends by kills: a few may be left, but never more than were there at once.
            assert!(wave.left <= wave.at_once, "{map}, wave {number}: {wave:?}");
            assert!(wave.met < Some(60), "{map}, wave {number}: {wave:?}");
            // Now and then the last one takes a while to be found, in one wave of forty or so.
            let most = if [5, 10].contains(&number) { 270 } else { 240 };
            assert!(wave.seconds < most, "{map}, wave {number}: {wave:?}");
        }
        // Whoever aims worse takes longer, and still has time for that.
        let seconds: u32 = waves.iter().map(|wave| wave.seconds).sum();
        assert!(seconds < 100 * WAVES as u32, "{map}: {waves:?}");
    }
}

#[test]
#[ignore = "only prints numbers"]
fn how_long_every_wave_lasts() {
    for map in ["factory", "forest", "dam"] {
        for chance in 0..4 {
            let (waves, _) = play(map, chance, false);
            for (number, wave) in (1..).zip(waves) {
                println!("{map} {chance}, wave {number}: {wave:?}");
            }
        }
    }
}

#[test]
#[ignore = "only prints numbers"]
fn how_often_friends_are_hit() {
    let raids = ["factory", "forest", "dam"]
        .into_iter()
        .flat_map(|map| [(map, 3), (map, 8)]);
    let raids = raids.map(|(map, chance)| {
        std::thread::spawn(move || {
            let mut player = Player::new(map, chance);
            let mut events = Vec::new();
            for _ in 0..STEP_RATE * 60 * 12 {
                events.extend(player.step(false));
            }
            let count = |is: fn(&Event) -> bool| events.iter().filter(|e| is(e)).count();
            println!(
                "{map} {chance}: {} shots and bursts of fire, {} hit the player, {} a friend, {} killed one",
                count(|e| matches!(e, Event::Enemy { did: Did::Fired | Did::Sprayed, .. })),
                count(|e| matches!(e, Event::Hurt { .. })),
                count(|e| matches!(e, Event::Crossfire { .. })),
                count(|e| matches!(e, Event::Crossfire { wound, .. } if wound.killed)),
            );
        })
    });
    for raid in raids.collect::<Vec<_>>() {
        raid.join().unwrap();
    }
}

/// How the waves feel to somebody who stays where they are: how many are after them at once, and what
/// the others do. `cargo test --release --test raids -- --ignored --nocapture how_many_are_after`
#[test]
#[ignore = "takes long, and only prints"]
fn how_many_are_after_the_player_at_once() {
    const MAPS: [&str; 6] = ["factory", "forest", "dam", "quarry", "moor", "carpathia"];
    const RAIDS: u64 = 4;
    const LAST: usize = 6;
    #[derive(Clone, Copy, Default)]
    struct Felt {
        steps: u32,
        /// Added up over the steps: how many of those who are after the player see them, and who
        /// of all is after somebody else.
        on_you: u32,
        elsewhere: u32,
        /// Steps with three or more on the player, and with nobody.
        crowded: u32,
        calm: u32,
        hurt: u32,
        others: u32,
    }
    // Each raid by itself, as they take long.
    let raids = MAPS
        .into_iter()
        .flat_map(|map| (0..RAIDS).map(move |chance| (map, chance)));
    let raids = raids.map(|(map, chance)| {
        std::thread::spawn(move || {
            let mut all = [Felt::default(); LAST];
            let mut player = Player::new(map, chance);
            {
                for _ in 0..STEP_RATE * 60 * 30 {
                    let events = player.step(false);
                    let now = player.raid.state();
                    let number = usize::from(now.wave);
                    if number >= LAST {
                        break;
                    }
                    if now.is_open() || now.kills_left.is_none() {
                        continue;
                    }
                    let eye = now.players[0].eye();
                    let alive = now.enemies.iter().flatten().filter(|one| !one.is_dead());
                    let (own, other): (Vec<_>, Vec<_>) = alive
                        .filter(|one| !one.is_game())
                        .partition(|one| one.foe().is_player());
                    let sees = |one: &&&Enemy| {
                        let head = one.feet() + Vec3::new(0.0, one.kind().eyes, 0.0);
                        (head - eye).length() < 60.0 && player.raid.level().is_seen(head, eye)
                    };
                    let on_you = own.iter().filter(sees).count() as u32;
                    let felt = &mut all[number];
                    felt.steps += 1;
                    felt.on_you += on_you;
                    felt.elsewhere += other.len() as u32;
                    felt.crowded += u32::from(on_you >= 3);
                    felt.calm += u32::from(on_you == 0);
                    for event in events {
                        match event {
                            Event::Hurt { .. } => felt.hurt += 1,
                            Event::Crossfire { wound, .. } if wound.killed => felt.others += 1,
                            _ => {}
                        }
                    }
                }
            }
            (map, all)
        })
    });
    let raids: Vec<_> = raids.collect();
    let raids: Vec<_> = raids.into_iter().map(|raid| raid.join().unwrap()).collect();
    for map in MAPS {
        let mut all = [Felt::default(); LAST];
        for (_, one) in raids.iter().filter(|(of, _)| *of == map) {
            for (sum, felt) in all.iter_mut().zip(one) {
                sum.steps += felt.steps;
                sum.on_you += felt.on_you;
                sum.elsewhere += felt.elsewhere;
                sum.crowded += felt.crowded;
                sum.calm += felt.calm;
                sum.hurt += felt.hurt;
                sum.others += felt.others;
            }
        }
        for (number, felt) in (1..).zip(all) {
            let of = |n: u32| n as f32 / felt.steps.max(1) as f32;
            println!(
                "{map:9} wave {number}: {:3.0} s, on the player {:.1}, busy elsewhere {:.1}, three or more {:2.0} %, nobody {:2.0} %, hit {:3.0} times a minute, {:.1} killed by others",
                felt.steps as f32 / (RAIDS as u32 * STEP_RATE) as f32,
                of(felt.on_you),
                of(felt.elsewhere),
                of(felt.crowded) * 100.0,
                of(felt.calm) * 100.0,
                of(felt.hurt) * (STEP_RATE * 60) as f32,
                felt.others as f32 / RAIDS as f32,
            );
        }
    }
}

/// Of the bandits in one wave with a UGV Mast, who comes after others: when each of them first attacked the
/// player, in seconds, and how often they were called.
fn found(
    map: &str,
    wave: usize,
    chance: u64,
    (calls, shoots): (bool, bool),
) -> Option<(Vec<f32>, usize)> {
    const SECONDS: u32 = 120;
    let mut player = Player::new(map, chance);
    let maps = maps::open().unwrap();
    let map = maps.get(maps::Id::of(map).unwrap().number()).unwrap();
    let cast = Cast::of_raid(&map.raid().unwrap(), 0, chance).unwrap();
    let mut wave = cast.waves(&cast.kinds().unwrap()).swap_remove(wave);
    wave.who.iter().find(|kind| kind.calls.is_some())?;
    if !calls {
        wave.who.iter_mut().for_each(|kind| kind.calls = None);
    }
    let raid = Raid::new(
        map.build(chance).unwrap(),
        chance,
        &player.kit.rules().unwrap(),
    );
    player.raid = raid.with_waves(vec![wave]);
    let (mut first, mut called, mut began) = (vec![None; 256], 0, None);
    for step in 0..STEP_RATE * (SECONDS + 60) {
        let events = match shoots {
            true => player.step(false),
            false => {
                player.raid.wear(PROOF, [Armour::default(); 3]);
                player.raid.step(&Command::default())
            }
        };
        let now = player.raid.state();
        if began.is_none() && now.enemies.iter().flatten().next().is_some() {
            began = Some(step);
        }
        let Some(since) = began.map(|began| step - began) else {
            continue;
        };
        if since >= STEP_RATE * SECONDS {
            break;
        }
        for event in events {
            let Event::Enemy { who, did, .. } = event else {
                continue;
            };
            called += usize::from(did == Did::Called);
            let one = now.enemies[usize::from(who)];
            let is_bandit = one.is_some_and(|one| {
                one.kind().faction == Some(Faction::Bandits) && one.foe().is_player()
            });
            if did == Did::WoundUp && is_bandit {
                first[usize::from(who)].get_or_insert(since as f32 / STEP_RATE as f32);
            }
        }
    }
    Some((first.into_iter().flatten().collect(), called))
}

/// How much harder a Mast makes the first wave it comes with. Nothing is asked of it: it is for whoever
/// changes its numbers. `cargo test --release --test raids -- --ignored --nocapture mast`
#[test]
#[ignore = "takes long, and only prints"]
fn how_much_a_mast_betrays() {
    for (map, wave) in [("factory", 4), ("forest", 3), ("dam", 4)] {
        for shoots in [false, true] {
            for calls in [false, true] {
                let all = (0..200).filter_map(|chance| found(map, wave, chance, (calls, shoots)));
                let all: Vec<_> = all.take(40).collect();
                let raids = all.len().max(1) as f32;
                let within = |most: f32| {
                    let count = all
                        .iter()
                        .flat_map(|(times, _)| times)
                        .filter(|at| **at <= most);
                    count.count() as f32 / raids
                };
                let mut first: Vec<f32> = all
                    .iter()
                    .map(|(times, _)| times.iter().copied().fold(120.0, f32::min))
                    .collect();
                first.sort_by(f32::total_cmp);
                let called = all.iter().map(|(_, called)| called).sum::<usize>() as f32 / raids;
                println!(
                    "{map} shoots {shoots} calls {calls}: {raids} raids, {called:.1} calls, first bandit after \
                     {:.0} s (median), {:.2} attacked within 30 s, {:.2} within 60 s, {:.2} within 120 s",
                    first.get(first.len() / 2).copied().unwrap_or(120.0),
                    within(30.0),
                    within(60.0),
                    within(120.0),
                );
            }
        }
    }
}
