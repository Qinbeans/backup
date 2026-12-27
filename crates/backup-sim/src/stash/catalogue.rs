use std::collections::BTreeMap;

use super::Worn;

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
    /// What it can be worn as, if at all.
    pub worn: Option<Worn>,
    /// The room it gives when worn, such as a backpack's.
    pub holds: Option<Size>,
    /// The kind that feeds it, for a weapon.
    pub fed_by: Option<String>,
}

/// One thing somebody owns.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub kind: String,
}

/// Every kind of thing there is, by its id.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Catalogue(BTreeMap<String, Kind>);

impl Catalogue {
    pub fn new(kinds: impl IntoIterator<Item = (String, Kind)>) -> Self {
        Self(kinds.into_iter().collect())
    }

    pub fn kind(&self, item: &Item) -> Option<&Kind> {
        self.0.get(&item.kind)
    }

    /// How much room a thing takes. Always ask here and not its kind: a folded stock or a
    /// longer barrel will change it.
    pub fn size(&self, item: &Item) -> Option<Size> {
        self.kind(item).map(|kind| kind.size)
    }
}
