use anyhow::{Context, Result, ensure};
use backup_sim::raid::{MOST_GUARDS, MOST_PORTALS};
use serde::Deserialize;
use serde_json::Value;

use super::{Elite, file};
use crate::config::paths;

/// No level is so large that ways out could be further apart, in metres.
const MOST_APART: f32 = 400.0;

/// `raids/<id>.json`: who comes, and when.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Raid {
    #[serde(rename = "_")]
    _comment: Option<Value>,
    pub id: String,
    pub waves: Vec<Wave>,
    /// For how long the way out is open after each wave, in seconds.
    pub way_out_s: u32,
    /// How many of them open then, all at once: from so many to so many.
    #[serde(default = "only_one")]
    pub ways_out: [usize; 2],
    /// How far each is from the others at least, in metres, if there is room for that.
    #[serde(default)]
    pub ways_apart_m: f32,
    /// Somebody better than the others, who comes more often the longer a raid takes.
    pub elite: Option<Elite>,
    pub flood: Flood,
    /// The boss of the map.
    pub boss: Option<Boss>,
    /// Before the first wave nobody comes for so long, in seconds.
    #[serde(default)]
    pub quiet_s: u32,
    /// Those who hunt the player from the beginning, also between the waves.
    pub roamers: Option<Roamers>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Roamers {
    pub groups: Vec<Party>,
    /// Somebody else comes so long after one of them has died, in seconds. If it is 0, nobody does.
    #[serde(default)]
    pub again_s: u32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Party {
    /// The full ids of npcs.
    pub of: Vec<String>,
    /// How many of them there are, and how many of those keep together.
    pub count: usize,
    #[serde(default = "one")]
    pub together: usize,
    /// Then they hold the guarded place of the map together, however many they are, and nobody comes
    /// for them when they are dead.
    pub guards: Option<Guarded>,
}

/// Somebody whom others guard.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Guarded {
    /// The full id of the npc.
    pub who: String,
    /// In so many of a hundred raids. In the others their guards are there alone.
    pub chance: u32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wave {
    pub groups: Vec<Group>,
    /// So many are there at once, and then one more each time.
    pub together: usize,
    pub every_s: u32,
    /// It is over then, whoever is still alive.
    pub lasts_s: Option<u32>,
    /// Or it is over once the player has killed so many, and they keep coming until then, with so
    /// many alive at once at most.
    pub kills: Option<u16>,
    pub most: Option<usize>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Group {
    /// The full ids of npcs.
    pub of: Vec<String>,
    pub count: usize,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Boss {
    /// The full id of the npc.
    pub who: String,
    /// Those who come with them, stay near them, and go round to the sides of whomever they go for.
    pub with: Option<With>,
    /// The numbers of the waves with which they come. After the first time that is only so if they were killed,
    /// and those of `with` who were killed come again too. 0 is from the beginning: then they are far off, and
    /// know of nobody.
    pub comes: Vec<u8>,
    /// They stay around it. Without it they come for the players.
    pub place: Option<BossPlace>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct With {
    /// The full ids of npcs who hunt as guards.
    pub of: Vec<String>,
    pub count: usize,
}

/// A place of the map.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(untagged)]
pub enum BossPlace {
    Named(Named),
    /// In metres.
    At([f32; 3]),
}

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Named {
    /// The one that the map has for whoever is guarded.
    Guarded,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Flood {
    pub of: Vec<String>,
    pub every_s: u32,
}

fn one() -> usize {
    1
}

fn only_one() -> [usize; 2] {
    [1, 1]
}

impl Raid {
    /// From `raids/<id>.json` in the core pack.
    pub fn load(id: &str) -> Result<Self> {
        let path = paths::core_pack()?.join(format!("raids/{id}.json"));
        let raid: Self = file::json(&path)?;
        let check = || -> Result<()> {
            ensure!(raid.id == id, "id is not the file's name");
            let groups = || raid.waves.iter().flat_map(|wave| &wave.groups);
            let parties = || raid.roamers.iter().flat_map(|roamers| &roamers.groups);
            let lists = groups().map(|group| &group.of).chain([&raid.flood.of]);
            let mut lists = lists.chain(parties().map(|party| &party.of));
            ensure!(lists.all(|of| !of.is_empty()), "of: nobody is in it");
            ensure!(
                parties().all(|party| party.count > 0 && party.together > 0),
                "roamers: count or together is 0"
            );
            ensure!(
                (parties().flat_map(|party| &party.guards))
                    .all(|one| (1..=100).contains(&one.chance)),
                "roamers.guards: chance has to be from 1 to 100 percent"
            );
            let again = raid.roamers.iter().map(|roamers| roamers.again_s);
            ensure!(
                again.chain([raid.quiet_s]).all(|seconds| seconds <= 1000),
                "again_s and quiet_s have to be up to 1000 seconds"
            );
            ensure!(groups().all(|group| group.count > 0), "count is 0");
            let waves = raid.waves.iter();
            let ends = |wave: &Wave| match (wave.lasts_s, wave.kills, wave.most) {
                (Some(_), None, None) => true,
                (None, Some(kills), Some(most)) => kills > 0 && most >= wave.together.max(1),
                _ => false,
            };
            ensure!(
                raid.waves.iter().all(ends),
                "a wave has either lasts_s, or kills and most, which is not less than together"
            );
            if let Some(elite) = &raid.elite {
                elite.check(&raid.waves).context("elite")?;
            }
            if let Some(boss) = &raid.boss {
                let has_wave = |wave: &u8| usize::from(*wave) <= raid.waves.len();
                ensure!(
                    !boss.comes.is_empty()
                        && boss.comes.is_sorted_by(|one, next| one < next)
                        && boss.comes.iter().all(has_wave),
                    "boss: comes has to be the numbers of waves, or 0, in their order"
                );
                let fits =
                    |with: &With| !with.of.is_empty() && (1..=MOST_GUARDS).contains(&with.count);
                ensure!(
                    boss.with.iter().all(fits),
                    "boss: with has to be from 1 to {MOST_GUARDS} of somebody"
                );
            }
            let times = waves.flat_map(|wave| [Some(wave.every_s), wave.lasts_s]);
            let times = times.flatten();
            let mut times = times.chain([raid.way_out_s, raid.flood.every_s]);
            ensure!(
                times.all(|seconds| (1..=3600).contains(&seconds)),
                "every time has to be from 1 to 3600 seconds"
            );
            ensure!(
                (1..=raid.ways_out[1]).contains(&raid.ways_out[0])
                    && raid.ways_out[1] <= MOST_PORTALS,
                "ways_out has to be two numbers from 1 to {MOST_PORTALS}, the smaller one first"
            );
            ensure!(
                (0.0..=MOST_APART).contains(&raid.ways_apart_m),
                "ways_apart_m has to be from 0 to {MOST_APART}"
            );
            Ok(())
        };
        check().with_context(|| format!("{} is broken", path.display()))?;
        Ok(raid)
    }
}
