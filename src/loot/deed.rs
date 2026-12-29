//! What one does with things, once it is carried out: whoever plays has it done at once on what they
//! see, and whoever runs the raid does the same with what there really is.

use std::collections::BTreeSet;

use backup_sim::stash::{Catalogue, Grid, Id, Place, Refusal, Stash};
use serde::{Deserialize, Serialize};

use super::written;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Deed {
    Put {
        id: Id,
        #[serde(with = "written::place")]
        place: Place,
    },
    /// Onto another thing, wherever it goes there.
    Fit { id: Id, on: Id },
    /// At a certain place on it.
    FitAt {
        id: Id,
        #[serde(with = "written::place")]
        place: Place,
    },
    /// At most so many of these loose rounds onto others, or on top of what is in a magazine or a tube.
    Fill { from: Id, to: Id, most: u16 },
    /// The same with any loose ones of a kind.
    Load { kind: String, to: Id, most: u16 },
    /// At most so many rounds out of a magazine or a tube.
    Unload { id: Id, most: u16 },
    /// One loose round of a kind into the chamber of a gun.
    Chamber { kind: String, gun: Id },
    /// Take the round out that is ready to fire in a gun.
    Clear(Id),
    /// Wherever there is room on the other side.
    Across(Id),
    /// Into the backpack or a pocket, though it could be worn.
    Pack(Id),
    /// Fold its stock, or open it.
    Flip(Id),
    /// Get rid of it for good.
    ThrowAway(Id),
}

impl Deed {
    /// The same with at most so many rounds, if it is about rounds.
    pub fn with_most(mut self, many: u16) -> Self {
        if let Self::Fill { most, .. } | Self::Load { most, .. } | Self::Unload { most, .. } =
            &mut self
        {
            *most = many;
        }
        self
    }

    /// The things that it is done with.
    fn things(&self) -> [Option<Id>; 2] {
        let on = |place: &Place| match place {
            Place::Fitted { to, .. }
            | Place::Tiles {
                grid: Grid::Inside(to),
                ..
            } => Some(*to),
            _ => None,
        };
        match self {
            Self::Put { id, place } | Self::FitAt { id, place } => [Some(*id), on(place)],
            Self::Fit { id: one, on: other }
            | Self::Fill {
                from: one,
                to: other,
                ..
            } => [Some(*one), Some(*other)],
            Self::Load { to: id, .. }
            | Self::Unload { id, .. }
            | Self::Chamber { gun: id, .. }
            | Self::Clear(id)
            | Self::Across(id)
            | Self::Pack(id)
            | Self::Flip(id)
            | Self::ThrowAway(id) => [Some(*id), None],
        }
    }

    /// Whether it is done with a bag that nobody has looked through, or with something in it.
    pub fn concerns_closed(&self, stash: &Stash) -> bool {
        let mut things = self.things().into_iter().flatten();
        things.any(|id| stash.is_closed(id) || stash.closed_around(id).is_some())
    }

    /// Do it. Nothing is changed if it is refused, and nothing can be done with what is `unknown`.
    pub fn carry_out(
        &self,
        unknown: &BTreeSet<Id>,
        stash: &mut Stash,
        catalogue: &Catalogue,
    ) -> Result<(), Refusal> {
        for id in self.things().into_iter().flatten() {
            let (under, _) = stash.under(id).ok_or(Refusal::Unknown)?;
            let (bag, _) = stash.outermost(id).ok_or(Refusal::Unknown)?;
            if unknown.contains(&under) || unknown.contains(&bag) {
                return Err(Refusal::Unknown);
            }
        }
        match self {
            Self::Put { id, place } => stash.put(*id, *place, catalogue),
            Self::Fit { id, on } => stash.fit(*id, *on, catalogue),
            Self::FitAt { id, place } => stash.fit_at(*id, *place, catalogue),
            Self::Fill { from, to, most } => stash.fill(*from, *to, *most, catalogue).map(|_| ()),
            Self::Load { kind, to, most } => {
                let mut next = |most| {
                    let from = stash.next_for(*to, kind, unknown);
                    stash.fill(from.ok_or(Refusal::Unknown)?, *to, most, catalogue)
                };
                let mut left = most.saturating_sub(next(*most)?);
                // What one tile had was perhaps not enough.
                while let Some(more) = (left > 0).then(|| next(left).ok()).flatten() {
                    left = left.saturating_sub(more);
                }
                Ok(())
            }
            Self::Unload { id, most } => stash.empty(*id, *most, catalogue).map(|_| ()),
            Self::Chamber { kind, gun } => {
                let from = stash.next_for(*gun, kind, unknown);
                stash.chamber(from.ok_or(Refusal::Unknown)?, *gun, catalogue)
            }
            Self::Clear(gun) => stash.clear(*gun, catalogue),
            Self::Across(id) => stash.quick_move(*id, catalogue),
            Self::Pack(id) => stash.stow(*id, catalogue),
            Self::Flip(id) => stash.flip(*id, catalogue),
            Self::ThrowAway(id) => stash.throw_away(*id, catalogue),
        }
    }
}
