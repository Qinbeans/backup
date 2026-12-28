//! Putting things on others, such as a sight on a gun, and taking them off.

use super::{Catalogue, Grid, Id, Mount, Packed, Place, Refusal, Size, Stash};

impl Stash {
    /// What is fitted to a thing, each with the number of its mount.
    pub fn fitted(&self, to: Id) -> impl Iterator<Item = (u8, Id, &Packed)> {
        self.things()
            .filter_map(move |(id, packed)| match packed.place {
                Place::Fitted { to: on, at } if on == to => Some((at, id, packed)),
                _ => None,
            })
    }

    /// The names of the places on a thing that have nothing there, and without which it is of no
    /// use.
    pub fn lacks<'a>(&'a self, id: Id, catalogue: &'a Catalogue) -> impl Iterator<Item = &'a str> {
        let mounts = (0..).zip(self.mounts(id, catalogue));
        let empty = mounts.filter(move |&(at, mount): &(u8, &Mount)| {
            mount.is_needed && self.fitted(id).all(|(taken, ..)| taken != at)
        });
        empty.map(|(_, mount)| mount.name.as_str())
    }

    /// Whether everything on a thing would still be on something, if this one went there.
    pub(super) fn fits_together(
        &self,
        id: Id,
        place: Place,
        catalogue: &Catalogue,
    ) -> Result<(), Refusal> {
        if let Place::Fitted { to, at } = place
            && let mounts = self.mounts(to, catalogue)
            && let Some(mount) = mounts.get(usize::from(at))
            && !self.holds_up(to, mount, Some(id), catalogue)
        {
            return Err(Refusal::NothingToBeOn);
        }
        self.keeps_together(id, catalogue)
    }

    /// Whether nothing would be left on nothing, if this were gone from where it is.
    pub(super) fn keeps_together(&self, id: Id, catalogue: &Catalogue) -> Result<(), Refusal> {
        let Some(Place::Fitted { to, at }) = self.get(id).map(|packed| packed.place) else {
            return Ok(());
        };
        let mounts = self.mounts(to, catalogue);
        let Some(own) = mounts.get(usize::from(at)) else {
            return Ok(());
        };
        let mut on_it = mounts.iter().filter(|m| m.on.as_ref() == Some(&own.name));
        let is_lost = |mount: &Mount| {
            let is_used = self.at(to, &mount.name, Some(id), catalogue).is_some();
            is_used && !self.holds_up(to, mount, Some(id), catalogue)
        };
        if on_it.any(is_lost) {
            return Err(Refusal::HoldsOther);
        }
        self.suits_without(id, to, catalogue)
    }

    fn mounts<'a>(&self, id: Id, catalogue: &'a Catalogue) -> &'a [Mount] {
        let kind = self.get(id).and_then(|packed| catalogue.kind(&packed.item));
        kind.map_or(&[], |kind| &kind.mounts)
    }

    /// What is at the place of that name, but for `beside`.
    fn at(&self, to: Id, name: &str, beside: Option<Id>, catalogue: &Catalogue) -> Option<&Packed> {
        let mounts = self.mounts(to, catalogue);
        let mut others = self
            .fitted(to)
            .filter(|&(_, other, _)| Some(other) != beside);
        let other = others.find(|(at, ..)| {
            let mount = mounts.get(usize::from(*at));
            mount.is_some_and(|mount| mount.name == name)
        });
        other.map(|(_, _, packed)| packed)
    }

    /// Whether a place on a thing is there: what it is on has to be there, and to have it.
    pub(super) fn holds_up(
        &self,
        to: Id,
        mount: &Mount,
        beside: Option<Id>,
        catalogue: &Catalogue,
    ) -> bool {
        let Some(on) = &mount.on else { return true };
        let below = self.at(to, on, beside, catalogue);
        below.is_some_and(|packed| {
            mount.only_on.is_empty() || mount.only_on.contains(&packed.item.kind)
        })
    }

    /// The same for the place with this number.
    pub fn has_place(&self, on: Id, at: u8, catalogue: &Catalogue) -> bool {
        let mount = self.mounts(on, catalogue).get(usize::from(at));
        mount.is_some_and(|mount| self.holds_up(on, mount, None, catalogue))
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
        after.keeps_together(old, catalogue)?;
        after.without_stock(old, place, catalogue)?;
        let room = after.room_for(old, from, catalogue);
        after.put(old, room.ok_or(Refusal::NoRoom)?, catalogue)?;
        if let Place::Fitted { to, .. } = place {
            after.settle(to, catalogue)?;
        }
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

    /// A gun with a barrel that it needs, and a can on that.
    #[test]
    fn what_is_on_a_part_keeps_it_there() {
        use super::super::packing::tests::of;
        let place = |name: &str, takes: &[&str], is_needed, on: Option<&str>| Mount {
            name: name.into(),
            takes: takes.iter().map(|&kind| kind.into()).collect(),
            is_needed,
            on: on.map(Into::into),
            only_on: Vec::new(),
        };
        let small = || of(Size::new(1, 1), Vec::new());
        let places = vec![
            place("barrel", &["short", "long"], true, None),
            place("muzzle", &["can"], false, Some("barrel")),
        ];
        let all = Catalogue::new([
            ("gun".into(), of(Size::new(4, 2), places)),
            ("short".into(), small()),
            ("long".into(), small()),
            ("can".into(), small()),
        ]);
        let mut stash = Stash::new(Size::new(4, 4));
        let mut add = |kind: &str, place| stash.add(all.new_item(kind), place, &all).unwrap();
        let gun = add("gun", at(0, 0));
        let short = add("short", Place::Fitted { to: gun, at: 0 });
        let [long, can] = [("long", 0), ("can", 1)].map(|(kind, x)| add(kind, at(x, 2)));
        assert_eq!(stash.lacks(gun, &all).count(), 0);
        stash.fit(can, gun, &all).unwrap();
        assert_eq!(stash.put(short, at(3, 3), &all), Err(Refusal::HoldsOther));
        // Another barrel can take its place, and then holds the can.
        assert_eq!(stash.fit(long, gun, &all), Ok(()));
        assert_eq!(stash.get(short).unwrap().place, at(0, 2));
        assert_eq!(stash.put(long, at(3, 3), &all), Err(Refusal::HoldsOther));
        assert_eq!(stash.throw_away(long, &all), Err(Refusal::HoldsOther));
        // In the right order it all comes off.
        stash.put(can, at(1, 2), &all).unwrap();
        stash.put(long, at(3, 3), &all).unwrap();
        assert!(stash.lacks(gun, &all).eq(["barrel"]));
        assert_eq!(stash.fit(can, gun, &all), Err(Refusal::NothingToBeOn));
    }

    /// Of two barrels only one has threads for a can.
    #[test]
    fn a_place_can_come_with_one_part_and_not_with_another() {
        use super::super::packing::tests::of;
        let place = |name: &str, takes: &[&str], on: Option<&str>, only_on: &[&str]| Mount {
            name: name.into(),
            takes: takes.iter().map(|&kind| kind.into()).collect(),
            is_needed: false,
            on: on.map(Into::into),
            only_on: only_on.iter().map(|&kind| kind.into()).collect(),
        };
        let small = || of(Size::new(1, 1), Vec::new());
        let places = vec![
            place("barrel", &["plain", "threaded", "other"], None, &[]),
            place("muzzle", &["can"], Some("barrel"), &["threaded", "other"]),
        ];
        let all = Catalogue::new([
            ("gun".into(), of(Size::new(4, 1), places)),
            ("plain".into(), small()),
            ("threaded".into(), small()),
            ("other".into(), small()),
            ("can".into(), small()),
        ]);
        let mut stash = Stash::new(Size::new(4, 4));
        let mut add = |kind: &str, place| stash.add(all.new_item(kind), place, &all).unwrap();
        let gun = add("gun", at(0, 0));
        let plain = add("plain", Place::Fitted { to: gun, at: 0 });
        let threaded = add("threaded", at(0, 1));
        let other = add("other", at(1, 1));
        let can = add("can", at(2, 1));
        let has = |stash: &Stash| [0, 1].map(|at| stash.has_place(gun, at, &all));
        assert_eq!(has(&stash), [true, false]);
        assert_eq!(stash.fit(can, gun, &all), Err(Refusal::NothingToBeOn));
        stash.fit(threaded, gun, &all).unwrap();
        assert_eq!(has(&stash), [true, true]);
        stash.fit(can, gun, &all).unwrap();
        // One that holds it as well can take its place, and one that does not cannot.
        let before = stash.clone();
        assert_eq!(stash.fit(plain, gun, &all), Err(Refusal::HoldsOther));
        assert_eq!(
            stash.put(threaded, at(3, 3), &all),
            Err(Refusal::HoldsOther)
        );
        assert_eq!(stash, before);
        assert_eq!(stash.fit(other, gun, &all), Ok(()));
        stash.put(can, at(2, 2), &all).unwrap();
        assert_eq!(stash.fit(plain, gun, &all), Ok(()));
        assert_eq!(has(&stash), [true, false]);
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
