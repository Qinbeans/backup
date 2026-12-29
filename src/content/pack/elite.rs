use anyhow::{Result, ensure};
use serde::Deserialize;

use super::raid::Wave;

/// How often somebody comes who is better than the others, and who that is.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Elite {
    /// One of these each time.
    pub of: Vec<Type>,
    /// They come in the place of one of these, the first of them that a wave has.
    #[serde(default)]
    pub instead_of: Vec<String>,
    /// In so many of a hundred raids one of them comes in this wave: a number for each wave.
    pub percent: Vec<u8>,
    /// And in so many there are even two. The same numbers of waves, or none at all.
    #[serde(default)]
    pub second: Vec<u8>,
    /// With this the numbers are not for waves but for so many seconds each, from the beginning.
    /// They come at any moment of these, beside everybody else.
    pub every_s: Option<u32>,
    /// So many are there at once at most. The others wait until one is dead.
    #[serde(default = "one")]
    pub at_once: usize,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Type {
    /// The full id of an npc.
    pub is: String,
    /// How often it is this one, compared with the others.
    pub share: u32,
}

fn one() -> usize {
    1
}

impl Elite {
    pub(super) fn check(&self, waves: &[Wave]) -> Result<()> {
        let shares = self.of.iter().map(|one| one.share);
        ensure!(
            !self.of.is_empty() && shares.clone().all(|share| (1..=1000).contains(&share)),
            "of has to be somebody, each with a share from 1 to 1000"
        );
        ensure!(self.at_once > 0, "at_once is 0");
        let is_right =
            (self.percent.iter().enumerate()).all(|(i, one)| self.two(i) <= *one && *one <= 100);
        ensure!(
            is_right && (self.second.is_empty() || self.second.len() == self.percent.len()),
            "second has to have as many numbers as percent, none of them higher, and up to 100"
        );
        if let Some(every) = self.every_s {
            ensure!(
                (1..=3600).contains(&every),
                "every_s has to be from 1 to 3600 seconds"
            );
            return Ok(());
        }
        ensure!(
            self.percent.len() == waves.len(),
            "percent has to have a number for each wave"
        );
        for (i, (percent, wave)) in self.percent.iter().zip(waves).enumerate() {
            let of = |group: &super::raid::Group| {
                let is_one = group.of.iter().all(|id| self.instead_of.contains(id));
                if is_one { group.count } else { 0 }
            };
            let places: usize = wave.groups.iter().map(of).sum();
            let most = usize::from(*percent > 0) + usize::from(self.two(i) > 0);
            ensure!(
                places >= most,
                "in wave {} there are too few to come instead of",
                i + 1
            );
        }
        Ok(())
    }

    /// In so many of a hundred there are two.
    pub fn two(&self, number: usize) -> u8 {
        self.second.get(number).copied().unwrap_or(0)
    }
}
