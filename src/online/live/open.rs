use std::sync::Arc;

use anyhow::{Context, Result};
use backup_sim::raid::Raid;
use backup_sim::time::Time;

use super::{Begins, Live, pack};
use crate::content::maps;
use crate::online::book;
use crate::online::connection::Connection;

impl Live {
    /// Everything that it takes to be in this raid, without anything to look at.
    pub fn open(connection: Connection, begins: Arc<Begins>) -> Result<Self> {
        let map = maps::open()?.iter().find(|map| map.id == begins.map);
        let level = map.context("there is no such map")?.build(begins.seed)?;
        let stats = begins.person.character().context("nobody is like this")?;
        let taken = pack::taken(begins.me, &begins.things)?;
        let loadout = book::loadout(&taken, stats.stats())?;
        // What is really in it, the server says.
        let raid = Raid::new(level, begins.chance, &loadout);
        let raid = raid.with_time(Time::from_steps(begins.time));
        Ok(Self::new(connection, begins, raid))
    }
}
