//! Rounds going into magazines and out of them. At home that is done at once, and in a raid one
//! round after another, for as long as nothing else is done.

use backup_sim::stash::{Catalogue, Id, Rounds, Stash};

use crate::loot::Deed;

/// Seconds for each round that goes in, and that comes out.
const IN: f32 = 0.35;
const OUT: f32 = 0.2;

/// Rounds that go one by one.
#[derive(Clone, Debug, PartialEq)]
pub struct Work {
    /// With one round.
    deed: Deed,
    /// Seconds until the next round.
    wait: f32,
}

impl Work {
    pub fn new(deed: Deed) -> Self {
        let deed = deed.with_most(1);
        let wait = Self::takes(&deed);
        Self { deed, wait }
    }

    fn takes(deed: &Deed) -> f32 {
        match deed {
            Deed::Unload { .. } => OUT,
            _ => IN,
        }
    }

    /// The magazine that is worked on.
    pub fn on(&self) -> Option<Id> {
        match self.deed {
            Deed::Fill { to: id, .. } | Deed::Load { to: id, .. } | Deed::Unload { id, .. } => {
                Some(id)
            }
            _ => None,
        }
    }

    /// Go on. Returns what is to be done now, if it is time for another round.
    pub fn update(&mut self, delta: f32) -> Option<Deed> {
        self.wait -= delta;
        if self.wait > 0.0 {
            return None;
        }
        self.wait += Self::takes(&self.deed);
        Some(self.deed.clone())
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
