//! Raids that are written down go the same way when they are played again.

mod play;

use std::panic::catch_unwind;

use backup::online::book::{Core, named};
use backup_recording::{Begin, Book, Call, Ending, Gun, Happened, Outcome, Replay, Wrong, hash};
use backup_sim::explosives::{GRENADES, Grenade};
use backup_sim::health::Medicine;
use backup_sim::level::rooms::test_room;
use backup_sim::player::Weapon;
use backup_sim::protocol::{Command, Event};
use backup_sim::raid::Raid;
use backup_sim::utils::rng::Rng;
use play::{Player, armed};

/// Everything until it is over.
fn replay(bytes: &[u8], core: &Core) -> Result<(Ending, u64, Vec<Happened>), Wrong> {
    let mut replay = Replay::new(bytes, core)?;
    let mut all = Vec::new();
    while let Some(happened) = replay.go_on()? {
        all.push(happened);
    }
    let ending = replay.ending().ok_or(Wrong::Broken("no end"))?;
    Ok((ending, replay.raid().snapshot().checksum(), all))
}

/// With a hash that fits it again.
fn sealed(mut bytes: Vec<u8>) -> Vec<u8> {
    let end = bytes.len() - 8;
    let seal = hash(bytes[..end].iter().copied()).to_le_bytes();
    bytes[end..].copy_from_slice(&seal);
    bytes
}

/// A raid with a fight, a search and another gun, until the player gives up.
fn raid(core: &Core) -> (Vec<u8>, Ending, u64) {
    let mut player = Player::new(core, 5, 8, armed());
    player.fight(120);
    assert!(!player.is_over(), "this one is survived");
    let bandage = Medicine {
        heals: 25,
        mends: false,
        takes: 60,
    };
    player.raid.treat(bandage);
    let taken = player.loot();
    assert!(!taken.is_empty(), "there was something");
    // The sight comes off the first gun, with what is in it staying there.
    let mut gun = player.pack.kit().weapons[0].clone().unwrap();
    gun.fitted.remove("sight").unwrap();
    let loaded = player.raid.snapshot().players[0].hands.loaded(0).unwrap();
    let carried = (named(&gun), gun.rules().unwrap(), loaded);
    player.raid.carry(0, Some(carried), None);
    for _ in 0..300 {
        player.step(None);
    }
    player.raid.open(300);
    player.raid.close();
    // The hands may still be busy with a magazine.
    for _ in 0..240 {
        player.raid.step(&Command::default());
    }
    // Then they look into it, and count what is left.
    for looks in [0, 1] {
        for step in 0..240 {
            player.raid.step(&Command {
                count: looks == 0 && step < 5,
                chamber: looks == 1 && step < 5,
                ..Command::default()
            });
        }
    }
    let checksum = player.raid.snapshot().checksum();
    let (bytes, ending) = player.raid.finish().unwrap();
    assert!(ending.kills >= 3 && ending.outcome == Outcome::Left);
    (bytes, ending, checksum)
}

#[test]
fn a_raid_is_played_again_exactly() {
    let core = Core::open().unwrap();
    let (bytes, ending, checksum) = raid(&core);
    let (again, sum, all) = replay(&bytes, &core).unwrap();
    assert_eq!((again, sum), (ending, checksum));
    assert!(all.contains(&Happened::Call(Box::new(Call::Open(300)))));
    let steps = all.iter().filter(|h| matches!(h, Happened::Step(_)));
    assert_eq!(steps.count(), ending.steps as usize);
    let has = |is: fn(&Event) -> bool| {
        all.iter()
            .any(|h| matches!(h, Happened::Step(events) if events.iter().any(is)))
    };
    assert!(has(|event| matches!(event, Event::Counted { .. })));
    assert!(has(|event| matches!(event, Event::ChamberSeen { .. })));
    println!("{} steps in {} bytes", ending.steps, bytes.len());

    // Any other byte is found out, and so is one that was made to look right.
    let mut rng = Rng::new(1);
    let mut unlike = 0;
    for _ in 0..8 {
        let mut other = bytes.clone();
        let at = rng.below(other.len() as u32 - 8) as usize;
        other[at] ^= 1 << rng.below(8);
        assert!(replay(&other, &core).is_err(), "byte {at}");
        // The view of a single step may be of no consequence, and then it is the same raid.
        match replay(&sealed(other), &core) {
            Ok((_, sum, _)) => assert_eq!(sum, checksum, "byte {at}"),
            Err(_) => unlike += 1,
        }
    }
    assert!(unlike > 3, "only {unlike}");
}

#[test]
fn what_is_said_of_the_end_has_to_be_so() {
    let core = Core::open().unwrap();
    let mut player = Player::new(&core, 1, 1, armed());
    for _ in 0..200 {
        player.step(None);
    }
    let (bytes, _) = player.raid.finish().unwrap();
    // Before the hash there are 8 bytes of the trail, and 6 numbers of health that need one
    // each. Before them are the kills.
    let end = bytes.len() - 16;
    for (at, bit, what) in [
        (end - 1, 1, "how the player is"),
        (end - 7, 1, "who is killed"),
        (end, 1, "what happens in it"),
        (end - 8, 1, "how long it takes"),
        (end - 10, 2, "how it ends"),
    ] {
        let mut other = bytes.clone();
        other[at] ^= bit;
        let wrong = replay(&sealed(other), &core).unwrap_err();
        assert_eq!(wrong, Wrong::Differs(what));
    }
    assert!(replay(&bytes[..bytes.len() - 1], &core).is_err());
    assert!(replay(&[&bytes[..], &[0]].concat(), &core).is_err());
}

#[test]
fn a_way_out_ends_it() {
    let core = Core::open().unwrap();
    // Not everybody who plays by these few rules gets there alive.
    let gets_out = |chance| {
        let mut player = Player::new(&core, 5, chance, armed());
        player.fight(200);
        let way_out = player.raid.snapshot().portals[0]?;
        (player.go(way_out.position, 0.0) || player.raid.is_over()).then_some(())?;
        // Whatever comes after it does not belong to it any more.
        player.step(None);
        player.raid.burden(1);
        let (bytes, ending) = player.raid.finish().unwrap();
        assert!(player.raid.finish().is_none(), "only once");
        (ending.outcome == Outcome::Escaped).then_some((bytes, ending))
    };
    let (bytes, ending) = (8..20).find_map(gets_out).expect("all are dead");
    assert_eq!(replay(&bytes, &core).unwrap().0, ending);
}

type Key = (&'static str, fn(&mut Command));

/// Each key that is held makes it another raid.
#[test]
fn every_key_is_played_again() {
    let core = Core::open().unwrap();
    let none = Command::default();
    let keys: [Key; 4] = [
        ("nothing", |_| {}),
        ("count", |command| command.count = true),
        ("chamber", |command| command.chamber = true),
        ("look over", |command| command.look_over = true),
    ];
    let mut sums = Vec::new();
    for (key, press) in keys {
        let mut player = Player::new(&core, 1, 1, armed());
        for step in 0..200 {
            let mut command = none;
            if (100..110).contains(&step) {
                press(&mut command);
            }
            player.raid.step(&command);
        }
        let checksum = player.raid.snapshot().checksum();
        let (bytes, ending) = player.raid.finish().unwrap();
        let (again, sum, _) = replay(&bytes, &core).unwrap();
        assert_eq!((again, sum), (ending, checksum), "{key}");
        assert!(
            !sums.contains(&ending.trail),
            "{key} is the same as another"
        );
        sums.push(ending.trail);
    }
}

/// Nothing that anybody could send does any harm.
#[test]
fn nonsense_is_only_wrong() {
    let core = Core::open().unwrap();
    let mut player = Player::new(&core, 1, 1, armed());
    for _ in 0..100 {
        player.step(None);
    }
    let (bytes, _) = player.raid.finish().unwrap();
    let mut rng = Rng::new(7);
    let weapon = armed().kit().rules().unwrap().weapons[0].unwrap();
    let book = Nothing(core.pack(), weapon);
    // Past the versions, or all of it would end there.
    let versions = 4 + 1 + 16;
    for round in 0..3000 {
        let mut other = bytes.clone();
        let begin = if round % 2 == 0 {
            versions
        } else {
            bytes.len() / 2
        };
        for _ in 0..1 + rng.below(6) {
            let at = begin + rng.below((other.len() - begin) as u32) as usize;
            other[at] = rng.next_u64() as u8;
        }
        other.truncate(begin + rng.below((bytes.len() - begin) as u32) as usize + 1);
        let read = catch_unwind(|| {
            // The start alone, as levels take a while to build.
            let mut replay = Replay::new(&other, &book);
            while let Ok(replay) = &mut replay
                && let Ok(Some(_)) = replay.go_on()
            {}
        });
        assert!(read.is_ok(), "round {round}: {other:?}");
    }
}

/// Knows only one gun and one raid.
struct Nothing(u64, Weapon);

impl Book for Nothing {
    fn pack(&self) -> u64 {
        self.0
    }

    fn weapon(&self, _: &Gun) -> Option<Weapon> {
        Some(self.1)
    }

    fn under(&self, _: &Gun) -> Option<Weapon> {
        None
    }

    fn grenades(&self) -> [Option<Grenade>; GRENADES] {
        [None; GRENADES]
    }

    fn raid(&self, begin: &Begin) -> Option<Raid> {
        let level = test_room(1);
        Some(Raid::new(level, begin.chance, &begin.loadout))
    }
}
