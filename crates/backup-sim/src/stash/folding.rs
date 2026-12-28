//! Stocks that fold, which changes how many tiles their gun takes.

use super::{Catalogue, Id, Place, Refusal, Stash};

impl Stash {
    /// Whether there is a stock on it that folds.
    pub fn can_flip(&self, id: Id, catalogue: &Catalogue) -> bool {
        let folds = |(.., on): (_, _, &super::Packed)| {
            catalogue.kind(&on.item).is_some_and(|kind| kind.folds)
        };
        self.fitted(id).any(folds)
    }

    /// Whether its stock takes more room now than it would the other way.
    pub fn is_open(&self, id: Id, catalogue: &Catalogue) -> bool {
        let Some(packed) = self.get(id) else {
            return false;
        };
        let mut other = packed.item.clone();
        other.flip(!packed.item.is_flipped());
        let [now, other] = [&packed.item, &other].map(|item| catalogue.size(item));
        now.zip(other).is_some_and(|(a, b)| a.wide > b.wide)
    }

    /// Fold the stock of a gun, or open it. That takes room, which has to be right there or
    /// behind it.
    pub fn flip(&mut self, id: Id, catalogue: &Catalogue) -> Result<(), Refusal> {
        if !self.can_flip(id, catalogue) {
            return Err(Refusal::DoesNotFold);
        }
        let flipped = self.get(id).ok_or(Refusal::Unknown)?.item.is_flipped();
        self.set_stock(id, !flipped, catalogue)
    }

    /// A stock that was at `before` is not there any more, or will not be. Its gun is as it
    /// comes then.
    pub(super) fn without_stock(
        &mut self,
        stock: Id,
        before: Place,
        catalogue: &Catalogue,
    ) -> Result<(), Refusal> {
        let Place::Fitted { to, .. } = before else {
            return Ok(());
        };
        let folds = |id| Some(catalogue.kind(&self.get(id)?.item)?.folds);
        let is_flipped = self.get(to).is_some_and(|gun| gun.item.is_flipped());
        if !is_flipped || folds(stock) != Some(true) {
            return Ok(());
        }
        self.set_stock(to, false, catalogue)
    }

    fn set_stock(&mut self, id: Id, flipped: bool, catalogue: &Catalogue) -> Result<(), Refusal> {
        let packed = self.get(id).ok_or(Refusal::Unknown)?;
        let mut item = packed.item.clone();
        let before = catalogue.size(&item).ok_or(Refusal::Unknown)?;
        item.flip(flipped);
        let after = catalogue.size(&item).ok_or(Refusal::Unknown)?;
        let more = after.wide.saturating_sub(before.wide);
        let back = |by: u8| match packed.place {
            Place::Tiles { grid, x, y, turned } => {
                let (x, y) = match turned {
                    true => (x, y.checked_sub(by)?),
                    false => (x.checked_sub(by)?, y),
                };
                Some(Place::Tiles { grid, x, y, turned })
            }
            place => (by == 0).then_some(place),
        };
        let mut places = (0..=more).filter_map(back);
        let place = places.find(|place| self.fits(&item, Some(id), *place, catalogue).is_ok());
        let place = place.ok_or(Refusal::NoRoom)?;
        if let Some(packed) = self.things.get_mut(&id) {
            (packed.item, packed.place) = (item, place);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::super::packing::tests::{at, of};
    use super::super::{Grid, Kind, Mount, Size, Slot, Worn};
    use super::*;

    fn catalogue() -> Catalogue {
        let stock = Mount {
            name: "stock".into(),
            takes: vec!["folding".into(), "fixed".into()],
            is_needed: false,
            on: None,
        };
        let gun = Kind {
            flipped: Some(Size::new(3, 2)),
            worn: Some(Worn::Weapon),
            ..of(Size::new(4, 2), vec![stock])
        };
        let small = || of(Size::new(1, 1), Vec::new());
        Catalogue::new([
            ("gun".into(), gun),
            (
                "folding".into(),
                Kind {
                    folds: true,
                    ..small()
                },
            ),
            ("fixed".into(), small()),
        ])
    }

    /// A gun at the left with that stock on it.
    fn with(stock: &str, all: &Catalogue) -> (Stash, Id, Id) {
        let mut stash = Stash::new(Size::new(5, 2));
        let gun = stash.add(all.new_item("gun"), at(0, 0), all).unwrap();
        let on = Place::Fitted { to: gun, at: 0 };
        let stock = stash.add(all.new_item(stock), on, all).unwrap();
        (stash, gun, stock)
    }

    #[test]
    fn a_folded_gun_takes_less_room_and_only_opens_where_there_is_some() {
        let all = catalogue();
        let (mut stash, gun, _) = with("folding", &all);
        assert!(stash.is_open(gun, &all));
        assert_eq!(stash.flip(gun, &all), Ok(()));
        assert!(!stash.is_open(gun, &all));
        let small = stash.add(all.new_item("fixed"), at(3, 0), &all).unwrap();
        assert_eq!(stash.flip(gun, &all), Err(Refusal::NoRoom));
        assert_eq!(stash.get(gun).unwrap().place, at(0, 0));
        // Behind it there is room as well.
        stash.put(small, at(4, 0), &all).unwrap();
        stash.put(gun, at(1, 0), &all).unwrap();
        assert_eq!(stash.flip(gun, &all), Ok(()));
        assert_eq!(stash.get(gun).unwrap().place, at(0, 0));
        // Worn, it always has room.
        stash
            .put(gun, Place::Worn(Slot::FirstWeapon), &all)
            .unwrap();
        for _ in 0..3 {
            assert_eq!(stash.flip(gun, &all), Ok(()));
        }
        assert_eq!(stash.put(gun, at(1, 0), &all), Ok(()));
        assert_eq!(stash.in_grid(Grid::Stash).count(), 2);
    }

    #[test]
    fn a_gun_does_not_stay_folded_without_its_stock() {
        let all = catalogue();
        let (mut stash, gun, stock) = with("folding", &all);
        stash.flip(gun, &all).unwrap();
        let small = stash.add(all.new_item("fixed"), at(3, 0), &all).unwrap();
        // It would be longer than there is room for.
        let before = stash.clone();
        assert_eq!(stash.put(stock, at(4, 0), &all), Err(Refusal::NoRoom));
        assert_eq!(stash.throw_away(stock, &all), Err(Refusal::NoRoom));
        assert_eq!(stash, before);
        // Another stock that does not fold is no way around that.
        assert_eq!(stash.fit(small, gun, &all), Ok(()));
        assert!(!stash.get(gun).unwrap().item.is_flipped());
        assert_eq!(stash.flip(gun, &all), Err(Refusal::DoesNotFold));
        assert_eq!(stash.get(stock).unwrap().place, at(4, 0));
    }
}
