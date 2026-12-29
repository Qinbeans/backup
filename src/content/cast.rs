//! Who is in a raid beside the player.

use anyhow::{Result, ensure};
use backup_sim::STEP_RATE;
use backup_sim::enemies::Kind;
use backup_sim::protocol::MOST_ENEMIES;
use backup_sim::raid::{Flood, Hunt, MOST_OF_FLOOD, Raid, Roamer, Roamers, Wave};
use backup_sim::utils::rng::Rng;

use super::pack::{self, Guarded, Npc};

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

/// The wave of a raid that somebody seldom comes in, if they come at all. It has chances of its own,
/// so that all others are who they would be without them.
fn elite_wave(raid: &pack::Raid, chance: u64) -> Option<usize> {
    let elite = raid.elite.as_ref()?;
    let mut rng = Rng::new(chance ^ 0x00e1_17e0);
    if rng.below(100) >= u32::from(elite.percent) {
        return None;
    }
    let [first, last] = elite.waves;
    let has_place = |i: &usize| {
        let mut of = raid.waves[*i].groups.iter().flat_map(|group| &group.of);
        of.any(|id| elite.instead_of.contains(id))
    };
    let all: Vec<usize> = (first - 1..last).filter(has_place).collect();
    all.get(rng.below(all.len().max(1) as u32) as usize)
        .copied()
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
            again: 0,
            quiet: 0,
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
        let elite = raid.elite.as_ref().zip(elite_wave(raid, chance));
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
            if let Some((elite, _)) = elite.filter(|(_, at)| *at == i) {
                let of = elite.instead_of.iter().map(&mut number);
                let of = of.collect::<Result<Vec<_>>>()?;
                if let Some(place) = who.iter_mut().find(|one| of.contains(one)) {
                    *place = number(&elite.is)?;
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
            if let Some(Guarded { who, chance: often }) = &group.guards {
                party += 1;
                // Whether they are there does not change who the others are.
                if Rng::new(chance ^ 0x0ca5_7001).below(100) < *often {
                    slots.push(number(who)?);
                    parties.push((party, true));
                }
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

    pub fn flood(&self, kinds: &[Kind]) -> Flood {
        Flood {
            who: kinds[self.first..self.slots.len() - self.parties.len()].to_vec(),
            every: self.flood_every,
        }
    }

    /// A raid with all that comes after the waves: the ways out, the flood, and whoever hunts.
    pub fn ends(&self, raid: Raid, kinds: &[Kind]) -> Raid {
        let raid = raid.with_flood(self.flood(kinds), self.stays);
        let raid = raid.with_ways_out(self.ways_out, self.apart);
        let hunt = &kinds[self.slots.len() - self.parties.len()..];
        if hunt.is_empty() {
            return raid;
        }
        let who = hunt.iter().zip(&self.parties);
        let who = who.map(|(kind, (party, holds))| Roamer {
            kind: *kind,
            party: *party,
            holds: *holds,
        });
        raid.with_quiet(self.quiet)
            .with_roamers(Roamers::new(who.collect(), self.again))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The first three are as they were asked for, and after them it only gets harder.
    #[test]
    fn a_raid_has_ten_waves_that_get_harder() {
        for (id, first) in [
            ("factory", [5, 2, 7]),
            ("forest", [5, 3, 8]),
            ("dam", [6, 5, 9]),
        ] {
            let raid = pack::Raid::load(id).unwrap();
            for chance in 0..20 {
                let cast = Cast::of_raid(&raid, 0, chance).unwrap();
                let kinds = cast.kinds().unwrap();
                let waves = cast.waves(&kinds);
                assert_eq!(waves.len(), 10);
                let counts: Vec<_> = waves.iter().map(|wave| wave.who.len()).collect();
                assert_eq!(counts[..3], first);
                assert_eq!(cast.first, counts.iter().sum::<usize>());
                assert!(waves.iter().all(|wave| wave.lasts == 300 * STEP_RATE));
                assert_eq!(cast.stays, 60 * STEP_RATE);
                assert_eq!(cast.flood(&kinds).who.len(), MOST_OF_FLOOD);
                // How many come, how many of them at once, and how fast after each other.
                for number in 3..9 {
                    let (one, next) = (&waves[number], &waves[number + 1]);
                    assert!(next.every <= one.every, "{id}: wave {}", number + 2);
                }
                let (last, hard) = (&waves[9], [&waves[2], &waves[5], &waves[8]]);
                assert!(last.together >= waves[8].together && last.who.len() >= counts[8]);
                assert!(hard.windows(2).all(|two| {
                    two[1].together > two[0].together && two[1].who.len() > two[0].who.len()
                }));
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
            let all = [
                "bandit", "breaker", "crawler", "gunner", "raider", "welder", "worker",
            ];
            assert!(known.iter().eq(all), "{id}: {known:?}");
        }
    }

    /// Seldom, never twice, only in the waves that the raid says, and nobody else is another one
    /// because of them.
    #[test]
    fn there_is_never_more_than_one_elite_raider() {
        const RAIDS: u64 = 600;
        for id in ["factory", "forest", "dam", "moor", "carpathia"] {
            let raid = pack::Raid::load(id).unwrap();
            let mut without = raid.clone();
            let said = without.elite.take().unwrap();
            let mut with = 0;
            for chance in 0..RAIDS {
                let who = |raid| {
                    let cast = Cast::of_raid(raid, 0, chance).unwrap();
                    let all = (0..cast.most()).map(|who| cast.npc(who).id.clone());
                    (all.collect::<Vec<_>>(), cast.waves)
                };
                let ((all, waves), (others, _)) = (who(&raid), who(&without));
                let is_elite = |id: &String| id == "elite_raider";
                assert!(!others.iter().any(is_elite) && all.len() == others.len());
                let changed = all.iter().zip(&others).filter(|(one, other)| one != other);
                let changed: Vec<_> = changed.collect();
                assert!(changed.len() <= 1, "{id} {chance}: {changed:?}");
                let Some(at) = all.iter().position(is_elite) else {
                    assert!(changed.is_empty());
                    continue;
                };
                assert!(changed[0].1.starts_with("raider_"));
                with += 1;
                let mut end = 0;
                let wave = waves.iter().position(|(count, _)| {
                    end += count;
                    at < end
                });
                let wave = wave.unwrap() + 1;
                assert!(
                    (said.waves[0]..=said.waves[1]).contains(&wave),
                    "{id} {wave}"
                );
            }
            let share = with * 100 / RAIDS;
            assert!((27..40).contains(&share), "{id}: {share} percent");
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
