//! Who is in a raid beside the player.

use anyhow::{Result, ensure};
use backup_sim::STEP_RATE;
use backup_sim::enemies::Kind;
use backup_sim::protocol::MOST_ENEMIES;
use backup_sim::raid::{
    Boss, Elites, Flood, Hunt, MOST_OF_FLOOD, Place, Raid, Roamer, Roamers, Wave,
};
use backup_sim::utils::rng::Rng;
use backup_sim::utils::vec3::Vec3;

use super::pack::{self, Npc};

/// Those of a raid without waves, in turns.
const PLAIN: [&str; 2] = ["bandit_a", "bandit_b"];
const PLAIN_EVERY: u32 = STEP_RATE * 3;

#[derive(Clone, Debug)]
pub struct Cast {
    pub npcs: Vec<Npc>,
    /// Which of them each enemy is, by its number in the rules.
    slots: Vec<usize>,
    /// How many of the numbers are for the waves. Those after them are for the flood, and then come
    /// those who hunt.
    pub first: usize,
    /// How long each wave is in those numbers, and what else the rules need to know of it.
    waves: Vec<(usize, Wave)>,
    flood_every: u32,
    /// Steps for which a way out is open.
    pub stays: u32,
    /// How many of them open at once, from so many to so many, and how far apart, in metres.
    pub ways_out: [usize; 2],
    pub apart: f32,
    /// Which of those who hunt keep together, one number for each of them, and whether they
    /// hold the guarded place. 0 is for whoever is alone.
    parties: Vec<(u8, bool)>,
    /// After how many steps each of the elite comes who does so by the time. Only the boss has numbers
    /// after theirs.
    timed: Vec<u64>,
    /// So many of the elite are there at once at most.
    at_once: usize,
    /// How many the boss and those with them are, with which waves they come, and where.
    boss: Option<(usize, Vec<u8>, Place)>,
    /// Steps until somebody comes in the place of one of them, and before the first wave.
    again: u32,
    quiet: u32,
}

/// So many of these, as evenly as it goes, in any order.
fn draw(of: &[usize], count: usize, rng: &mut Rng) -> Vec<usize> {
    let mut below = |most: usize| rng.below(most as u32) as usize;
    let even = count / of.len() * of.len();
    let mut drawn: Vec<usize> = of.iter().copied().cycle().take(even).collect();
    drawn.extend((even..count).map(|_| of[below(of.len())]));
    for i in (1..drawn.len()).rev() {
        drawn.swap(i, below(i + 1));
    }
    drawn
}

/// Who of the elite comes in each wave, or in each part of the time, by the place in its list. They
/// have chances of their own, so that all others are who they would be without them.
fn elites(elite: &pack::Elite, rng: &mut Rng) -> Vec<Vec<usize>> {
    let all: u32 = elite.of.iter().map(|one| one.share).sum();
    let one = |rng: &mut Rng| {
        let mut drawn = rng.below(all.max(1));
        let is_it = |one: &pack::EliteType| {
            let is_it = drawn < one.share;
            drawn = drawn.saturating_sub(one.share);
            is_it
        };
        elite.of.iter().position(is_it).unwrap_or(0)
    };
    let numbers = elite.percent.iter().enumerate();
    let counts = numbers.map(|(i, percent)| {
        let drawn = rng.below(100);
        usize::from(drawn < u32::from(*percent)) + usize::from(drawn < u32::from(elite.two(i)))
    });
    let counts: Vec<usize> = counts.collect();
    let all = counts.into_iter();
    all.map(|count| (0..count).map(|_| one(rng)).collect())
        .collect()
}

impl Cast {
    /// So many that are there from the beginning, and the flood after them. They are `who`
    /// in turns, or the plain ones if that is empty.
    pub fn new(first: usize, who: &[String]) -> Result<Self> {
        let who: Vec<&str> = match who {
            [] => PLAIN.into(),
            who => who.iter().map(String::as_str).collect(),
        };
        let npcs = who.iter().copied().map(Npc::load);
        let turns = (0..first).chain(0..).map(|i| i % who.len());
        Ok(Self {
            npcs: npcs.collect::<Result<_>>()?,
            slots: turns
                .take(MOST_ENEMIES.min(first + MOST_OF_FLOOD))
                .collect(),
            first,
            waves: Vec::new(),
            flood_every: PLAIN_EVERY,
            stays: STEP_RATE * 60,
            ways_out: [1, 1],
            apart: 0.0,
            parties: Vec::new(),
            timed: Vec::new(),
            at_once: usize::MAX,
            boss: None,
            again: 0,
            quiet: 0,
        })
    }

    /// Just these, by their ids, each with the number of its place. Nobody comes after them.
    pub fn only(who: &[&str]) -> Result<Self> {
        let npcs = who.iter().map(|id| Npc::load(pack::name(id)?));
        Ok(Self {
            npcs: npcs.collect::<Result<_>>()?,
            slots: (0..who.len()).collect(),
            ..Self::new(0, &[])?
        })
    }

    /// Those of a raid from the pack, without the first `skipped` waves. `chance` decides
    /// who it is.
    pub fn of_raid(raid: &pack::Raid, skipped: usize, chance: u64) -> Result<Self> {
        let mut npcs: Vec<Npc> = Vec::new();
        let mut number = |id: &String| -> Result<usize> {
            let name = pack::name(id)?;
            if let Some(known) = npcs.iter().position(|npc| npc.id == name) {
                return Ok(known);
            }
            npcs.push(Npc::load(name)?);
            Ok(npcs.len() - 1)
        };
        let mut rng = Rng::new(chance ^ 0x0ca5_7000);
        let mut own = Rng::new(chance ^ 0x00e1_17e0);
        let elite = raid.elite.as_ref();
        let elite = elite.map(|elite| (elite, elites(elite, &mut own)));
        let (mut slots, mut waves) = (Vec::new(), Vec::new());
        for (i, wave) in raid.waves.iter().enumerate().skip(skipped) {
            let mut who = Vec::new();
            for group in &wave.groups {
                let of = group.of.iter().map(&mut number);
                who.extend(draw(
                    &of.collect::<Result<Vec<_>>>()?,
                    group.count,
                    &mut rng,
                ));
            }
            let by_wave = elite.as_ref().filter(|(elite, _)| elite.every_s.is_none());
            for (elite, one) in by_wave.iter().flat_map(|(elite, all)| {
                let here = all.get(i).into_iter().flatten();
                here.map(move |one| (elite, *one))
            }) {
                let of = elite.instead_of.iter().map(&mut number);
                let of = of.collect::<Result<Vec<_>>>()?;
                let place = |kind: &usize| who.iter().position(|one| one == kind);
                if let Some(place) = of.iter().find_map(place) {
                    who[place] = number(&elite.of[one].is)?;
                }
            }
            waves.push((
                who.len(),
                Wave {
                    who: Vec::new(),
                    together: wave.together,
                    every: wave.every_s * STEP_RATE,
                    lasts: wave.lasts_s.map_or(u32::MAX, |lasts| lasts * STEP_RATE),
                    hunt: (wave.kills.zip(wave.most)).map(|(kills, most)| Hunt { kills, most }),
                },
            ));
            slots.extend(who);
        }
        let first = slots.len();
        let of = raid.flood.of.iter().map(&mut number);
        let of = of.collect::<Result<Vec<_>>>()?;
        slots.extend(draw(&of, MOST_OF_FLOOD, &mut rng));
        let (mut parties, mut party) = (Vec::new(), 0u8);
        for group in raid.roamers.iter().flat_map(|roamers| &roamers.groups) {
            let of = group.of.iter().map(&mut number);
            let of = of.collect::<Result<Vec<_>>>()?;
            if group.holds {
                party += 1;
                slots.extend(draw(&of, group.count, &mut rng));
                parties.extend((0..group.count).map(|_| (party, true)));
                continue;
            }
            slots.extend(draw(&of, group.count, &mut rng));
            for i in 0..group.count {
                party += u8::from(i % group.together == 0);
                let own = if group.together > 1 { party } else { 0 };
                parties.push((own, false));
            }
        }
        let mut timed = Vec::new();
        let by_time = elite.as_ref();
        let by_time = by_time.and_then(|(elite, all)| Some((elite, all, elite.every_s?)));
        if let Some((elite, all, every)) = by_time {
            let every = every * STEP_RATE;
            for (i, of) in (0u64..).zip(all) {
                for one in of {
                    slots.push(number(&elite.of[*one].is)?);
                    timed.push(i * u64::from(every) + u64::from(own.below(every)));
                }
            }
        }
        let mut boss = None;
        if let Some(one) = &raid.boss {
            let mut who = vec![number(&one.who)?];
            if let Some(with) = &one.with {
                let of = with.of.iter().map(&mut number);
                let of = of.collect::<Result<Vec<_>>>()?;
                let mut rng = Rng::new(chance ^ 0x0ca5_7002);
                who.extend(draw(&of, with.count, &mut rng));
            }
            // From where a raid begins, and always from the beginning if they are.
            let skipped = u8::try_from(skipped).unwrap_or(u8::MAX);
            let comes = one.comes.iter().copied();
            let comes = comes.filter(|wave| *wave == 0 || *wave > skipped);
            let comes: Vec<u8> = comes.map(|wave| wave.saturating_sub(skipped)).collect();
            let place = match one.place {
                None => Place::Anywhere,
                Some(pack::BossPlace::Named(pack::Named::Guarded)) => Place::Guarded,
                Some(pack::BossPlace::At([x, y, z])) => Place::At(Vec3::new(x, y, z)),
            };
            // They have a number for each time, as their bodies stay.
            slots.extend(comes.iter().flat_map(|_| &who));
            boss = (!comes.is_empty()).then_some((who.len(), comes, place));
        }
        ensure!(
            slots.len() <= MOST_ENEMIES,
            "{} enemies are too many",
            slots.len()
        );
        ensure!(!npcs.is_empty(), "nobody is in it");
        Ok(Self {
            npcs,
            slots,
            first,
            waves,
            flood_every: raid.flood.every_s * STEP_RATE,
            stays: raid.way_out_s * STEP_RATE,
            ways_out: raid.ways_out,
            apart: raid.ways_apart_m,
            parties,
            timed,
            boss,
            at_once: elite.map_or(usize::MAX, |(elite, _)| elite.at_once),
            again: raid.roamers.as_ref().map_or(0, |all| all.again_s) * STEP_RATE,
            quiet: raid.quiet_s * STEP_RATE,
        })
    }

    /// How many enemies there can be in all.
    pub fn most(&self) -> usize {
        self.slots.len()
    }

    /// Which of the npcs an enemy is, by its number in the rules.
    pub fn which(&self, who: usize) -> usize {
        self.slots.get(who).copied().unwrap_or(0)
    }

    pub fn npc(&self, who: usize) -> &Npc {
        &self.npcs[self.which(who)]
    }

    /// What the rules have to know about each enemy, by its number.
    pub fn kinds(&self) -> Result<Vec<Kind>> {
        let kinds = self.npcs.iter().map(|npc| npc.rules(&npc.shape()?));
        let kinds = kinds.collect::<Result<Vec<_>>>()?;
        Ok(self.slots.iter().map(|which| kinds[*which]).collect())
    }

    /// The waves of it, for its own `kinds`.
    pub fn waves(&self, kinds: &[Kind]) -> Vec<Wave> {
        let mut kinds = kinds.iter().copied();
        let waves = self.waves.iter().map(|(count, wave)| Wave {
            who: kinds.by_ref().take(*count).collect(),
            ..wave.clone()
        });
        waves.collect()
    }

    /// The number of the first who hunts, and of the first of the elite who comes by the time.
    fn after_flood(&self) -> [usize; 2] {
        let elites = self.first_boss() - self.timed.len();
        [elites - self.parties.len(), elites]
    }

    /// The number of the boss, or the one after everybody.
    pub fn first_boss(&self) -> usize {
        let boss = self.boss.as_ref();
        self.slots.len() - boss.map_or(0, |(many, comes, _)| many * comes.len())
    }

    pub fn flood(&self, kinds: &[Kind]) -> Flood {
        Flood {
            who: kinds[self.first..self.after_flood()[0]].to_vec(),
            every: self.flood_every,
        }
    }

    /// A raid with all that comes after the waves: the ways out, the flood, whoever hunts, the
    /// elite, and the boss.
    pub fn ends(&self, raid: Raid, kinds: &[Kind]) -> Raid {
        let raid = raid.with_flood(self.flood(kinds), self.stays);
        let raid = raid.with_ways_out(self.ways_out, self.apart);
        let [hunt, elites] = self.after_flood();
        let timed = kinds[elites..]
            .iter()
            .copied()
            .zip(self.timed.iter().copied());
        let elites = Elites::new(self.at_once, timed.collect());
        let who = kinds[hunt..].iter().zip(&self.parties);
        let who = who.map(|(kind, (party, holds))| Roamer {
            kind: *kind,
            party: *party,
            holds: *holds,
        });
        let raid = match self.parties.is_empty() {
            true => raid,
            false => raid
                .with_quiet(self.quiet)
                .with_roamers(Roamers::new(who.collect(), self.again)),
        };
        let raid = raid.with_elites(elites);
        let Some((many, comes, place)) = &self.boss else {
            return raid;
        };
        let who = kinds[self.first_boss()..].iter().take(*many);
        raid.with_boss(Boss::new(who.copied().collect(), comes.clone(), *place))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The first three are as they were asked for, and after them it only gets harder.
    #[test]
    fn a_raid_has_ten_waves_that_get_harder() {
        for (id, first) in [
            ("factory", [4, 2, 6]),
            ("forest", [4, 3, 7]),
            ("dam", [5, 4, 7]),
        ] {
            let raid = pack::Raid::load(id).unwrap();
            for chance in 0..20 {
                let cast = Cast::of_raid(&raid, 0, chance).unwrap();
                let kinds = cast.kinds().unwrap();
                let waves = cast.waves(&kinds);
                assert_eq!(waves.len(), 10);
                let counts: Vec<_> = waves.iter().map(|wave| wave.who.len()).collect();
                let kills: Vec<_> = waves
                    .iter()
                    .map(|wave| wave.hunt.as_ref().unwrap().kills)
                    .collect();
                assert_eq!(kills[..3], first);
                assert_eq!(cast.first, counts.iter().sum::<usize>());
                // However long that takes.
                assert!(waves.iter().all(|wave| wave.lasts == u32::MAX));
                assert_eq!(cast.stays, 60 * STEP_RATE);
                assert_eq!(cast.flood(&kinds).who.len(), MOST_OF_FLOOD);
                // How many come, how many of them at once, and how fast after each other.
                for number in 3..9 {
                    let (one, next) = (&waves[number], &waves[number + 1]);
                    assert!(next.every <= one.every, "{id}: wave {}", number + 2);
                }
                let (last, hard) = (&waves[9], [&waves[2], &waves[5], &waves[8]]);
                assert!(last.together >= waves[8].together && kills[9] >= kills[8]);
                assert!(hard.windows(2).all(|two| two[1].together > two[0].together));
                assert!(kills[2] < kills[5] && kills[5] < kills[8]);
                // The last of them is there before the wave is half over.
                for wave in &waves {
                    let left = (wave.who.len() - wave.together) as u32;
                    assert!(left * wave.every <= 90 * STEP_RATE);
                }
            }
        }
    }

    /// From the fourth on there are others too, but never two new ones at once.
    #[test]
    fn one_new_kind_comes_at_a_time() {
        for id in ["factory", "forest", "dam"] {
            let raid = pack::Raid::load(id).unwrap();
            let family = |id: &String| {
                let name = pack::name(id).unwrap();
                name.split('_').next().unwrap_or(name).to_owned()
            };
            let mut known = std::collections::BTreeSet::new();
            for (number, wave) in raid.waves.iter().enumerate() {
                let who: Vec<_> = wave.groups.iter().flat_map(|g| &g.of).map(family).collect();
                let new = who
                    .into_iter()
                    .filter(|who| known.insert(who.clone()))
                    .count();
                assert!(
                    number < 3 || new <= 1,
                    "{id}: wave {} has {new} new ones",
                    number + 1
                );
            }
            // A map with a boss of its own has elites where others had been.
            let own: &[&str] = match raid.boss {
                Some(_) => &["elite"],
                None => &["breaker", "gunner"],
            };
            let all = ["bandit", "raider", "ugv", "welder", "worker"];
            let all: std::collections::BTreeSet<_> = all.iter().chain(own).collect();
            assert!(known.iter().eq(all), "{id}: {known:?}");
        }
    }

    const RAIDS: u64 = 400;
    const MAPS: [&str; 6] = ["factory", "forest", "dam", "moor", "carpathia", "quarry"];

    /// Seldom at first and nearly always in the end, as the raid says, and nobody else is another one
    /// because of them.
    #[test]
    fn the_elite_comes_more_often_the_longer_it_takes() {
        for id in MAPS {
            let raid = pack::Raid::load(id).unwrap();
            let mut without = raid.clone();
            let said = without.elite.take().unwrap();
            assert!(said.percent.is_sorted() && said.second.is_sorted());
            assert_eq!(said.percent[..2], [0, 0], "{id}");
            assert!(*said.percent.last().unwrap() >= 80, "{id}");
            assert_eq!(said.at_once, 1, "{id}");
            let mut with = vec![[0; 2]; said.percent.len()];
            let mut each = std::collections::BTreeMap::<String, usize>::new();
            for chance in 0..RAIDS {
                let [cast, others] =
                    [&raid, &without].map(|raid| Cast::of_raid(raid, 0, chance).unwrap());
                let is_elite = |cast: &Cast, who| cast.npc(who).id.starts_with("elite_");
                let mut here = vec![0; with.len()];
                // Those who are in a wave each time are not meant.
                let is_drawn = |who: &usize| {
                    is_elite(&cast, *who)
                        && (*who >= others.first_boss() || !is_elite(&others, *who))
                };
                for who in (0..cast.most()).filter(is_drawn) {
                    *each.entry(cast.npc(who).id.clone()).or_default() += 1;
                    if who >= others.first_boss() {
                        let at = cast.timed[who - others.first_boss()];
                        let every = said.every_s.unwrap() * STEP_RATE;
                        here[(at / u64::from(every)) as usize] += 1;
                        continue;
                    }
                    let instead = &others.npc(who).id;
                    assert!(said.instead_of.contains(&format!("core:{instead}")));
                    let mut end = 0;
                    let wave = cast.waves.iter().position(|(count, _)| {
                        end += count;
                        who < end
                    });
                    here[wave.unwrap()] += 1;
                }
                for who in (0..others.first_boss()).filter(|who| !is_elite(&cast, *who)) {
                    assert_eq!(cast.npc(who).id, others.npc(who).id);
                }
                for (with, count) in with.iter_mut().zip(here) {
                    with[0] += u64::from(count > 0);
                    with[1] += u64::from(count > 1);
                    assert!(count <= 2);
                }
            }
            for (i, [one, two]) in with.into_iter().enumerate() {
                for (found, said) in [(one, said.percent[i]), (two, said.two(i))] {
                    let found = found * 100 / RAIDS;
                    let off = found.abs_diff(u64::from(said));
                    assert!(off <= 8, "{id} {}: {found} and not {said}", i + 1);
                }
            }
            let all: usize = each.values().sum();
            let shares: u32 = said.of.iter().map(|one| one.share).sum();
            for one in &said.of {
                let found = each[pack::name(&one.is).unwrap()] * 100 / all;
                let said = (one.share * 100 / shares) as usize;
                assert!(
                    found.abs_diff(said) <= 4,
                    "{id} {}: {found} and not {said}",
                    one.is
                );
            }
            // The Mk7 is the rarest.
            let mk7 = each["elite_raider_mk7"];
            assert!(each.values().all(|count| *count >= mk7), "{each:?}");
        }
    }

    /// However many of them there are, there are numbers left.
    #[test]
    fn there_is_room_for_as_many_as_can_come() {
        for id in MAPS {
            let mut raid = pack::Raid::load(id).unwrap();
            let elite = raid.elite.as_mut().unwrap();
            for (i, percent) in elite
                .percent
                .iter_mut()
                .enumerate()
                .filter(|(_, p)| **p > 0)
            {
                *percent = 100;
                if elite.second.get(i).is_some_and(|two| *two > 0) {
                    elite.second[i] = 100;
                }
            }
            let cast = Cast::of_raid(&raid, 0, 1).unwrap();
            println!("{id}: {} of {MOST_ENEMIES}", cast.most());
        }
    }

    /// How many there are on average for whoever leaves after some of the waves.
    #[test]
    #[ignore = "only prints numbers"]
    fn how_many_of_the_elite_there_are() {
        for id in MAPS {
            let elite = pack::Raid::load(id).unwrap().elite.unwrap();
            let sum = |last: usize| -> f32 {
                let one: u32 = elite.percent.iter().take(last).map(|p| u32::from(*p)).sum();
                let two: u32 = (0..last).map(|i| u32::from(elite.two(i))).sum();
                (one + two) as f32 / 100.0
            };
            println!(
                "{id}: {:?} {:?} {:?}",
                elite.percent,
                elite.second,
                [3, 5, 8, 10].map(sum)
            );
        }
    }

    #[test]
    fn the_factory_is_as_it_was_asked_for() {
        let raid = pack::Raid::load("factory").unwrap();
        for chance in 0..20 {
            let cast = Cast::of_raid(&raid, 0, chance).unwrap();
            let is_raider = |who: usize| cast.npc(who).id.starts_with("raider");
            // Five bandits, two raiders, and then as many of both, in turn so that they meet.
            let raiders =
                [0..5, 5..7, 7..14].map(|wave| wave.filter(|who| is_raider(*who)).count());
            assert_eq!(raiders, [0, 2, 2]);
            assert!((7..11).any(is_raider), "both are there from the start");
            // Some of them have a pistol, and its magazines.
            let shoot = (0..5).filter(|who| cast.npc(*who).id == "bandit_b").count();
            assert!((1..=3).contains(&shoot));
        }
        let all = Cast::of_raid(&raid, 0, 1).unwrap();
        let late = Cast::of_raid(&raid, 1, 1).unwrap();
        assert_eq!((late.waves.len(), late.first), (9, all.first - 5));
        assert_eq!(Cast::of_raid(&raid, 99, 1).unwrap().first, 0);
    }
}
