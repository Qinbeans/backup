//! What is in a bag or a vest stays in it, wherever it goes. While it is worn, that is in the
//! backpack or in the pockets of its owner. While it lies somewhere, it is [`Grid::Inside`] of it, on
//! the same tiles.

use std::collections::BTreeSet;

use super::{Catalogue, Grid, Id, Packed, Place, Refusal, Size, Stash, lies_there};

impl Grid {
    /// The grid that has its room from what is worn there.
    fn given_at(place: Place) -> Option<Self> {
        let mut grids = Self::CARRIED.into_iter();
        grids.find(|grid| grid.given_by().map(Place::Worn) == Some(place))
    }
}

impl Stash {
    /// Where the things are that are in this one, if it has room of its own.
    pub fn own_grid(&self, id: Id, catalogue: &Catalogue) -> Option<Grid> {
        let packed = self.get(id)?;
        catalogue.kind(&packed.item)?.holds?;
        Some(Grid::given_at(packed.place).unwrap_or(Grid::Inside(id)))
    }

    /// The things that are in this one, and not what is on those.
    pub fn held_in(&self, id: Id) -> impl Iterator<Item = (Id, &Packed)> {
        let own = self.get(id).and_then(|packed| Grid::given_at(packed.place));
        let own = own.unwrap_or(Grid::Inside(id));
        let is_in = move |place| matches!(place, Place::Tiles { grid, .. } if grid == own);
        self.things().filter(move |(_, p)| is_in(p.place))
    }

    pub fn holds_any(&self, id: Id) -> bool {
        self.held_in(id).next().is_some()
    }

    /// The tiles in a bag that lies in front of one. Within another it is empty, and closed.
    pub(super) fn room_inside(&self, bag: Id, catalogue: &Catalogue) -> Size {
        let bag = self.get(bag).filter(|packed| lies_there(packed.place));
        let holds = bag.and_then(|bag| catalogue.kind(&bag.item)?.holds);
        holds.unwrap_or_default()
    }

    /// The last thing that something is on or in, or itself, and where that is.
    pub fn outermost(&self, id: Id) -> Option<(Id, Place)> {
        let mut now = id;
        for _ in 0..=self.things.len() {
            match self.under(now)? {
                (
                    _,
                    Place::Tiles {
                        grid: Grid::Inside(bag),
                        ..
                    },
                ) => now = bag,
                there => return Some(there),
            }
        }
        None
    }

    /// The bags in front of one that nobody has looked through yet. What is in them is not told.
    pub fn closed(&self) -> impl Iterator<Item = Id> {
        self.closed.iter().copied()
    }

    pub fn is_closed(&self, bag: Id) -> bool {
        self.closed.contains(&bag)
    }

    /// From now on nobody has looked through this bag, until it is opened or worn.
    pub fn close(&mut self, bag: Id) {
        if self.get(bag).is_some_and(|bag| lies_there(bag.place)) {
            self.closed.insert(bag);
        }
    }

    /// The same for all bags in front of one.
    pub fn close_all(&mut self, catalogue: &Catalogue) {
        let bags = self.things().map(|(id, _)| id);
        let bags = bags.filter(|id| self.room_inside(*id, catalogue).wide > 0);
        for bag in bags.collect::<Vec<_>>() {
            self.close(bag);
        }
    }

    /// Somebody has looked through it.
    pub fn open_up(&mut self, bag: Id) {
        self.closed.remove(&bag);
    }

    /// The bag that something is in, itself or with what it is on, if nobody has looked through that.
    pub fn closed_around(&self, id: Id) -> Option<Id> {
        match self.under(id)?.1 {
            Place::Tiles {
                grid: Grid::Inside(bag),
                ..
            } => Some(bag).filter(|bag| self.is_closed(*bag)),
            _ => None,
        }
    }

    /// Take out of these what does not lie in front of one any more, and is not in anything there:
    /// whoever takes a bag has all that is in it.
    pub fn keep_unknown(&self, unknown: &mut BTreeSet<Id>) {
        unknown.retain(|id| self.outermost(*id).is_some_and(|(_, at)| lies_there(at)));
    }

    /// Whether a bag may go there with what is in it: onto one's back, or in front of one, but never
    /// into another bag, and not into itself.
    pub(super) fn may_hold(
        &self,
        id: Id,
        place: Place,
        catalogue: &Catalogue,
    ) -> Result<(), Refusal> {
        let now = self.get(id).ok_or(Refusal::Unknown)?.place;
        let Some(own) = self.own_grid(id, catalogue).filter(|_| place != now) else {
            return Ok(());
        };
        let to = match place {
            Place::Tiles { grid, .. } => grid,
            _ => return Ok(()),
        };
        // Whether it is empty is not told either.
        if to != Grid::Stash && self.is_closed(id) {
            return Err(Refusal::Closed);
        }
        if to != Grid::Stash && self.holds_any(id) {
            return Err(Refusal::NotEmpty);
        }
        // Its own room goes with it, so it cannot go in there.
        if to == own || to == Grid::Inside(id) {
            return Err(Refusal::Outside);
        }
        Ok(())
    }

    /// A bag is somewhere else than `before`: what was in it still is.
    pub(super) fn keep_in(&mut self, id: Id, before: Place) {
        let Some(now) = self.get(id).map(|packed| packed.place) else {
            return;
        };
        if !lies_there(now) {
            self.closed.remove(&id);
        }
        let own = |place| Grid::given_at(place).unwrap_or(Grid::Inside(id));
        let (from, to) = (own(before), own(now));
        if from == to {
            return;
        }
        for packed in self.things.values_mut() {
            if let Place::Tiles { grid, .. } = &mut packed.place
                && *grid == from
            {
                *grid = to;
            }
        }
    }

    /// The bag that something would take the place of, if it is one itself.
    pub(super) fn changes_with(&self, id: Id, place: Place, catalogue: &Catalogue) -> Option<Id> {
        Grid::given_at(place)?;
        self.own_grid(id, catalogue)?;
        let mut others = self.things();
        let (other, _) = others.find(|(other, packed)| *other != id && packed.place == place)?;
        Some(other)
    }

    /// Put a bag on instead of another, which goes to where that was or wherever else in front of
    /// one there is room. Each keeps what is in it.
    pub(super) fn change_bags(
        &mut self,
        id: Id,
        other: Id,
        catalogue: &Catalogue,
    ) -> Result<(), Refusal> {
        let mut after = self.clone();
        let place = after.get(other).ok_or(Refusal::Unknown)?.place;
        let new = after.things.remove(&id).ok_or(Refusal::Unknown)?;
        let near = Some(new.place).filter(|place| lies_there(*place));
        let near = near.into_iter().chain(after.tiles_in_front());
        let mut near = near.collect::<Vec<_>>().into_iter();
        let put = near.any(|place| after.put(other, place, catalogue).is_ok());
        if !put {
            return Err(Refusal::NoRoom);
        }
        after.things.insert(id, new);
        after.put(id, place, catalogue)?;
        *self = after;
        Ok(())
    }

    fn tiles_in_front(&self) -> impl Iterator<Item = Place> + use<> {
        let Size { wide, high } = self.size;
        let tiles = (0..high).flat_map(move |y| (0..wide).map(move |x| (x, y)));
        tiles.flat_map(|(x, y)| {
            [false, true].map(|turned| Place::Tiles {
                grid: Grid::Stash,
                x,
                y,
                turned,
            })
        })
    }

    /// What was worn is about to be laid down: things in it are in it, and not with anybody.
    pub(super) fn take_all_off(&mut self) {
        let worn = self.things().filter_map(|(id, packed)| {
            let grid = Grid::given_at(packed.place)?;
            Some((grid, id))
        });
        let worn: Vec<(Grid, Id)> = worn.collect();
        for packed in self.things.values_mut() {
            if let Place::Tiles { grid, .. } = &mut packed.place
                && let Some((_, id)) = worn.iter().find(|(own, _)| own == grid)
            {
                *grid = Grid::Inside(*id);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::super::packing::tests::{at, catalogue, item, tiles};
    use super::super::{Denied, Slot};
    use super::*;
    use crate::utils::rng::Rng;

    const WORN: Place = Place::Worn(Slot::Backpack);

    fn inside(bag: Id, x: u8, y: u8) -> Place {
        tiles(Grid::Inside(bag), x, y, false)
    }

    /// A gun with a sight in a bag that lies there, and an empty bag that is worn.
    fn packed() -> (Stash, [Id; 4]) {
        let all = catalogue();
        let mut stash = Stash::new(Size::new(8, 8));
        let bag = stash.add(item("bag"), at(0, 0), &all).unwrap();
        let gun = stash.add(item("gun"), inside(bag, 0, 1), &all).unwrap();
        let dot = stash.add(item("dot"), at(7, 7), &all).unwrap();
        stash.fit(dot, gun, &all).unwrap();
        let other = stash.add(item("bag"), WORN, &all).unwrap();
        (stash, [bag, gun, dot, other])
    }

    /// Nobody can tell a full bag from an empty one before it was looked through.
    #[test]
    fn a_closed_bag_says_nothing_about_what_is_in_it() {
        let all = catalogue();
        let (stash, [bag, .., other]) = packed();
        let mut empty = stash.clone();
        for id in stash.held_in(bag).map(|(id, _)| id) {
            empty.throw_away(id, &all).unwrap();
        }
        for mut stash in [stash, empty] {
            stash.close_all(&all);
            assert_eq!(stash.closed().collect::<Vec<_>>(), [bag]);
            assert_eq!(stash.stow(bag, &all), Err(Refusal::Closed));
            stash.throw_away(other, &all).unwrap();
            let more = stash.add(item("bag"), at(4, 4), &all).unwrap();
            assert_eq!(
                stash.put(more, inside(bag, 0, 0), &all),
                Err(Refusal::Closed)
            );
            assert_eq!(
                stash.put(bag, inside(more, 0, 0), &all),
                Err(Refusal::Closed)
            );
            stash.throw_away(more, &all).unwrap();
            // It can be moved, and whoever wears it knows it.
            stash.put(bag, at(4, 4), &all).unwrap();
            assert!(stash.is_closed(bag));
            stash.put(bag, WORN, &all).unwrap();
            assert!(!stash.is_closed(bag));
            stash.put(bag, at(4, 4), &all).unwrap();
            assert!(!stash.is_closed(bag), "also when it is put down again");
        }
    }

    #[test]
    fn a_full_bag_goes_everywhere_but_into_another() {
        let all = catalogue();
        let (mut stash, [bag, gun, dot, other]) = packed();
        assert_eq!(stash.outermost(dot), Some((bag, at(0, 0))));
        assert_eq!(stash.grams(&all), 900, "only what is worn weighs something");
        let into = tiles(Grid::Backpack, 0, 0, false);
        assert_eq!(stash.put(bag, into, &all), Err(Refusal::NotEmpty));
        assert_eq!(stash.stow(bag, &all), Err(Refusal::NotEmpty));
        assert_eq!(
            stash.put(bag, inside(bag, 0, 0), &all),
            Err(Refusal::NotEmpty)
        );
        // The other one is empty, and is closed in there.
        stash.put(other, at(3, 0), &all).unwrap();
        stash.put(gun, at(0, 4), &all).unwrap();
        assert_eq!(
            stash.put(bag, inside(bag, 0, 0), &all),
            Err(Refusal::Outside)
        );
        stash.put(other, inside(bag, 0, 0), &all).unwrap();
        assert_eq!(stash.room(Grid::Inside(other), &all), Size::default());
        let refused = stash.put(gun, inside(other, 0, 0), &all);
        assert_eq!(refused, Err(Refusal::Outside));
        assert_eq!(
            stash.put(bag, inside(other, 0, 0), &all),
            Err(Refusal::NotEmpty)
        );
        stash.put(bag, WORN, &all).unwrap();
        assert_eq!(stash.get(other).unwrap().place, into);
        assert_eq!(stash.grams(&all), 1800);
    }

    #[test]
    fn bags_change_places_and_keep_what_is_in_them() {
        let all = catalogue();
        let (mut stash, [bag, gun, dot, other]) = packed();
        let packed = tiles(Grid::Backpack, 2, 0, false);
        let ball = stash.add(item("ball"), packed, &all).unwrap();
        assert_eq!(stash.check(bag, WORN, &all), Ok(()));
        stash.put(bag, WORN, &all).unwrap();
        let place = |stash: &Stash, id| stash.get(id).unwrap().place;
        assert_eq!(place(&stash, other), at(0, 0), "where the new one was");
        assert_eq!(place(&stash, ball), inside(other, 2, 0));
        assert_eq!(place(&stash, gun), tiles(Grid::Backpack, 0, 1, false));
        assert!(stash.under(dot).unwrap().1 == place(&stash, gun));
        stash.put(other, WORN, &all).unwrap();
        assert_eq!(place(&stash, ball), packed);
        assert_eq!(place(&stash, gun), inside(bag, 0, 1));
        // An empty one that is in the other comes out for it, and there has to be room.
        let small = Size::new(3, 2);
        let mut full = Stash::new(small);
        let worn = full.add(item("bag"), WORN, &all).unwrap();
        let into = tiles(Grid::Backpack, 0, 0, false);
        let new = full.add(item("bag"), into, &all).unwrap();
        let before = full.clone();
        assert_eq!(full.put(new, WORN, &all), Err(Refusal::NoRoom));
        assert_eq!(full, before);
        full.grow(3);
        full.put(new, WORN, &all).unwrap();
        assert_eq!(place(&full, worn), at(0, 0));
    }

    #[test]
    fn nobody_sells_a_full_bag_by_mistake() {
        let all = catalogue();
        let (mut stash, [bag, gun, _, other]) = packed();
        stash.put(other, at(3, 0), &all).unwrap();
        let (mut money, before) = (0, stash.clone());
        assert_eq!(stash.sell(&mut money, bag, 50, &all), Err(Denied::NotEmpty));
        assert_eq!(stash.sell(&mut money, gun, 50, &all), Err(Denied::Unknown));
        assert_eq!((&stash, money), (&before, 0));
        assert_eq!(stash.alike(&all).len(), 2, "one is not like the other");
        assert!(stash.sell(&mut money, other, 50, &all).is_ok());
        assert_eq!(stash.things().count(), 3);
    }

    #[test]
    fn what_is_in_a_bag_comes_along_to_another_stash() {
        let all = catalogue();
        let (stash, [bag, gun, dot, other]) = packed();
        let mut home = Stash::numbered(Size::new(8, 8), 70);
        let moved = home.add_from(&stash, |place| !place.goes_along(), &all);
        let moved = moved.unwrap();
        assert_eq!(moved.len(), 3);
        assert!(!moved.contains_key(&other));
        assert_eq!(
            home.get(moved[&gun]).unwrap().place,
            inside(moved[&bag], 0, 1)
        );
        assert_eq!(home.under(moved[&dot]).unwrap().0, moved[&gun]);
        // What nobody takes along is not left without its bag.
        let mut raid = Stash::new(Size::new(8, 8));
        raid.add_from(&stash, Place::goes_along, &all).unwrap();
        assert_eq!(raid.things().count(), 1);
        let higher = stash.renumbered(1000);
        assert_eq!(higher.outermost(dot + 1000), Some((bag + 1000, at(0, 0))));
    }

    /// How many there are of each kind, and rounds one by one.
    fn all_of(stash: &Stash) -> BTreeMap<String, u32> {
        let mut all = BTreeMap::new();
        for (_, packed) in stash.things() {
            let many = u32::from(packed.item.count).max(1);
            *all.entry(packed.item.kind.clone()).or_default() += many;
        }
        all
    }

    /// Whatever is done with bags, everything is there once, on tiles of its own.
    #[test]
    fn any_moves_with_bags_lose_and_double_nothing() {
        let all = catalogue();
        let mut rng = Rng::new(131);
        let mut done = [0; 6];
        for round in 0..12 {
            // Some of them are so small that there is seldom room.
            let mut stash = Stash::new(Size::new(8, 6 + round % 5));
            for kind in [
                "bag", "bag", "bag", "gun", "gun", "dot", "irons", "ball", "ball", "slug",
            ] {
                let _ = stash.add_anywhere(&item(kind), Grid::Stash, &all);
            }
            let (had, ids) = (all_of(&stash), stash.next());
            for _ in 0..4_000 {
                let id = rng.below(ids);
                let before = stash.clone();
                let what = rng.below(6) as usize;
                let went = match what {
                    0 => stash.quick_move(id, &all).is_ok(),
                    1 => stash.stow(id, &all).is_ok(),
                    2 => stash.put(id, WORN, &all).is_ok(),
                    3 => stash.fit(id, rng.below(ids), &all).is_ok(),
                    _ => {
                        let grid = match rng.below(3) {
                            0 => Grid::Stash,
                            1 => Grid::Backpack,
                            _ => Grid::Inside(rng.below(ids)),
                        };
                        let (x, y) = (rng.below(8) as u8, rng.below(8) as u8);
                        let place = tiles(grid, x, y, rng.below(2) == 0);
                        let may = stash.check(id, place, &all);
                        let put = stash.put(id, place, &all);
                        assert_eq!(may, put, "{id} {place:?} {before:?}");
                        put.is_ok()
                    }
                };
                done[what] += u32::from(went);
                assert!(went || what < 2 || stash == before, "refused, but moved");
                assert_eq!(all_of(&stash), had, "{before:?}");
                for (id, packed) in stash.things() {
                    assert_eq!(stash.check(id, packed.place, &all), Ok(()), "{stash:?}");
                    let (_, place) = stash.outermost(id).unwrap();
                    assert!(lies_there(place) || place.goes_along());
                }
                if rng.below(20) == 0 {
                    // It changes hands, and comes back.
                    let mut there = stash.put_away(stash.next());
                    stash.lay_open(&mut there);
                    let mut other = Stash::new(stash.size);
                    other.add_from(&stash, |_| true, &all).unwrap();
                    assert_eq!(all_of(&other), had);
                }
            }
            let size = stash.size;
            let (fallen, _) = stash.spread_out(size, &all);
            assert_eq!(all_of(&fallen), had);
        }
        assert!(done.iter().all(|many| *many > 50), "{done:?}");
    }
}
