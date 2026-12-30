//! How an enemy throws grenades.

use anyhow::{Context, Result, ensure};
use backup_sim::STEP_RATE;
use backup_sim::enemies::Throws;
use serde::Deserialize;

use crate::content::placeholders;

/// `throws` in an npc's file. One is seen and heard for `wind_up_ms` before it flies.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Throwing {
    /// The full id of the grenade.
    pub grenade: String,
    /// How near and how far off somebody is whom it throws one at, in metres.
    from: f32,
    to: f32,
    /// For how long somebody has to stay where it cannot see them.
    after_ms: u32,
    wind_up_ms: u32,
    /// It thinks of it this often, and does it so many times of a hundred.
    every_ms: u32,
    percent: u8,
}

impl Throwing {
    pub fn check(&self) -> Result<()> {
        let (from, to) = (self.from, self.to);
        ensure!(3.0 < from && from < to && to <= 45.0, "from {from} to {to}");
        ensure!((500..=10_000).contains(&self.wind_up_ms), "wind_up_ms");
        ensure!((1000..=60_000).contains(&self.after_ms), "after_ms");
        ensure!((1000..=60_000).contains(&self.every_ms), "every_ms");
        ensure!((1..=100).contains(&self.percent), "percent");
        Ok(())
    }

    /// `carries` is how many of them it has.
    pub fn rules(&self, carries: u8) -> Result<Throws> {
        let steps = |ms: u32| (ms * STEP_RATE).div_ceil(1000) as u16;
        let number = placeholders::grenade(placeholders::kind(&self.grenade)?);
        let known = number.map(usize::from);
        let grenade = known.and_then(|number| placeholders::grenade_rules().ok()?[number]);
        Ok(Throws {
            grenade: grenade.with_context(|| format!("{} is no grenade", self.grenade))?,
            carries,
            from: self.from,
            to: self.to,
            after: steps(self.after_ms),
            wind_up: steps(self.wind_up_ms),
            every: steps(self.every_ms),
            percent: self.percent,
        })
    }
}
