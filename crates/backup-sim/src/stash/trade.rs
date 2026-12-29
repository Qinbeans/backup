//! What things are worth, and buying and selling them. What anything costs is in its kind.

use std::collections::BTreeMap;

use super::{Catalogue, Grid, Id, Item, Kind, Packed, Place, Rounds, Stash};

/// Why nothing was bought or sold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Denied {
    /// It costs more than there is.
    NotEnough,
    /// There is no room for it in the stash.
    NoRoom,
    /// There is no such thing, or it does not lie in the stash.
    Unknown,
    /// There are still things in it, which nobody means to sell with it.
    NotEmpty,
}

/// So many percent of a value, rounded up: what a trader asks for it.
pub fn asked(value: u32, percent: u16) -> u32 {
    let share = (u64::from(value) * u64::from(percent)).div_ceil(100);
    u32::try_from(share).unwrap_or(u32::MAX)
}

/// The same rounded down: what a trader pays.
pub fn paid(value: u32, percent: u16) -> u32 {
    let share = u64::from(value) * u64::from(percent) / 100;
    u32::try_from(share).unwrap_or(u32::MAX)
}

impl Catalogue {
    /// What a thing is worth by itself, with the rounds in it and nothing on it.
    pub fn value(&self, item: &Item) -> u32 {
        let Some(kind) = self.kind(item) else {
            return 0;
        };
        // Rounds are worth their part of what a full tile of them costs.
        let share = |price: u32, count: u16, most: u16| {
            let all = u64::from(price) * u64::from(count) / u64::from(most.max(1));
            u32::try_from(all).unwrap_or(u32::MAX)
        };
        match &kind.rounds {
            Some(Rounds::Loose { most }) => share(kind.price, item.count, *most),
            None if kind.lasts.is_some() => {
                // What is used up is worth nothing.
                share(kind.price, item.count, kind.lasts.unwrap_or(1))
            }
            _ => {
                let worth = |(loose, count): (&Kind, u16)| {
                    let most = loose.rounds.as_ref().map_or(1, Rounds::most);
                    share(loose.price, count, most)
                };
                let inside = self.loose_in(item).map(worth);
                inside.fold(kind.price, u32::saturating_add)
            }
        }
    }

    /// What a new one is worth, with these parts on it.
    pub fn value_new<'a>(&self, kind: &str, parts: impl IntoIterator<Item = &'a str>) -> u32 {
        let parts = parts
            .into_iter()
            .map(|part| self.value(&self.new_item(part)));
        parts.fold(self.value(&self.new_item(kind)), u32::saturating_add)
    }
}

impl Stash {
    /// What a thing is worth, with everything that is on it.
    pub fn value(&self, id: Id, catalogue: &Catalogue) -> u32 {
        let own = self.get(id).map_or(0, |p| catalogue.value(&p.item));
        let on = self.fitted(id).map(|(_, on, _)| self.value(on, catalogue));
        on.fold(own, u32::saturating_add)
    }

    /// What lies in the stash, with things that are the same put together: one of each, and
    /// how many there are. Things that are worth different amounts are not the same.
    pub fn alike(&self, catalogue: &Catalogue) -> Vec<(Id, u16)> {
        let mut all = BTreeMap::<_, (Id, u16)>::new();
        for (id, Packed { item, place }) in self.things() {
            if !matches!(place, Place::Tiles { grid, .. } if *grid == Grid::Stash) {
                continue;
            }
            let fitted = self.fitted(id);
            let mut on: Vec<_> = fitted
                .map(|(at, _, p)| (at, p.item.kind.as_str(), p.item.count, &p.item.layers))
                .collect();
            on.sort_unstable();
            // Empty, it is the same magazine whatever was in it.
            let kind = catalogue.kind(item).and_then(|kind| kind.rounds.as_ref());
            let kind = match kind {
                Some(Rounds::Magazine { family, .. }) if item.count == 0 => family,
                _ => &item.kind,
            };
            // A bag with things in it is like no other.
            let full = self.holds_any(id).then_some(id);
            let of = (kind.as_str(), item.count, &item.layers, &item.chamber, on);
            let same = all.entry((of, full));
            same.or_insert((id, 0)).1 += 1;
        }
        all.into_values().collect()
    }

    /// Buy a new one for `asks` percent of its value, with these parts on it: the names of the
    /// places, and the kinds there. It goes into the stash, and loose rounds onto others that
    /// have room first. Returns what it cost. If it is refused, nothing changes.
    pub fn buy(
        &mut self,
        money: &mut u32,
        kind: &str,
        parts: &[(&str, &str)],
        asks: u16,
        catalogue: &Catalogue,
    ) -> Result<u32, Denied> {
        let item = catalogue.new_item(kind);
        catalogue.kind(&item).ok_or(Denied::Unknown)?;
        let value = catalogue.value_new(kind, parts.iter().map(|&(_, part)| part));
        let price = asked(value, asks);
        let left = money.checked_sub(price).ok_or(Denied::NotEnough)?;
        let mut after = self.clone();
        after.take_in(item, parts, catalogue)?;
        (*self, *money) = (after, left);
        Ok(price)
    }

    /// Sell what lies in the stash, with all that is on it, for `pays` percent of its value. A bag
    /// has to be empty.
    /// Returns what was paid.
    pub fn sell(
        &mut self,
        money: &mut u32,
        id: Id,
        pays: u16,
        catalogue: &Catalogue,
    ) -> Result<u32, Denied> {
        let place = self.get(id).ok_or(Denied::Unknown)?.place;
        if !matches!(place, Place::Tiles { grid, .. } if grid == Grid::Stash) {
            return Err(Denied::Unknown);
        }
        if self.holds_any(id) {
            return Err(Denied::NotEmpty);
        }
        let price = paid(self.value(id, catalogue), pays);
        self.throw_away(id, catalogue)
            .map_err(|_| Denied::Unknown)?;
        *money = money.saturating_add(price);
        Ok(price)
    }

    /// Put something new into the stash. It may stop halfway.
    fn take_in(
        &mut self,
        mut item: Item,
        parts: &[(&str, &str)],
        catalogue: &Catalogue,
    ) -> Result<(), Denied> {
        let kind = catalogue.kind(&item).ok_or(Denied::Unknown)?;
        if let Some(Rounds::Loose { most }) = kind.rounds {
            for other in self.things.values_mut() {
                let lies = matches!(other.place, Place::Tiles { grid, .. } if grid == Grid::Stash);
                if lies && other.item.kind == item.kind {
                    let many = most.saturating_sub(other.item.count).min(item.count);
                    other.item.count += many;
                    item.count -= many;
                }
            }
            if item.count == 0 {
                return Ok(());
            }
        }
        let id = self.add_anywhere(&item, Grid::Stash, catalogue);
        let id = id.map_err(|_| Denied::NoRoom)?;
        let mut new = Vec::new();
        for &(name, part) in parts {
            let at = kind.mounts.iter().position(|mount| mount.name == name);
            new.push((at.ok_or(Denied::Unknown)? as u8, catalogue.new_item(part)));
        }
        self.fit_all(id, new, catalogue)
            .map_err(|_| Denied::Unknown)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::super::packing::tests::{at, catalogue, item, tiles};
    use super::super::{Size, Slot};
    use super::*;

    fn some(kind: &str, count: u16) -> Item {
        Item {
            count,
            ..item(kind)
        }
    }

    #[test]
    fn a_thing_is_worth_itself_its_rounds_and_what_is_on_it() {
        let all = catalogue();
        assert_eq!(all.value(&item("magazine")), 10 + 5 * 80 / 8);
        assert_eq!(all.value(&some("magazine", 0)), 10);
        assert_eq!(all.value(&some("ball", 3)), 30);
        let mut stash = Stash::new(Size::new(8, 8));
        let gun = stash.add(item("gun"), at(0, 0), &all).unwrap();
        let dot = stash.add(item("dot"), at(4, 0), &all).unwrap();
        stash.fit(dot, gun, &all).unwrap();
        assert_eq!(stash.value(gun, &all), 800 + 100);
        assert_eq!(all.value_new("gun", ["dot"]), 900);
        assert_eq!((asked(15, 110), paid(15, 30)), (17, 4));
    }

    #[test]
    fn to_the_last_credit_and_nothing_changes_when_it_is_refused() {
        let all = catalogue();
        let mut stash = Stash::new(Size::new(4, 2));
        let mut money = 799;
        let before = stash.clone();
        let refused = stash.buy(&mut money, "gun", &[], 100, &all);
        assert_eq!(refused, Err(Denied::NotEnough));
        assert_eq!((money, &stash), (799, &before));
        money = 900;
        let parts = [("sight", "dot")];
        assert_eq!(stash.buy(&mut money, "gun", &parts, 100, &all), Ok(900));
        assert_eq!((money, stash.things().count()), (0, 2));
        money = 5000;
        let before = stash.clone();
        let refused = stash.buy(&mut money, "dot", &[], 100, &all);
        assert_eq!(refused, Err(Denied::NoRoom));
        let refused = stash.buy(&mut money, "nothing", &[], 100, &all);
        assert_eq!(refused, Err(Denied::Unknown));
        assert_eq!((money, &stash), (5000, &before));
    }

    #[test]
    fn loose_rounds_join_others_first_and_all_of_them_or_none() {
        let all = catalogue();
        let mut stash = Stash::new(Size::new(2, 1));
        let first = stash.add(some("ball", 5), at(0, 0), &all).unwrap();
        let mut money = 1000;
        assert_eq!(stash.buy(&mut money, "ball", &[], 100, &all), Ok(80));
        let counts = |stash: &Stash| {
            stash
                .things()
                .map(|(_, p)| p.item.count)
                .collect::<Vec<_>>()
        };
        assert_eq!(counts(&stash), [8, 5]);
        // Three would still go on the second tile, but not all eight.
        let before = stash.clone();
        let refused = stash.buy(&mut money, "ball", &[], 100, &all);
        assert_eq!(refused, Err(Denied::NoRoom));
        assert_eq!((money, &stash), (920, &before));
        stash.use_rounds("ball", &[Grid::Stash], 8);
        assert!(stash.get(first).is_some());
    }

    #[test]
    fn only_what_lies_in_the_stash_is_sold() {
        let all = catalogue();
        let mut stash = Stash::new(Size::new(10, 10));
        let worn = Place::Worn(Slot::FirstWeapon);
        let gun = stash.add(item("gun"), worn, &all).unwrap();
        let bag = Place::Worn(Slot::Backpack);
        stash.add(item("bag"), bag, &all).unwrap();
        let inside = tiles(Grid::Backpack, 0, 0, false);
        let packed = stash.add(item("dot"), inside, &all).unwrap();
        let spare = stash.add(item("gun"), at(0, 0), &all).unwrap();
        let dot = stash.add(item("dot"), at(5, 0), &all).unwrap();
        stash.fit(dot, spare, &all).unwrap();
        for x in 0..3 {
            stash.add(item("magazine"), at(x, 4), &all).unwrap();
        }
        stash.add(some("magazine", 1), at(3, 4), &all).unwrap();
        let alike = stash.alike(&all);
        let shown: Vec<_> = alike
            .iter()
            .map(|&(id, many)| (stash.get(id).unwrap().item.clone(), many))
            .collect();
        let magazines = [(some("magazine", 1), 1), (item("magazine"), 3)];
        assert_eq!(shown[1..], magazines);
        assert_eq!(shown[0], (item("gun"), 1));

        let mut money = 0;
        for id in [gun, packed, dot, 99] {
            let refused = stash.sell(&mut money, id, 50, &all);
            assert_eq!(refused, Err(Denied::Unknown), "{id}");
        }
        assert_eq!(stash.sell(&mut money, spare, 50, &all), Ok(450));
        assert!(stash.get(dot).is_none(), "with what was on it");
        assert_eq!(money, 450);
    }
}
