//! What is said to a server and what it answers, as JSON. It says what the game would like;
//! what comes of it is not up to the game.

use std::collections::BTreeSet;

use anyhow::{Context, Result};
use backup_sim::health::Limb;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::things::{Person, Thing};

/// Raised when a message means something else. It is a part of every address.
pub const VERSION: &str = "v1";

/// The longest answer or question, but for a raid's end.
pub const MOST_BYTES: usize = 1 << 20;

/// Somebody new. The token is told only once.
#[derive(Clone, Serialize, Deserialize)]
pub struct Account {
    pub account: Uuid,
    pub token: String,
}

/// Everything about a player.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Data {
    pub money: u32,
    pub things: Vec<Thing>,
    /// The full ids of what was made at the workbench.
    #[serde(default)]
    pub made: BTreeSet<String>,
    pub person: Person,
}

/// The next raid that the player can begin.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ticket {
    pub raid: Uuid,
    pub seed: u64,
    pub chance: u64,
}

/// A raid begins.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Start {
    pub map: String,
    pub seed: u64,
    pub chance: u64,
    /// Everything as it is before. What is worn and packed goes along.
    pub data: Data,
}

/// How a raid went.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Escaped,
    Died,
    Left,
}

impl From<backup_recording::Outcome> for Outcome {
    fn from(outcome: backup_recording::Outcome) -> Self {
        match outcome {
            backup_recording::Outcome::Escaped => Self::Escaped,
            backup_recording::Outcome::Died => Self::Died,
            backup_recording::Outcome::Left => Self::Left,
        }
    }
}

/// It is over. The recording comes with it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct End {
    pub outcome: Outcome,
    pub kills: u16,
    /// What is left of each limb, in the order of the rules.
    pub health: [u16; Limb::COUNT],
    /// What came out with the player, if they did.
    pub things: Vec<Thing>,
}

/// What has become of a raid.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    /// It has not begun, or is not over.
    Open,
    /// It is over, and that is being looked at.
    Waiting,
    Accepted,
    Refused,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stands {
    pub state: State,
}

/// A line of JSON, and the recording after it.
pub fn write_end(end: &End, recording: &[u8]) -> Result<Vec<u8>> {
    let mut all = serde_json::to_vec(end)?;
    all.push(b'\n');
    all.extend(recording);
    Ok(all)
}

pub fn read_end(all: &[u8]) -> Result<(End, &[u8])> {
    let line = all.iter().take(MOST_BYTES).position(|byte| *byte == b'\n');
    let (end, recording) = all.split_at(line.context("there is no line")?);
    Ok((serde_json::from_slice(end)?, &recording[1..]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_end_comes_back_with_its_recording() {
        let end = End {
            outcome: Outcome::Escaped,
            kills: 3,
            health: [35, 1, 0, 40, 40, 7],
            things: Vec::new(),
        };
        let recording = [b'\n', 0, 255, b'\n'];
        let all = write_end(&end, &recording).unwrap();
        assert_eq!(read_end(&all).unwrap(), (end, &recording[..]));
        assert!(read_end(&recording).is_err());
        assert!(read_end(b"").is_err());
    }
}
