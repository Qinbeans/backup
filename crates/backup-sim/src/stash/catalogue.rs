use std::collections::BTreeMap;

use super::{Terms, Worn};
use crate::player::is_traced;

/// Tiles across and down.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Size {
    pub wide: u8,
    pub high: u8,
}

impl Size {
    pub const fn new(wide: u8, high: u8) -> Self {
        Self { wide, high }
    }

    /// Lying on its side, or not.
    pub fn turned(self, turned: bool) -> Self {
        if turned {
            Self::new(self.high, self.wide)
        } else {
            self
        }
    }
}

/// What is the same for all things of one kind. The rules know no kind by name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kind {
    pub size: Size,
    /// How big a gun is with its stock set the other way: folded, or open if it comes folded.
    pub flipped: Option<Size>,
    /// Whether it is a stock that folds.
    pub folds: bool,
    /// How many tiles longer a gun is with this on it.
    pub longer: u8,
    /// What it weighs, without anything that is on it, and with all the rounds that it can be
    /// or hold.
    pub grams: u32,
    /// What a new one costs: of loose rounds a full tile of them, and of a magazine one
    /// with nothing in it.
    pub price: u32,
    /// What it has to do with rounds, if anything.
    pub rounds: Option<Rounds>,
    /// How much it can take until it is used up, if it is armour.
    pub lasts: Option<u16>,
    /// What it can be worn as, if at all.
    pub worn: Option<Worn>,
    /// The room it gives when worn, such as a backpack's or that of pockets on a vest.
    pub holds: Option<Size>,
    /// The kinds that feed it, for a weapon: of every calibre that it can have.
    pub fed_by: Vec<String>,
    /// The calibre that a weapon has, or that a part gives to the weapon it is on.
    pub calibre: Option<String>,
    /// The only calibres of a weapon that it can be on. Without any it goes on all. Of a
    /// magazine this is the calibre of what is in it.
    pub suits: Vec<String>,
    /// The places on it for other things.
    pub mounts: Vec<Mount>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Rounds {
    /// Loose ones, and so many of them on a tile at most.
    Loose { most: u16 },
    Magazine {
        holds: u16,
        /// The kind of loose ones that is in it.
        of: String,
        /// The kind of tracers that every third one is instead. See [`is_traced`].
        tracer: Option<String>,
        /// The same for all kinds that are the same magazine, with other rounds in it.
        family: String,
        /// What it weighs with nothing in it, in grams.
        empty: u32,
    },
}

impl Rounds {
    pub fn most(&self) -> u16 {
        match self {
            Self::Loose { most } => *most,
            Self::Magazine { holds, .. } => *holds,
        }
    }

    /// The kind of loose round at this place in a magazine, counted from 0 at the bottom.
    pub fn at(&self, place: u16) -> Option<&str> {
        match self {
            Self::Loose { .. } => None,
            Self::Magazine { of, tracer, .. } => {
                let tracer = tracer.as_ref().filter(|_| is_traced(place));
                Some(tracer.unwrap_or(of))
            }
        }
    }

    /// How many of each kind of loose round there are in a magazine with so many.
    pub fn inside(&self, count: u16) -> Vec<(&str, u16)> {
        let mut all: Vec<(&str, u16)> = Vec::new();
        for kind in (0..count).filter_map(|place| self.at(place)) {
            match all.iter_mut().find(|(known, _)| *known == kind) {
                Some((_, many)) => *many += 1,
                None => all.push((kind, 1)),
            }
        }
        all
    }
}

/// A place on a thing where another one can be fitted, such as for a sight.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mount {
    pub name: String,
    /// The kinds that go there.
    pub takes: Vec<String>,
    /// Whether the thing is of no use without anything there.
    pub is_needed: bool,
    /// What it takes for the place to be there: a muzzle is on a barrel.
    pub terms: Terms,
    /// What some of the kinds that go there ask besides.
    pub parts: BTreeMap<String, Terms>,
}

impl Mount {
    /// One that is always there, and that asks nothing.
    pub fn new(name: impl Into<String>, takes: Vec<String>) -> Self {
        Self {
            name: name.into(),
            takes,
            is_needed: false,
            terms: Terms::default(),
            parts: BTreeMap::new(),
        }
    }

    /// Whether this kind goes there at all.
    pub fn takes(&self, kind: &str) -> bool {
        self.takes.iter().any(|takes| takes == kind)
    }
}

/// One thing somebody owns.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub kind: String,
    /// How many rounds it is or holds, or how much it can still take if it is armour. 0 for
    /// what has nothing to do with either.
    pub count: u16,
    /// How many positions the selector and the sight of a gun were turned on, and 1 if its stock is
    /// set the other way than it comes. It keeps that from one raid to the next.
    pub dials: [u8; 3],
}

impl Item {
    /// Whether its stock is set the other way: folded, or open if it comes folded.
    pub fn is_flipped(&self) -> bool {
        self.dials[2] != 0
    }

    pub(super) fn flip(&mut self, flipped: bool) {
        self.dials[2] = flipped.into();
    }
}

/// Every kind of thing there is, by its id.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Catalogue(pub(super) BTreeMap<String, Kind>);

impl Catalogue {
    pub fn new(kinds: impl IntoIterator<Item = (String, Kind)>) -> Self {
        Self(kinds.into_iter().collect())
    }

    pub fn kind(&self, item: &Item) -> Option<&Kind> {
        self.0.get(&item.kind)
    }

    /// One of a kind as it comes: with all the rounds that it can be or hold, and unused.
    pub fn new_item(&self, kind: &str) -> Item {
        let known = self.0.get(kind);
        let rounds = known.and_then(|kind| kind.rounds.as_ref());
        let lasts = known.and_then(|kind| kind.lasts);
        Item {
            kind: kind.into(),
            count: rounds.map(Rounds::most).or(lasts).unwrap_or(0),
            dials: [0; 3],
        }
    }

    /// How much it could take when it was new, if it is armour.
    pub fn lasts(&self, item: &Item) -> Option<u16> {
        self.kind(item)?.lasts
    }

    /// How many rounds it can be or hold, if it has to do with them.
    pub fn most(&self, item: &Item) -> Option<u16> {
        self.kind(item)?.rounds.as_ref().map(Rounds::most)
    }

    /// What it weighs with what is in it, in grams.
    pub fn grams(&self, item: &Item) -> u32 {
        let Some(kind) = self.kind(item) else {
            return 0;
        };
        let (empty, most) = match &kind.rounds {
            None => return kind.grams,
            Some(Rounds::Loose { most }) => (0, *most),
            Some(Rounds::Magazine { holds, empty, .. }) => (*empty, *holds),
        };
        let full = kind.grams.saturating_sub(empty);
        empty + full * u32::from(item.count) / u32::from(most.max(1))
    }

    /// The kind that a magazine of this family is with these rounds in it, and with these tracers among
    /// them.
    pub(super) fn magazine(&self, wanted: &str, with: &str, among: Option<&str>) -> Option<&str> {
        let mut kinds = self.0.iter();
        let found = kinds.find(|(_, kind)| {
            matches!(&kind.rounds, Some(Rounds::Magazine { of, tracer, family, .. })
                if family == wanted && of == with && tracer.as_deref() == among)
        });
        found.map(|(id, _)| id.as_str())
    }

    /// Whether there is anything that it can be fitted to.
    pub fn is_fitted(&self, item: &Item) -> bool {
        let mut mounts = self.0.values().flat_map(|kind| &kind.mounts);
        mounts.any(|mount| mount.takes.contains(&item.kind))
    }

    /// How much room a thing takes with nothing on it that makes it longer. A folded stock
    /// changes it. For something in a stash, ask [`Stash::size`](super::Stash::size).
    pub fn size(&self, item: &Item) -> Option<Size> {
        let kind = self.kind(item)?;
        Some(match kind.flipped {
            Some(flipped) if item.is_flipped() => flipped,
            _ => kind.size,
        })
    }
}
