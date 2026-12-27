use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::Value;

use super::file;
use crate::config::paths;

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
    pub flood: Flood,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wave {
    pub groups: Vec<Group>,
    /// So many are there at once, and then one more each time.
    pub together: usize,
    pub every_s: u32,
    /// It is over then, whoever is still alive.
    pub lasts_s: u32,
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
pub struct Flood {
    pub of: Vec<String>,
    pub every_s: u32,
}

impl Raid {
    /// From `raids/<id>.json` in the core pack.
    pub fn load(id: &str) -> Result<Self> {
        let path = paths::core_pack()?.join(format!("raids/{id}.json"));
        let raid: Self = file::json(&path)?;
        let check = || -> Result<()> {
            ensure!(raid.id == id, "id is not the file's name");
            let groups = || raid.waves.iter().flat_map(|wave| &wave.groups);
            let mut lists = groups().map(|group| &group.of).chain([&raid.flood.of]);
            ensure!(lists.all(|of| !of.is_empty()), "of: nobody is in it");
            ensure!(groups().all(|group| group.count > 0), "count is 0");
            let waves = raid.waves.iter();
            let times = waves.flat_map(|wave| [wave.every_s, wave.lasts_s]);
            let mut times = times.chain([raid.way_out_s, raid.flood.every_s]);
            ensure!(
                times.all(|seconds| (1..=3600).contains(&seconds)),
                "every time has to be from 1 to 3600 seconds"
            );
            Ok(())
        };
        check().with_context(|| format!("{} is broken", path.display()))?;
        Ok(raid)
    }
}
