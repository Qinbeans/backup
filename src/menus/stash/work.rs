//! Rounds going into magazines, tubes and chambers and out of them. At home that is done at once, and
//! in a raid one round after another, for as long as nothing else is done.

use backup_sim::stash::{Catalogue, Id, Layers, Stash};

use crate::loot::Deed;

/// Seconds for each round that goes in, and that comes out.
const IN: f32 = 0.35;
const OUT: f32 = 0.2;
/// Seconds for the round in a chamber, for which the bolt is held open.
const CHAMBER: f32 = 0.9;

/// Rounds that go one by one.
#[derive(Clone, Debug, PartialEq)]
pub struct Work {
    /// With one round each, over and over.
    deeds: Vec<Deed>,
    next: usize,
    /// Seconds until the next round.
    wait: f32,
}

impl Work {
    pub fn new(deed: Deed) -> Self {
        Self::of(vec![deed.with_most(1)])
    }

    /// Load a magazine or a tube with so many of each, over and over.
    pub fn mix(each: &Layers, to: Id) -> Self {
        let rounds = each.iter().flat_map(|(kind, many)| {
            let deed = Deed::Load {
                kind: kind.clone(),
                to,
                most: 1,
            };
            std::iter::repeat_n(deed, usize::from(*many))
        });
        Self::of(rounds.collect())
    }

    fn of(deeds: Vec<Deed>) -> Self {
        let wait = deeds.first().map_or(0.0, Self::takes);
        Self {
            deeds,
            next: 0,
            wait,
        }
    }

    fn takes(deed: &Deed) -> f32 {
        match deed {
            Deed::Unload { .. } => OUT,
            Deed::Chamber { .. } | Deed::Clear(_) => CHAMBER,
            _ => IN,
        }
    }

    /// What is done with the next round.
    pub fn deed(&self) -> Option<&Deed> {
        self.deeds.get(self.next)
    }

    /// The magazine or gun that is worked on.
    pub fn on(&self) -> Option<Id> {
        match self.deed()? {
            Deed::Fill { to: id, .. }
            | Deed::Load { to: id, .. }
            | Deed::Chamber { gun: id, .. }
            | Deed::Unload { id, .. }
            | Deed::Clear(id) => Some(*id),
            _ => None,
        }
    }

    /// Whether there is no more to do after one round.
    pub fn is_single(&self) -> bool {
        matches!(self.deed(), Some(Deed::Chamber { .. } | Deed::Clear(_)))
    }

    /// Go on. Returns what is to be done now, if it is time for another round.
    pub fn update(&mut self, delta: f32) -> Option<Deed> {
        self.wait -= delta;
        if self.wait > 0.0 {
            return None;
        }
        let deed = self.deed()?.clone();
        self.next = (self.next + 1) % self.deeds.len();
        self.wait += self.deed().map_or(0.0, Self::takes);
        Some(deed)
    }
}

/// Whether these are loose rounds.
pub fn is_loose(id: Id, stash: &Stash, catalogue: &Catalogue) -> bool {
    let packed = stash.get(id);
    packed.is_some_and(|packed| catalogue.is_loose(&packed.item))
}

/// Whether loose rounds go into it: a magazine, or a gun with a tube.
pub fn can_be_filled(id: Id, stash: &Stash, catalogue: &Catalogue) -> bool {
    let packed = stash.get(id);
    packed.is_some_and(|packed| catalogue.can_be_filled(&packed.item))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mix_goes_in_over_and_over() {
        let each = vec![("ball".to_owned(), 2), ("tracer".to_owned(), 1)];
        let mut work = Work::mix(&each, 7);
        assert_eq!(work.on(), Some(7));
        assert_eq!(work.update(IN / 2.0), None);
        let mut went = Vec::new();
        while went.len() < 6 {
            if let Some(Deed::Load {
                kind,
                to: 7,
                most: 1,
            }) = work.update(IN / 2.0)
            {
                went.push(kind);
            }
        }
        let third = ["ball", "ball", "tracer"];
        assert_eq!(went, [third, third].concat());
    }
}
