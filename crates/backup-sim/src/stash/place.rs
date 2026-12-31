use super::Id;

/// Where tiles are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grid {
    /// The locker at home, where things are safe.
    Stash,
    /// In the backpack that is worn. Without one there is no room in it.
    Backpack,
    /// In the pockets of the vest that is worn, if it has any.
    Vest,
    /// In the secured container that is worn, where nothing is ever lost.
    Container,
    /// In the bag or vest with this number, while it lies in front of one and is not worn.
    Inside(Id),
}

impl Grid {
    /// Where things are at hand in a raid. What is in a secured container is not.
    pub const CARRIED: [Self; 2] = [Self::Backpack, Self::Vest];
    /// Those that have their room from something worn.
    pub const WORN: [Self; 3] = [Self::Backpack, Self::Vest, Self::Container];

    /// The place of what gives it its room, if it is worn.
    pub fn given_by(self) -> Option<Slot> {
        match self {
            Self::Stash | Self::Inside(_) => None,
            Self::Backpack => Some(Slot::Backpack),
            Self::Vest => Some(Slot::Vest),
            Self::Container => Some(Slot::Container),
        }
    }
}

/// What a thing can be worn as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Worn {
    Weapon,
    Helmet,
    Vest,
    Backpack,
    Container,
    Gloves,
    Mask,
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
    Gloves,
    Mask,
}

impl Slot {
    /// Saved files know them by their number in here.
    pub const ALL: [Self; 8] = [
        Self::FirstWeapon,
        Self::SecondWeapon,
        Self::Helmet,
        Self::Vest,
        Self::Backpack,
        Self::Container,
        Self::Gloves,
        Self::Mask,
    ];

    pub fn takes(self) -> Worn {
        match self {
            Self::FirstWeapon | Self::SecondWeapon => Worn::Weapon,
            Self::Helmet => Worn::Helmet,
            Self::Vest => Worn::Vest,
            Self::Backpack => Worn::Backpack,
            Self::Container => Worn::Container,
            Self::Gloves => Worn::Gloves,
            Self::Mask => Worn::Mask,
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
