use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::Value;

use super::map::Air;
use super::{file, name};
use crate::config::paths;

/// How far off a target can be, and how far to a side, in metres. The lane is no longer or wider.
pub const LONG: f32 = 310.0;
pub const WIDE: f32 = 6.0;
/// The fastest that one goes, in metres a second.
const FAST: f32 = 6.0;
/// More would not fit beside each other.
const MOST: usize = 24;

/// `range/range.json`: what stands where on the range in the Workshop.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Range {
    #[serde(rename = "_")]
    _comment: Option<Value>,
    pub boards: Vec<Board>,
    pub targets: Vec<Target>,
    pub air: Air,
}

/// A plain target. `away` is how far it is from where one stands, and `across` how far to the
/// right of the middle, in metres.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Board {
    pub away: f32,
    pub across: f32,
}

/// One that is shaped like somebody.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Target {
    /// Its full id among the npcs.
    pub npc: String,
    pub away: f32,
    pub across: f32,
    pub moves: Option<Moves>,
}

/// It goes sideways as far as there and back, so many metres a second.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Moves {
    pub to: f32,
    pub speed: f32,
}

impl Range {
    pub fn load() -> Result<Self> {
        let path = paths::core_pack()?.join("range/range.json");
        let range: Self = file::json(&path)?;
        let checked = range.check();
        checked.with_context(|| format!("{} is broken", path.display()))?;
        Ok(range)
    }

    /// How far away something goes from side to side.
    pub fn rails(&self) -> Vec<f32> {
        let moving = self.targets.iter().filter(|one| one.moves.is_some());
        moving.map(|one| one.away).collect()
    }

    fn check(&self) -> Result<()> {
        ensure!(!self.targets.is_empty(), "targets: there are none");
        let (boards, targets) = (self.boards.len(), self.targets.len());
        ensure!(boards.max(targets) <= MOST, "there are more than {MOST}");
        let boards = self.boards.iter().map(|one| [one.away, one.across]);
        let targets = self.targets.iter().map(|one| [one.away, one.across]);
        for [away, across] in boards.chain(targets) {
            ensure!((3.0..=LONG).contains(&away), "away is {away}");
            ensure!((-WIDE..=WIDE).contains(&across), "across is {across}");
        }
        for one in &self.targets {
            name(&one.npc)?;
            let Some(Moves { to, speed }) = one.moves else {
                continue;
            };
            let is_far = (to - one.across).abs() >= 1.0;
            ensure!((-WIDE..=WIDE).contains(&to) && is_far, "moves: to is {to}");
            ensure!(speed > 0.0 && speed <= FAST, "moves: speed is {speed}");
        }
        self.air.check().context("air")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_marked_from_near_to_far() {
        let range = Range::load().unwrap();
        let away: Vec<f32> = range.boards.iter().map(|board| board.away).collect();
        assert_eq!(away, [10.0, 25.0, 50.0, 100.0, 200.0, 300.0]);
        assert!(
            range
                .targets
                .iter()
                .filter(|one| one.moves.is_some())
                .count()
                >= 2
        );
    }

    #[test]
    fn mistakes_are_named() {
        let good = r#"{"boards": [{"away": 10, "across": 1}],
            "targets": [{"npc": "core:one", "away": 20, "across": 0, "moves": {"to": 4, "speed": 2}}],
            "air": {"light": [0.1, 0.1, 0.1], "fog": {"color": [1, 2, 3], "from": 2, "to": 13}}}"#;
        let read = |text: &str| -> Result<()> { serde_json::from_str::<Range>(text)?.check() };
        read(good).unwrap();
        for (from, to, named) in [
            ("\"away\": 10", "\"away\": 400", "away"),
            ("\"across\": 0", "\"across\": -30", "across"),
            ("core:one", "one", "one"),
            ("\"to\": 4", "\"to\": 0", "to is 0"),
            ("\"speed\": 2", "\"speed\": 0", "speed"),
            ("\"to\": 13", "\"to\": 1", "air"),
            ("\"npc\"", "\"who\"", "who"),
        ] {
            let error = format!("{:#}", read(&good.replace(from, to)).unwrap_err());
            assert!(error.contains(named), "{to}: {error}");
        }
    }
}
