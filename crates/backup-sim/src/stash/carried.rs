use super::{Catalogue, Grid, Id, Packed, Place, Stash};

impl Place {
    /// Whether what is there goes wherever its owner goes. What is fitted to something does
    /// if that does. A bag that is not worn stays, with all that is in it.
    pub fn goes_along(self) -> bool {
        match self {
            Self::Worn(_) => true,
            Self::Tiles { grid, .. } => Grid::WORN.contains(&grid),
            Self::Fitted { .. } => false,
        }
    }

    /// Whether what lies there can be loaded and used up in a raid: in the backpack or a pocket.
    pub fn is_at_hand(self) -> bool {
        matches!(self, Self::Tiles { grid, .. } if Grid::CARRIED.contains(&grid))
    }
}

impl Stash {
    /// What its owner has with them: everything worn, in the backpack and in pockets, and what is on it.
    pub fn carried(&self) -> impl Iterator<Item = (Id, &Packed)> {
        self.things().filter(|(_, packed)| match packed.place {
            Place::Fitted { to, .. } => self.get(to).is_some_and(|host| host.place.goes_along()),
            place => place.goes_along(),
        })
    }

    /// What all that weighs, in grams.
    pub fn grams(&self, catalogue: &Catalogue) -> u32 {
        self.carried().map(|(_, p)| catalogue.grams(&p.item)).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::super::packing::tests::{at, catalogue, item, tiles};
    use super::*;
    use crate::stash::{Size, Slot};

    #[test]
    fn only_what_is_worn_and_packed_weighs_something() {
        let catalogue = catalogue();
        let mut stash = Stash::new(Size::new(10, 10));
        let gun = stash.add(item("gun"), at(0, 0), &catalogue).unwrap();
        let sight = stash.add(item("irons"), at(0, 5), &catalogue).unwrap();
        stash.fit(sight, gun, &catalogue).unwrap();
        assert_eq!(stash.grams(&catalogue), 0, "it lies at home");
        let worn = Place::Worn(Slot::FirstWeapon);
        stash.put(gun, worn, &catalogue).unwrap();
        assert_eq!(stash.grams(&catalogue), 1000, "with what is on it");
        let bag = Place::Worn(Slot::Backpack);
        stash.add(item("bag"), bag, &catalogue).unwrap();
        let inside = tiles(Grid::Backpack, 0, 0, false);
        stash.add(item("magazine"), inside, &catalogue).unwrap();
        assert_eq!(stash.grams(&catalogue), 2100);
        assert_eq!(stash.carried().count(), 4);
    }
}
