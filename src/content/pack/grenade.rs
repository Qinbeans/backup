//! Grenades, and what whatever goes off does around it.

use anyhow::{Result, ensure};
use backup_sim::STEP_RATE;
use backup_sim::explosives::{self, Burst};
use serde::Deserialize;

/// What it does where it goes off: the blast, and what flies off it.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bursts {
    /// What the blast does right beside it. It gets less until `reach`, in metres.
    pub damage: u16,
    pub reach: f32,
    /// How many splinters fly off, what each does, and how far they get, in metres.
    #[serde(default)]
    pub splinters: Splinters,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Splinters {
    pub count: u16,
    pub damage: u16,
    /// Armour that is rated lower than this is gone through.
    pub penetration: u8,
    pub reach: f32,
}

/// `grenade` in an `item.json`: it is thrown, and goes off.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Grenade {
    /// How long after its lever is gone it goes off.
    pub fuse_ms: u32,
    /// If it goes off where it hits something: how long after it was thrown it begins to.
    #[serde(default)]
    pub wakes_ms: u32,
    /// How fast it leaves the hand when it is thrown far, in metres a second.
    pub speed: f32,
    pub bursts: Bursts,
}

fn steps(ms: u32) -> u16 {
    (ms * STEP_RATE).div_ceil(1000) as u16
}

impl Bursts {
    pub fn check(&self) -> Result<()> {
        let Self {
            damage,
            reach,
            splinters,
        } = *self;
        ensure!(damage <= 1000, "bursts.damage is {damage}");
        ensure!((0.5..=20.0).contains(&reach), "bursts.reach is {reach}");
        ensure!(
            splinters.count <= 600 && splinters.damage <= 200,
            "bursts.splinters are too many, or do too much"
        );
        ensure!(
            (0.0..=40.0).contains(&splinters.reach),
            "bursts.splinters.reach is {}",
            splinters.reach
        );
        Ok(())
    }

    pub fn rules(&self) -> Burst {
        let tenths = |metres: f32| (metres * 10.0).round() as u16;
        Burst {
            damage: self.damage,
            wide: tenths(self.reach),
            splinters: explosives::Splinters {
                count: self.splinters.count,
                damage: self.splinters.damage,
                penetration: self.splinters.penetration,
                reach: tenths(self.splinters.reach),
            },
        }
    }
}

impl Grenade {
    pub fn check(&self) -> Result<()> {
        let ms = 500..=20_000;
        ensure!(ms.contains(&self.fuse_ms), "fuse_ms is {}", self.fuse_ms);
        ensure!(self.wakes_ms <= self.fuse_ms, "wakes_ms is after fuse_ms");
        ensure!((3.0..=40.0).contains(&self.speed), "speed");
        self.bursts.check()
    }

    /// `kind` is its number among all of them.
    pub fn rules(&self, kind: u8) -> explosives::Grenade {
        explosives::Grenade {
            kind,
            burst: self.bursts.rules(),
            fuse: steps(self.fuse_ms),
            wakes: steps(self.wakes_ms),
            speed: (self.speed * 10.0).round() as u16,
        }
    }
}
