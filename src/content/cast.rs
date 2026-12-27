//! Who is in a raid beside the player.

use anyhow::Result;
use backup_sim::enemies::Kind;

use super::pack::Npc;

/// Those that are there from the beginning, and that the swarm is made of, in turns.
const NPCS: [&str; 2] = ["bandit_a", "bandit_b"];

#[derive(Clone, Debug)]
pub struct Cast {
    pub npcs: Vec<Npc>,
    /// How many there are to begin with. The numbers after theirs are for the swarm.
    pub first: usize,
}

impl Cast {
    pub fn new(first: usize) -> Result<Self> {
        let npcs = NPCS.into_iter().map(Npc::load);
        Ok(Self {
            npcs: npcs.collect::<Result<_>>()?,
            first,
        })
    }

    /// Which of the npcs an enemy is, by its number in the rules.
    pub fn which(&self, who: usize) -> usize {
        who.checked_sub(self.first).unwrap_or(who) % self.npcs.len()
    }

    pub fn npc(&self, who: usize) -> &Npc {
        &self.npcs[self.which(who)]
    }

    /// What the rules have to know about each.
    pub fn kinds(&self) -> Result<Vec<Kind>> {
        let kinds = self.npcs.iter().map(|npc| npc.rules(&npc.shape()?));
        kinds.collect()
    }
}
