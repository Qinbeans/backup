//! Rounds going into magazines and out of them. At home that is done at once, and in a raid one
//! round after another, for as long as nothing else is done.

use std::collections::BTreeSet;

use backup_sim::stash::{Catalogue, Id, Refusal, Rounds, Stash};

/// Seconds for each round that goes in, and that comes out.
const IN: f32 = 0.35;
const OUT: f32 = 0.2;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Task {
    /// These loose rounds onto others, or into a magazine.
    Fill {
        from: Id,
        to: Id,
    },
    /// Any loose ones of a kind into a magazine.
    Load {
        kind: String,
        to: Id,
    },
    Unload(Id),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Work {
    task: Task,
    /// Seconds until the next round.
    wait: f32,
}

impl Task {
    /// Do it with at most so many rounds. Returns how many it were.
    fn go(
        &self,
        most: u16,
        without: &BTreeSet<Id>,
        stash: &mut Stash,
        catalogue: &Catalogue,
    ) -> Result<u16, Refusal> {
        match self {
            Self::Fill { from, to } => stash.fill(*from, *to, most, catalogue),
            Self::Load { kind, to } => {
                let from = stash.next_for(*to, kind, without);
                stash.fill(from.ok_or(Refusal::Unknown)?, *to, most, catalogue)
            }
            Self::Unload(id) => stash.empty(*id, most, catalogue),
        }
    }

    /// Do all of it, without any of `without`.
    pub fn whole(
        &self,
        without: &BTreeSet<Id>,
        stash: &mut Stash,
        catalogue: &Catalogue,
    ) -> Result<(), Refusal> {
        self.go(u16::MAX, without, stash, catalogue)?;
        // What one tile had was perhaps not enough.
        while matches!(self, Self::Load { .. })
            && self.go(u16::MAX, without, stash, catalogue).is_ok()
        {}
        Ok(())
    }
}

impl Work {
    pub fn new(task: Task) -> Self {
        let wait = match task {
            Task::Unload(_) => OUT,
            _ => IN,
        };
        Self { task, wait }
    }

    /// The magazine that is worked on.
    pub fn on(&self) -> Id {
        match self.task {
            Task::Fill { to, .. } | Task::Load { to, .. } => to,
            Task::Unload(id) => id,
        }
    }

    /// Go on. Returns whether another round was moved, and an error once no more can be.
    pub fn update(
        &mut self,
        delta: f32,
        without: &BTreeSet<Id>,
        stash: &mut Stash,
        catalogue: &Catalogue,
    ) -> Result<bool, Refusal> {
        self.wait -= delta;
        if self.wait > 0.0 {
            return Ok(false);
        }
        self.task.go(1, without, stash, catalogue)?;
        self.wait += Self::new(self.task.clone()).wait;
        Ok(true)
    }
}

/// Whether these are loose rounds.
pub fn is_loose(id: Id, stash: &Stash, catalogue: &Catalogue) -> bool {
    let kind = stash.get(id).and_then(|p| catalogue.kind(&p.item));
    matches!(
        kind.and_then(|k| k.rounds.as_ref()),
        Some(Rounds::Loose { .. })
    )
}

pub fn is_magazine(id: Id, stash: &Stash, catalogue: &Catalogue) -> bool {
    let kind = stash.get(id).and_then(|p| catalogue.kind(&p.item));
    matches!(
        kind.and_then(|k| k.rounds.as_ref()),
        Some(Rounds::Magazine { .. })
    )
}
