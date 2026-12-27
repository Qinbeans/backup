use super::Id;

/// Where tiles are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grid {
    /// The locker at home, where things are safe.
    Stash,
    /// In the backpack that is worn. Without one there is no room in it.
    Backpack,
}

/// What a thing can be worn as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Worn {
    Weapon,
    Helmet,
    Vest,
    Backpack,
    Container,
}

/// The places for worn things, which are not tiles: one thing each, of any size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    FirstWeapon,
    SecondWeapon,
    Helmet,
    Vest,
    Backpack,
    Container,
}

impl Slot {
    pub const ALL: [Self; 6] = [
        Self::FirstWeapon,
        Self::SecondWeapon,
        Self::Helmet,
        Self::Vest,
        Self::Backpack,
        Self::Container,
    ];

    pub fn takes(self) -> Worn {
        match self {
            Self::FirstWeapon | Self::SecondWeapon => Worn::Weapon,
            Self::Helmet => Worn::Helmet,
            Self::Vest => Worn::Vest,
            Self::Backpack => Worn::Backpack,
            Self::Container => Worn::Container,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Tiles {
        grid: Grid,
        /// The top left tile it covers.
        x: u8,
        y: u8,
        /// Whether it lies on its side.
        turned: bool,
    },
    Worn(Slot),
    /// On another thing, which it moves with. It takes no tiles there.
    Fitted {
        to: Id,
        /// The number of the mount.
        at: u8,
    },
}
