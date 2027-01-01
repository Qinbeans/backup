use std::collections::BTreeMap;

use super::{Layers, Rail, Reach, Side, Terms, Worn};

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
    /// How many shells go into the tube of a gun as it comes, or how many more with this part on it.
    pub shells: u16,
    /// The calibre that a weapon has, or that a part gives to the weapon it is on.
    pub calibre: Option<String>,
    /// The only calibres of a weapon that it can be on. Without any it goes on all. Of a
    /// magazine this is the calibre of what is in it.
    pub suits: Vec<String>,
    /// The places on it for other things.
    pub mounts: Vec<Mount>,
    /// The rows of slots that it can have, if it is a gun.
    pub rails: Vec<Rail>,
    /// How much of a rail it takes, if it is clamped to one.
    pub reach: Option<Reach>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Rounds {
    /// Loose ones, and so many of them on a tile at most.
    Loose { most: u16 },
    Magazine {
        holds: u16,
        /// The kind of loose ones that is in it, or at the bottom if there are others above.
        of: String,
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
}

/// A place on a thing where another one can be fitted, such as for a sight.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mount {
    pub name: String,
    /// The rail that it is on, if what goes there is clamped into slots.
    pub side: Option<Side>,
    /// Whether it has to be behind everything else on that rail, as a magnifier.
    pub is_rear: bool,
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
            side: None,
            is_rear: false,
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
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Item {
    pub kind: String,
    /// How many rounds it is or holds, or how much it can still take if it is armour. For a gun with a
    /// tube, how many shells are in that. 0 for what has nothing to do with either.
    pub count: u16,
    /// What is in a tube, or in a magazine that has more than one kind in it: from the bottom up, and
    /// `count` in all. The last is the first that comes out.
    pub layers: Layers,
    /// The kind of loose round that is ready to fire in a gun.
    pub chamber: Option<String>,
    /// How many positions the selector and the sight of a gun were turned on, and 1 if its stock is
    /// set the other way than it comes. It keeps that from one raid to the next.
    pub dials: [u8; 3],
    /// The slot of a rail that it is clamped into, while it is on a gun. Of a section of rail it is the
    /// rearmost hole that it is bolted into, and what is on the section has its slots counted from that.
    pub slot: Option<u8>,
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
        let shells = known.map(|kind| (kind.shells, kind.fed_by.first()));
        let shells = shells.filter(|(shells, _)| *shells > 0);
        let layers = shells.and_then(|(shells, usual)| Some((usual?.clone(), shells)));
        let layers: Layers = layers.into_iter().collect();
        let shells = layers.first().map(|(_, shells)| *shells);
        Item {
            kind: kind.into(),
            count: rounds.map(Rounds::most).or(lasts).or(shells).unwrap_or(0),
            layers,
            ..Item::default()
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
            Some(Rounds::Loose { most }) => (0, *most),
            Some(Rounds::Magazine { holds, empty, .. }) if item.layers.is_empty() => {
                (*empty, *holds)
            }
            other => {
                let own = match other {
                    Some(Rounds::Magazine { empty, .. }) => *empty,
                    _ => kind.grams,
                };
                let each = self.loose_in(item);
                return each.fold(own, |all, (loose, count)| {
                    let most = loose.rounds.as_ref().map_or(1, Rounds::most).max(1);
                    all + loose.grams * u32::from(count) / u32::from(most)
                });
            }
        };
        let full = kind.grams.saturating_sub(empty);
        empty + full * u32::from(item.count) / u32::from(most.max(1))
    }

    /// The kind that a magazine of this family is with these rounds at the bottom.
    pub(super) fn magazine(&self, wanted: &str, with: &str) -> Option<&str> {
        let mut kinds = self.0.iter();
        let found = kinds.find(|(_, kind)| {
            matches!(&kind.rounds, Some(Rounds::Magazine { of, family, .. })
                if family == wanted && of == with)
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
