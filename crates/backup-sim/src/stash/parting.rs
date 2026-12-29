//! Things that change hands. Each keeps its number wherever it goes, so that no two are ever the same
//! one: every stash gives out numbers of its own.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use super::{Catalogue, Grid, Id, Item, Packed, Place, Refusal, Size, Slot, Stash};

/// Whether something lies in front of one, and not on or in what one wears.
pub fn lies_there(place: Place) -> bool {
    matches!(
        place,
        Place::Tiles {
            grid: Grid::Stash,
            ..
        }
    )
}

impl Stash {
    /// An empty one that gives out numbers from `first` on.
    pub fn numbered(size: Size, first: Id) -> Self {
        Self {
            next: first,
            ..Self::new(size)
        }
    }

    /// With these things, each of which was somewhere before. The next new one gets the number
    /// `next`.
    pub fn restored(size: Size, things: impl IntoIterator<Item = (Id, Packed)>, next: Id) -> Self {
        Self {
            size,
            things: things.into_iter().collect(),
            next,
            closed: BTreeSet::new(),
        }
    }

    /// The number that the next new thing gets.
    pub fn next(&self) -> Id {
        self.next
    }

    /// The same things, with numbers that are higher by so much.
    pub fn renumbered(self, by: Id) -> Self {
        let things = self.things.into_iter().map(|(id, mut packed)| {
            if let Place::Fitted { to: on, .. }
            | Place::Tiles {
                grid: Grid::Inside(on),
                ..
            } = &mut packed.place
            {
                *on += by;
            }
            (id + by, packed)
        });
        Self {
            size: self.size,
            things: things.collect(),
            next: self.next + by,
            closed: self.closed.into_iter().map(|id| id + by).collect(),
        }
    }

    /// The thing that something is on in the end, or itself.
    pub fn under(&self, id: Id) -> Option<(Id, Place)> {
        let mut now = id;
        // Nothing is on itself, but whatever is, is not looked for forever.
        for _ in 0..self.things.len() {
            match self.get(now)?.place {
                Place::Fitted { to, .. } => now = to,
                place => return Some((now, place)),
            }
        }
        None
    }

    /// Lay what is in another one in front of this one, with its tiles. Nothing may lie there yet.
    pub fn lay_open(&mut self, other: &mut Self) {
        self.size = other.size;
        self.things.append(&mut other.things);
        self.closed.append(&mut other.closed);
    }

    /// Take away what lies in front of this one, with what is on it and in it. New things there get numbers
    /// from `next` on.
    pub fn put_away(&mut self, next: Id) -> Self {
        let there: Vec<Id> = self
            .things
            .keys()
            .copied()
            .filter(|id| {
                let there = self.outermost(*id);
                there.is_some_and(|(_, place)| lies_there(place))
            })
            .collect();
        let there = there.into_iter();
        let things = there.filter_map(|id| Some((id, self.things.remove(&id)?)));
        Self {
            size: self.size,
            things: things.collect(),
            next,
            closed: std::mem::take(&mut self.closed),
        }
    }

    /// Everything that somebody wore and had with them laid out side by side, on at least this many
    /// tiles. What was in a bag or in pockets still is. Returns where the things were worn, too.
    pub fn spread_out(mut self, size: Size, catalogue: &Catalogue) -> (Self, Vec<(Slot, Id)>) {
        // In nothing, and on nothing.
        let is_loose = |packed: &Packed| match packed.place {
            Place::Fitted { .. } => false,
            Place::Tiles { grid, .. } => grid == Grid::Stash,
            Place::Worn(_) => true,
        };
        let mut order: Vec<(Id, Place, Reverse<u16>)> = Vec::new();
        let mut worn = Vec::new();
        for (id, packed) in self.things() {
            if !is_loose(packed) {
                continue;
            }
            if let Place::Worn(slot) = packed.place {
                worn.push((slot, id));
            }
            let size = self.size(id, catalogue).unwrap_or_default();
            let tiles = u16::from(size.wide) * u16::from(size.high);
            order.push((id, packed.place, Reverse(tiles)));
        }
        // What was worn first, and the largest first, or small things would take the room of a gun.
        order.sort_by_key(|&(id, place, tiles)| (!matches!(place, Place::Worn(_)), tiles, id));
        self.take_all_off();
        let (mut left, kept): (BTreeMap<_, _>, BTreeMap<_, _>) = (self.things)
            .into_iter()
            .partition(|(_, packed)| is_loose(packed));
        let mut all = Self {
            size,
            things: kept,
            next: self.next,
            closed: BTreeSet::new(),
        };
        for (id, ..) in order {
            let Some(packed) = left.remove(&id) else {
                continue;
            };
            let place = loop {
                match all.free_tiles(id, &packed, catalogue) {
                    Some(place) => break Some(place),
                    None if all.size.high == u8::MAX => break None,
                    None => all.size.high += 1,
                }
            };
            if let Some(place) = place {
                all.things.insert(id, Packed { place, ..packed });
            }
        }
        (all, worn)
    }

    /// Put something new in front of this one, which gets more tiles if there is no room.
    pub fn add_below(&mut self, item: &Item, catalogue: &Catalogue) -> Option<Id> {
        loop {
            match self.add_anywhere(item, Grid::Stash, catalogue) {
                Ok(id) => return Some(id),
                Err(Refusal::NoRoom) if self.size.high < u8::MAX => self.size.high += 1,
                Err(_) => return None,
            }
        }
    }

    /// The first tiles in front of this one where something has room that is not there yet, but
    /// has what is on it here.
    fn free_tiles(&self, id: Id, packed: &Packed, catalogue: &Catalogue) -> Option<Place> {
        let Size { wide, high } = self.size;
        let grid = Grid::Stash;
        let tiles = (0..high).flat_map(|y| (0..wide).map(move |x| (x, y)));
        let mut places = [false, true]
            .into_iter()
            .flat_map(|turned| tiles.clone().map(move |(x, y)| (x, y, turned)))
            .map(|(x, y, turned)| Place::Tiles { grid, x, y, turned });
        let fits = |place| self.fits(&packed.item, Some(id), place, catalogue).is_ok();
        places.find(|place| fits(*place))
    }
}

#[cfg(test)]
mod tests {
    use super::super::packing::tests::{at, catalogue, item, tiles};
    use super::*;

    /// A gun with a sight on it, a bag with a round in it, and something that lies there.
    fn had() -> (Stash, [Id; 5]) {
        let all = catalogue();
        let mut stash = Stash::numbered(Size::new(6, 3), 40);
        let worn = Place::Worn;
        let gun = stash.add(item("gun"), worn(Slot::FirstWeapon), &all);
        let bag = stash.add(item("bag"), worn(Slot::Backpack), &all);
        let dot = stash.add(item("dot"), at(0, 0), &all).unwrap();
        let (gun, bag) = (gun.unwrap(), bag.unwrap());
        stash.fit(dot, gun, &all).unwrap();
        let place = tiles(Grid::Backpack, 1, 1, false);
        let ball = stash.add(item("ball"), place, &all).unwrap();
        let irons = stash.add(item("irons"), at(0, 0), &all).unwrap();
        (stash, [gun, dot, bag, ball, irons])
    }

    #[test]
    fn what_lies_there_can_be_taken_away_and_laid_open_again() {
        let (mut stash, [gun, dot, bag, ball, irons]) = had();
        assert_eq!([gun, bag, dot, ball, irons], [40, 41, 42, 43, 44]);
        let whole = stash.clone();
        assert_eq!(
            stash.under(dot),
            Some((gun, Place::Worn(Slot::FirstWeapon)))
        );
        let mut there = stash.put_away(100);
        assert_eq!(
            there.things().map(|(id, _)| id).collect::<Vec<_>>(),
            [irons]
        );
        assert_eq!(
            (stash.things().count(), stash.next(), there.next()),
            (4, 45, 100)
        );
        stash.lay_open(&mut there);
        assert_eq!(stash, whole);
        assert_eq!(there.things().count(), 0, "it is not there twice");
        // A bag goes with what is in it.
        stash.put(bag, at(3, 0), &catalogue()).unwrap();
        let there = stash.put_away(100);
        assert!([irons, bag, ball].iter().all(|id| there.get(*id).is_some()));
        assert_eq!(there.things().count(), 3);
    }

    #[test]
    fn numbers_can_be_higher_and_what_is_on_something_stays_there() {
        let (stash, [gun, dot, ..]) = had();
        let (_, place) = stash.under(dot).unwrap();
        let higher = stash.clone().renumbered(1000);
        assert_eq!(higher.under(dot + 1000), Some((gun + 1000, place)));
        assert_eq!((higher.next(), higher.get(gun)), (1045, None));
        let things = stash.things().map(|(id, packed)| (id, packed.clone()));
        let again = Stash::restored(Size::new(6, 3), things, stash.next());
        assert_eq!(again, stash);
    }

    #[test]
    fn everything_that_somebody_had_lies_side_by_side() {
        let (stash, [gun, dot, bag, ball, irons]) = had();
        // There are not enough tiles for all of it.
        let (mut all, worn) = stash.spread_out(Size::new(4, 2), &catalogue());
        assert_eq!(worn, [(Slot::FirstWeapon, gun), (Slot::Backpack, bag)]);
        let ids: Vec<Id> = all.things().map(|(id, _)| id).collect();
        assert_eq!(ids, [gun, bag, dot, ball, irons]);
        for id in ids {
            let (_, place) = all.outermost(id).unwrap();
            assert!(lies_there(place));
            // Nothing is in the way of anything.
            let own = all.get(id).unwrap().place;
            assert_eq!(all.check(id, own, &catalogue()), Ok(()), "{id}");
        }
        let inside = tiles(Grid::Inside(bag), 1, 1, false);
        assert_eq!(all.get(ball).unwrap().place, inside, "it is still in there");
        let high = all.room(Grid::Stash, &catalogue()).high;
        assert!(high > 2);
        for _ in 0..9 {
            all.add_below(&item("bag"), &catalogue()).unwrap();
        }
        assert!(all.room(Grid::Stash, &catalogue()).high > high);
    }
}
