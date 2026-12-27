//! Putting things on others, such as a sight on a gun, and taking them off.

use super::{Catalogue, Grid, Id, Packed, Place, Refusal, Size, Stash};

impl Stash {
    /// What is fitted to a thing, each with the number of its mount.
    pub fn fitted(&self, to: Id) -> impl Iterator<Item = (u8, Id, &Packed)> {
        self.things()
            .filter_map(move |(id, packed)| match packed.place {
                Place::Fitted { to: on, at } if on == to => Some((at, id, packed)),
                _ => None,
            })
    }

    /// The mount of a thing that another goes on: a free one, if there is any.
    pub fn mount(&self, id: Id, to: Id, catalogue: &Catalogue) -> Result<Place, Refusal> {
        let kind = |id| Some(&self.get(id)?.item);
        let item = kind(id).ok_or(Refusal::Unknown)?;
        let host = kind(to).and_then(|item| catalogue.kind(item));
        let mounts = &host.ok_or(Refusal::Unknown)?.mounts;
        let takes = (0..)
            .zip(mounts)
            .filter(|(_, mount)| mount.takes.contains(&item.kind));
        let mut takes = takes.map(|(at, _)| Place::Fitted { to, at });
        let is_free = |place: &Place| self.check(id, *place, catalogue).is_ok();
        let first = takes.clone().next().ok_or(Refusal::DoesNotFit)?;
        Ok(takes.find(is_free).unwrap_or(first))
    }

    /// Fit something to another thing. What was there before goes where this one was, or
    /// else wherever there is room.
    pub fn fit(&mut self, id: Id, to: Id, catalogue: &Catalogue) -> Result<(), Refusal> {
        let place = self.mount(id, to, catalogue)?;
        self.fit_at(id, place, catalogue)
    }

    /// The same for one of its mounts.
    pub fn fit_at(&mut self, id: Id, place: Place, catalogue: &Catalogue) -> Result<(), Refusal> {
        let taken = self.check(id, place, catalogue);
        if taken != Err(Refusal::Taken) {
            return taken.and_then(|()| self.put(id, place, catalogue));
        }
        let mut others = self.things().filter(|(_, packed)| packed.place == place);
        let (old, _) = others.next().ok_or(Refusal::Unknown)?;
        drop(others);
        let from = self.get(id).ok_or(Refusal::Unknown)?.place;
        let mut after = self.clone();
        // For a moment both are there.
        after.things.get_mut(&id).ok_or(Refusal::Unknown)?.place = place;
        let room = after.room_for(old, from, catalogue);
        after.put(old, room.ok_or(Refusal::NoRoom)?, catalogue)?;
        *self = after;
        Ok(())
    }

    /// Somewhere that a thing fits: right there, or else in the same grid, or at home.
    fn room_for(&self, id: Id, near: Place, catalogue: &Catalogue) -> Option<Place> {
        let (first, turned) = match near {
            Place::Tiles { grid, turned, .. } => (grid, turned),
            Place::Worn(_) | Place::Fitted { .. } => (Grid::Stash, false),
        };
        let anywhere = [first, Grid::Stash].into_iter().flat_map(|grid| {
            let Size { wide, high } = self.room(grid, catalogue);
            let tiles = (0..high).flat_map(move |y| (0..wide).map(move |x| (x, y)));
            tiles.flat_map(move |(x, y)| {
                [turned, !turned].map(|turned| Place::Tiles { grid, x, y, turned })
            })
        });
        std::iter::once(near)
            .chain(anywhere)
            .find(|place| self.check(id, *place, catalogue).is_ok())
    }
}

#[cfg(test)]
mod tests {
    use super::super::Slot;
    use super::super::packing::tests::{at, catalogue, item, tiles};
    use super::*;

    #[test]
    fn a_fitted_thing_takes_no_tiles_and_moves_with_its_gun() {
        let all = catalogue();
        let mut stash = Stash::new(Size::new(6, 5));
        let gun = stash.add(item("gun"), at(0, 0), &all).unwrap();
        let dot = stash.add(item("dot"), at(4, 0), &all).unwrap();
        assert!(all.is_fitted(&item("dot")) && !all.is_fitted(&item("gun")));
        assert_eq!(stash.fit(dot, gun, &all), Ok(()));
        assert_eq!(
            stash.get(dot).unwrap().place,
            Place::Fitted { to: gun, at: 0 }
        );
        // Where it was is free again, and the gun can be moved and worn.
        assert_eq!(stash.check(gun, at(2, 0), &all), Ok(()));
        stash
            .put(gun, Place::Worn(Slot::FirstWeapon), &all)
            .unwrap();
        assert!(stash.fitted(gun).map(|(at, id, _)| (at, id)).eq([(0, dot)]));
        // It comes off again, wherever there is room.
        assert_eq!(stash.put(dot, at(5, 4), &all), Ok(()));
        assert_eq!(stash.fitted(gun).count(), 0);
    }

    #[test]
    fn only_what_is_made_for_it_fits() {
        let all = catalogue();
        let mut stash = Stash::new(Size::new(8, 8));
        let gun = stash.add(item("other gun"), at(0, 0), &all).unwrap();
        let irons = stash.add(item("irons"), at(0, 2), &all).unwrap();
        let bag = stash.add(item("bag"), at(0, 4), &all).unwrap();
        assert_eq!(stash.fit(irons, gun, &all), Err(Refusal::DoesNotFit));
        assert_eq!(stash.fit(gun, gun, &all), Err(Refusal::DoesNotFit));
        assert_eq!(stash.fit(irons, bag, &all), Err(Refusal::DoesNotFit));
        assert_eq!(stash.fit(irons, 99, &all), Err(Refusal::Unknown));
        assert_eq!(stash.get(irons).unwrap().place, at(0, 2));
    }

    #[test]
    fn a_new_sight_takes_the_place_of_the_old_one() {
        let all = catalogue();
        let mut stash = Stash::new(Size::new(4, 4));
        let gun = stash.add(item("gun"), at(0, 0), &all).unwrap();
        let irons = stash.add(item("irons"), at(0, 2), &all).unwrap();
        stash.fit(irons, gun, &all).unwrap();
        // The irons are longer, so they do not fit where the dot was, but beside it.
        let dot = stash.add(item("dot"), at(3, 3), &all).unwrap();
        assert_eq!(stash.fit(dot, gun, &all), Ok(()));
        assert_eq!(stash.get(irons).unwrap().place, at(0, 2));
        assert!(stash.fitted(gun).map(|(_, id, _)| id).eq([dot]));
        // With no room for the one that comes off, nothing changes.
        for x in 0..4 {
            let magazine = stash.add(item("magazine"), at(x, 2), &all);
            if x < 2 {
                assert_eq!(magazine, Err(Refusal::Taken));
                stash.add(item("dot"), at(x, 3), &all).unwrap();
            }
        }
        let mut full = stash.clone();
        full.put(irons, tiles(Grid::Stash, 0, 2, false), &all)
            .unwrap();
        let other = full.fitted(gun).next().unwrap().1;
        assert_eq!(full.fit(irons, gun, &all), Ok(()), "they change places");
        assert_eq!(full.get(other).unwrap().place, at(0, 2));
        // Now only one tile is free, which is too small for the irons.
        full.add(item("dot"), at(1, 2), &all).unwrap();
        let before = full.clone();
        assert_eq!(full.fit(other, gun, &all), Err(Refusal::NoRoom));
        assert_eq!(full, before);
    }
}
