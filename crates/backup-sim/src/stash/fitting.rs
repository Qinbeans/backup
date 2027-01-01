//! Putting things on others, such as a sight on a gun, and taking them off.

use super::{Catalogue, Id, Mount, Packed, Place, Refusal, Stash};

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

    fn mounts<'a>(&self, id: Id, catalogue: &'a Catalogue) -> &'a [Mount] {
        let kind = self.get(id).and_then(|packed| catalogue.kind(&packed.item));
        kind.map_or(&[], |kind| &kind.mounts)
    }

    /// The mount of a thing that another goes on: a free one, if there is any.
    pub fn mount(&self, id: Id, to: Id, catalogue: &Catalogue) -> Result<Place, Refusal> {
        let kind = |id| Some(&self.get(id)?.item);
        let item = kind(id).ok_or(Refusal::Unknown)?;
        let host = kind(to).and_then(|item| catalogue.kind(item));
        let mounts = &host.ok_or(Refusal::Unknown)?.mounts;
        let takes = (0..)
            .zip(mounts)
            .filter(|(_, mount)| mount.takes(&item.kind));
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
        if let Some(after) = self.exchanged(id, old, catalogue) {
            *self = after;
            return Ok(());
        }
        let from = self.get(id).ok_or(Refusal::Unknown)?.place;
        let mut after = self.clone();
        let off = after.lift(&self.comes_off(id, place, catalogue)?, catalogue)?;
        // For a moment both are there.
        let new = after.things.get_mut(&id).ok_or(Refusal::Unknown)?;
        (new.place, new.item.slot) = (place, None);
        after.without_stock(id, from, catalogue)?;
        after.without_stock(old, place, catalogue)?;
        let old = after.things.remove(&old).map(|packed| (old, packed));
        let Place::Fitted { to, .. } = place else {
            return Err(Refusal::DoesNotFit);
        };
        after.is_sound(to, catalogue).map_err(|(_, why)| why)?;
        // The one that it takes the place of goes first, right where this one was.
        after.set_down(old.into_iter().collect(), from, catalogue)?;
        after.settle(to, catalogue)?;
        after.set_down(off, from, catalogue)?;
        after.let_out(catalogue)?;
        *self = after;
        Ok(())
    }

    /// Both where the other was, on two guns, if each suits the other gun as well.
    fn exchanged(&self, id: Id, old: Id, catalogue: &Catalogue) -> Option<Self> {
        let [from, place] = [id, old].map(|id| self.get(id).map(|packed| packed.place));
        let (Some(from @ Place::Fitted { to: a, .. }), Some(place @ Place::Fitted { to: b, .. })) =
            (from, place)
        else {
            return None;
        };
        let mut after = self.clone();
        for (one, goes) in [(id, place), (old, from)] {
            let one = after.things.get_mut(&one)?;
            (one.place, one.item.slot) = (goes, None);
        }
        after.without_stock(id, from, catalogue).ok()?;
        after.without_stock(old, place, catalogue).ok()?;
        for gun in [a, b] {
            after.is_sound(gun, catalogue).ok()?;
            after.settle(gun, catalogue).ok()?;
        }
        after.let_out(catalogue).ok()?;
        Some(after)
    }
}

#[cfg(test)]
mod tests {
    use super::super::packing::tests::{at, catalogue, item, tiles};
    use super::super::{Grid, Size, Slot};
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
    fn what_is_on_a_part_comes_off_with_it() {
        use super::super::packing::tests::of;
        let small = || of(Size::new(1, 1), Vec::new());
        let mut barrel = Mount::new("barrel", vec!["short".into(), "long".into()]);
        barrel.is_needed = true;
        let mut muzzle = Mount::new("muzzle", vec!["can".into()]);
        muzzle.terms.needs = vec![barrel.takes.clone()];
        let places = vec![barrel, muzzle];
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
        // Another barrel can take its place, and then holds the can.
        assert_eq!(stash.fit(long, gun, &all), Ok(()));
        assert_eq!(stash.get(short).unwrap().place, at(0, 2));
        assert_eq!(stash.fitted(gun).count(), 2);
        // Without any, the can comes off as well.
        assert_eq!(stash.put(long, at(3, 3), &all), Ok(()));
        assert!(stash.fitted(gun).next().is_none());
        assert!(matches!(stash.get(can).unwrap().place, Place::Tiles { .. }));
        assert!(stash.lacks(gun, &all).eq(["barrel"]));
        assert_eq!(stash.fit(can, gun, &all), Err(Refusal::NothingToBeOn));
    }

    /// Of two barrels only one has threads for a can.
    #[test]
    fn a_place_can_come_with_one_part_and_not_with_another() {
        use super::super::packing::tests::of;
        let small = || of(Size::new(1, 1), Vec::new());
        let barrels = ["plain", "threaded", "other"].map(Into::into);
        let barrel = Mount::new("barrel", barrels.into());
        let mut muzzle = Mount::new("muzzle", vec!["can".into()]);
        muzzle.terms.needs = vec![vec!["threaded".into(), "other".into()]];
        let places = vec![barrel, muzzle];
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
        // One that holds it as well can take its place, and with one that does not it comes off.
        assert_eq!(stash.fit(other, gun, &all), Ok(()));
        assert_eq!(has(&stash), [true, true]);
        assert_eq!(stash.fitted(gun).count(), 2);
        assert_eq!(stash.fit(plain, gun, &all), Ok(()));
        assert_eq!(has(&stash), [true, false]);
        assert!(stash.fitted(gun).map(|(_, id, _)| id).eq([plain]));
        assert_eq!(stash.things().count(), 5);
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
