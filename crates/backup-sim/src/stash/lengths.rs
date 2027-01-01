//! Parts that make their gun longer, which then takes more tiles.

use super::{Catalogue, Id, Item, Place, Refusal, Size, Stash};

impl Stash {
    /// How much room something in here takes, with everything that is on it.
    pub fn size(&self, id: Id, catalogue: &Catalogue) -> Option<Size> {
        self.size_as(&self.get(id)?.item, Some(id), catalogue)
    }

    /// The same if it were like this. Something new, without a number, has nothing on it.
    pub(super) fn size_as(
        &self,
        item: &Item,
        itself: Option<Id>,
        catalogue: &Catalogue,
    ) -> Option<Size> {
        let mut size = catalogue.size(item)?;
        let has_places = catalogue.kind(item).is_some_and(|k| !k.mounts.is_empty());
        if let Some(id) = itself.filter(|_| has_places) {
            size.wide = size.wide.saturating_add(self.longer(id, None, catalogue));
        }
        Some(size)
    }

    /// How many tiles longer a thing is by what is on it, but for `beside`.
    pub(super) fn longer(&self, id: Id, beside: Option<Id>, catalogue: &Catalogue) -> u8 {
        let on = self.fitted(id);
        let on = on.filter(|&(_, on, _)| Some(on) != beside);
        on.fold(0, |all: u8, (_, _, packed)| {
            let kind = catalogue.kind(&packed.item);
            all.saturating_add(kind.map_or(0, |kind| kind.longer))
        })
    }

    /// How much room another thing takes while `beside` is on its way.
    pub(super) fn size_beside(
        &self,
        id: Id,
        beside: Option<Id>,
        catalogue: &Catalogue,
    ) -> Option<Size> {
        let item = &self.get(id)?.item;
        let mut size = catalogue.size(item)?;
        // To look through all things takes long, and only some can have any on them.
        if !catalogue.kind(item)?.mounts.is_empty() {
            size.wide = size.wide.saturating_add(self.longer(id, beside, catalogue));
        }
        Some(size)
    }

    /// Have room for a thing that may be longer now by what is on it: right there, or behind it.
    pub(super) fn settle(&mut self, id: Id, catalogue: &Catalogue) -> Result<(), Refusal> {
        self.seat(id, catalogue)?;
        let packed = self.get(id).ok_or(Refusal::Unknown)?;
        let (item, now) = (packed.item.clone(), packed.place);
        let most = self.longer(id, None, catalogue);
        let place = self.near(&item, id, most, catalogue);
        let place = place.ok_or(Refusal::TooLong)?;
        if let Some(packed) = self.things.get_mut(&id).filter(|_| place != now) {
            packed.place = place;
        }
        Ok(())
    }

    /// Where a thing would have room if it were like this: where it is, or up to so many tiles
    /// further back.
    pub(super) fn near(
        &self,
        item: &Item,
        id: Id,
        most: u8,
        catalogue: &Catalogue,
    ) -> Option<Place> {
        let now = self.get(id)?.place;
        let back = |by: u8| match now {
            Place::Tiles { grid, x, y, turned } => {
                let (x, y) = match turned {
                    true => (x, y.checked_sub(by)?),
                    false => (x.checked_sub(by)?, y),
                };
                Some(Place::Tiles { grid, x, y, turned })
            }
            place => (by == 0).then_some(place),
        };
        let mut places = (0..=most).filter_map(back);
        places.find(|place| self.fits(item, Some(id), *place, catalogue).is_ok())
    }
}

#[cfg(test)]
mod tests {
    use super::super::packing::tests::{at, of};
    use super::super::{Grid, Kind, Mount, Slot, Worn};
    use super::*;
    use crate::utils::rng::Rng;

    /// A gun with a place for a can, one of which makes it longer.
    fn catalogue() -> Catalogue {
        let muzzle = Mount::new("muzzle", vec!["long can".into(), "short can".into()]);
        let gun = Kind {
            worn: Some(Worn::Weapon),
            ..of(Size::new(3, 1), vec![muzzle])
        };
        let can = |longer| Kind {
            longer,
            ..of(Size::new(1, 1), Vec::new())
        };
        Catalogue::new([
            ("gun".into(), gun),
            ("long can".into(), can(1)),
            ("short can".into(), can(0)),
        ])
    }

    #[test]
    fn a_longer_gun_needs_room_right_there_or_behind_it() {
        let all = catalogue();
        let mut stash = Stash::new(Size::new(5, 2));
        let gun = stash.add(all.new_item("gun"), at(1, 0), &all).unwrap();
        let can = stash.add(all.new_item("long can"), at(4, 0), &all).unwrap();
        // The can itself lay in the way, and does not any more.
        assert_eq!(stash.fit(can, gun, &all), Ok(()));
        assert_eq!(stash.size(gun, &all), Some(Size::new(4, 1)));
        assert_eq!(stash.get(gun).unwrap().place, at(1, 0));
        let small = stash.add(all.new_item("short can"), at(4, 0), &all);
        assert_eq!(small, Err(Refusal::Taken));
        // Off again, it leaves the tile that it took.
        stash.put(can, at(4, 0), &all).unwrap();
        stash.put(can, at(4, 1), &all).unwrap();
        assert_eq!(stash.size(gun, &all), Some(Size::new(3, 1)));
        // With something ahead of it, it goes back.
        let other = stash.add(all.new_item("short can"), at(4, 0), &all);
        let other = other.unwrap();
        assert_eq!(stash.fit(can, gun, &all), Ok(()));
        assert_eq!(stash.get(gun).unwrap().place, at(0, 0));
        // They change places: the gun is shorter again, and nothing is lost.
        assert_eq!(stash.fit(other, gun, &all), Ok(()));
        assert_eq!(stash.size(gun, &all), Some(Size::new(3, 1)));
        assert_eq!(stash.things().count(), 3);
        // Between two things there is no room at all, and everything stays.
        stash.put(gun, at(0, 1), &all).unwrap();
        stash.put(can, at(3, 1), &all).unwrap();
        let third = stash.add(all.new_item("short can"), at(4, 1), &all);
        third.unwrap();
        stash.put(can, at(4, 0), &all).unwrap();
        let fourth = stash.add(all.new_item("short can"), at(3, 1), &all);
        fourth.unwrap();
        let before = stash.clone();
        assert_eq!(stash.fit(can, gun, &all), Err(Refusal::TooLong));
        assert_eq!(stash, before);
        let new = Place::Fitted { to: gun, at: 0 };
        stash.put(other, at(0, 0), &all).unwrap();
        let before = stash.clone();
        let added = stash.add(all.new_item("long can"), new, &all);
        assert_eq!(added, Err(Refusal::TooLong));
        assert_eq!(stash.put(can, new, &all), Err(Refusal::TooLong));
        assert_eq!(stash, before);
        // Worn, it always has room.
        let worn = Place::Worn(Slot::FirstWeapon);
        stash.put(gun, worn, &all).unwrap();
        assert_eq!(stash.fit(can, gun, &all), Ok(()));
        // And then it lies down only where there is some.
        assert_eq!(stash.put(gun, at(0, 1), &all), Err(Refusal::Taken));
        stash.lay_down(gun, Grid::Stash, &all).unwrap();
        assert_eq!(stash.get(gun).unwrap().place, at(1, 0));
    }

    #[test]
    fn no_moves_let_a_longer_gun_lie_on_something() {
        let all = catalogue();
        let mut rng = Rng::new(3);
        let mut stash = Stash::new(Size::new(8, 3));
        let mut ids = Vec::new();
        for (kind, x, y) in [
            ("gun", 0, 0),
            ("gun", 4, 0),
            ("long can", 0, 1),
            ("long can", 1, 1),
            ("short can", 2, 1),
            ("short can", 3, 1),
        ] {
            ids.push(stash.add(all.new_item(kind), at(x, y), &all).unwrap());
        }
        let mut longest = 0;
        for _ in 0..4000 {
            let [id, to] = [(); 2].map(|()| ids[rng.below(ids.len() as u32) as usize]);
            let _ = match rng.below(3) {
                0 => stash.fit(id, to, &all),
                _ => {
                    let (x, y) = (rng.below(8) as u8, rng.below(3) as u8);
                    let turned = rng.below(4) == 0;
                    let place = super::super::packing::tests::tiles(Grid::Stash, x, y, turned);
                    stash.put(id, place, &all)
                }
            };
            let mut taken = [[false; 8]; 3];
            for (id, packed) in stash.things() {
                let Place::Tiles { x, y, turned, .. } = packed.place else {
                    continue;
                };
                let size = stash.size(id, &all).unwrap().turned(turned);
                longest = longest.max(size.wide);
                for y in y..y + size.high {
                    for x in x..x + size.wide {
                        let tile = &mut taken[usize::from(y)][usize::from(x)];
                        assert!(!std::mem::replace(tile, true));
                    }
                }
            }
            assert_eq!(stash.things().count(), ids.len());
        }
        assert_eq!(longest, 4);
    }
}
