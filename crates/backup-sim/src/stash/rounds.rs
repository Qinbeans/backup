//! Loose rounds and what they go into: others of their kind, magazines and the tubes of guns.

use std::collections::BTreeSet;

use super::mixing::{put_on, taken_off};
use super::{Catalogue, Grid, Id, Item, Place, Refusal, Rounds, Stash};

impl Stash {
    /// How many rounds could go from loose ones to others, into a magazine or into a tube, or why
    /// none.
    fn fills(&self, from: Id, to: Id, catalogue: &Catalogue) -> Result<u16, Refusal> {
        let loose = &self.get(from).ok_or(Refusal::Unknown)?.item;
        let into = self.get(to).ok_or(Refusal::Unknown)?;
        let rounds = |item| catalogue.kind(item)?.rounds.as_ref();
        if from == to || !matches!(rounds(loose), Some(Rounds::Loose { .. })) {
            return Err(Refusal::DoesNotFit);
        }
        let most = match rounds(&into.item) {
            Some(Rounds::Loose { most }) if into.item.kind == loose.kind => *most,
            Some(Rounds::Magazine { holds, family, .. }) => {
                let with = catalogue.magazine(family, &loose.kind);
                let with = with.ok_or(Refusal::DoesNotFit)?;
                if into.item.count > 0 && !catalogue.are_alike(with, &into.item.kind) {
                    return Err(Refusal::OtherRounds);
                }
                if let Place::Tiles { grid, .. } = into.place
                    && self.is_secured(grid, catalogue)
                {
                    return Err(Refusal::NotSecured);
                }
                if let at @ Place::Fitted { .. } = into.place {
                    self.suits_with(&catalogue.new_item(with), Some(to), at, &[], catalogue)?;
                }
                *holds
            }
            None if self.fires(to, &loose.kind, catalogue) => {
                self.tube(to, catalogue).ok_or(Refusal::DoesNotFit)?
            }
            _ => return Err(Refusal::DoesNotFit),
        };
        match most.saturating_sub(into.item.count).min(loose.count) {
            0 => Err(Refusal::Full),
            many => Ok(many),
        }
    }

    /// Move at most so many loose rounds onto others of their kind, or on top of whatever is in a
    /// magazine or a tube. Returns how many.
    pub fn fill(
        &mut self,
        from: Id,
        to: Id,
        most: u16,
        catalogue: &Catalogue,
    ) -> Result<u16, Refusal> {
        let many = self.fills(from, to, catalogue)?.min(most);
        let kind = self.get(from).ok_or(Refusal::Unknown)?.item.kind.clone();
        let into = self.things.get_mut(&to).ok_or(Refusal::Unknown)?;
        if catalogue.is_loose(&into.item) {
            into.item.count += many;
        } else {
            let mut layers = catalogue.layers(&into.item);
            put_on(&mut layers, &kind, many);
            let filled = catalogue.filled(&into.item, layers);
            into.item = filled.ok_or(Refusal::DoesNotFit)?;
        }
        self.take_off(from, many);
        Ok(many)
    }

    /// So many of these loose rounds are gone.
    pub(super) fn take_off(&mut self, from: Id, many: u16) {
        if let Some(loose) = self.things.get_mut(&from) {
            loose.item.count = loose.item.count.saturating_sub(many);
            if loose.item.count == 0 {
                self.things.remove(&from);
            }
        }
    }

    /// Take at most so many rounds out of a magazine or a tube, the last that went in first. They go
    /// to others of their kind beside it, or onto free tiles. Returns how many.
    pub fn empty(&mut self, id: Id, most: u16, catalogue: &Catalogue) -> Result<u16, Refusal> {
        let item = &self.get(id).ok_or(Refusal::Unknown)?.item;
        if catalogue.is_loose(item) || !catalogue.can_be_filled(item) {
            return Err(Refusal::DoesNotFit);
        }
        let mut layers = catalogue.layers(item);
        if layers.is_empty() {
            return Err(Refusal::Empty);
        }
        let mut left = most;
        let mut moved = 0;
        while let Some((kind, there)) = layers.last().filter(|_| left > 0) {
            let many = self.lay_beside(id, &kind.clone(), left.min(*there), catalogue);
            if many == 0 {
                break;
            }
            taken_off(&mut layers, many);
            (left, moved) = (left - many, moved + many);
        }
        if moved == 0 {
            return Err(Refusal::NoRoom);
        }
        let emptied = self.things.get_mut(&id).ok_or(Refusal::Unknown)?;
        emptied.item = catalogue
            .filled(&emptied.item, layers)
            .ok_or(Refusal::DoesNotFit)?;
        Ok(moved)
    }

    /// Loose rounds go where something is: onto the same tiles, or with what one wears into a pocket
    /// or the backpack, and in front of one if there is no room for them there. Returns how many had
    /// room on one tile.
    pub(super) fn lay_beside(
        &mut self,
        id: Id,
        kind: &str,
        many: u16,
        catalogue: &Catalogue,
    ) -> u16 {
        match self.under(id) {
            Some((_, Place::Tiles { grid, .. })) => self.lay_out(kind, many, grid, catalogue),
            _ => match self.lay_out_along(kind, many, catalogue) {
                0 => self.lay_out(kind, many, Grid::Stash, catalogue),
                many => many,
            },
        }
    }

    /// The place on a gun where a magazine goes, if it takes any.
    pub fn magazine_place(&self, gun: Id, catalogue: &Catalogue) -> Option<Place> {
        let mounts = &catalogue.kind(&self.get(gun)?.item)?.mounts;
        let at = mounts.iter().position(|mount| {
            let first = mount.takes.first().map(|kind| catalogue.new_item(kind));
            let first = first.as_ref().and_then(|item| catalogue.kind(item));
            matches!(
                first.and_then(|kind| kind.rounds.as_ref()),
                Some(Rounds::Magazine { .. })
            )
        })?;
        let at = u8::try_from(at).ok()?;
        Some(Place::Fitted { to: gun, at })
    }

    /// The magazine that is in a gun.
    pub fn magazine_in(&self, gun: Id, catalogue: &Catalogue) -> Option<(Id, &Item)> {
        let place = self.magazine_place(gun, catalogue)?;
        let mut things = self.things();
        let (id, packed) = things.find(|(_, packed)| packed.place == place)?;
        Some((id, &packed.item))
    }

    /// There is this magazine in a gun from now on, or none. Returns whether it looks different from
    /// before, and not only has more or fewer rounds.
    pub fn set_magazine(&mut self, gun: Id, now: Option<Item>, catalogue: &Catalogue) -> bool {
        let Some(place) = self.magazine_place(gun, catalogue) else {
            return false;
        };
        let before = self.magazine_in(gun, catalogue).map(|(id, _)| id);
        match (before, now) {
            (Some(id), Some(now)) => self.set_loaded(id, now),
            (Some(id), None) => self.things.remove(&id).is_some(),
            (None, Some(now)) => self.add(now, place, catalogue).is_ok(),
            (None, None) => false,
        }
    }

    /// Put loose rounds into a pocket, or else into the backpack. Returns how many had room.
    fn lay_out_along(&mut self, kind: &str, many: u16, catalogue: &Catalogue) -> u16 {
        let mut grids = Grid::CARRIED.into_iter().rev();
        let laid = grids.find_map(|grid| match self.lay_out(kind, many, grid, catalogue) {
            0 => None,
            many => Some(many),
        });
        laid.unwrap_or(0)
    }

    /// Put loose rounds onto one tile of a grid, where others are first. Returns how many had
    /// room there.
    fn lay_out(&mut self, kind: &str, many: u16, grid: Grid, catalogue: &Catalogue) -> u16 {
        let new = catalogue.new_item(kind);
        let most = new.count;
        let others = self.things.values_mut().find(|packed| {
            let there = matches!(packed.place, Place::Tiles { grid: at, .. } if at == grid);
            there && packed.item.kind == kind && packed.item.count < most
        });
        if let Some(others) = others {
            let many = many.min(most - others.item.count);
            others.item.count += many;
            return many;
        }
        let many = many.min(most);
        let item = Item { count: many, ..new };
        self.add_anywhere(&item, grid, catalogue)
            .map_or(0, |_| many)
    }

    /// Put something new onto the first free tiles of a grid.
    pub fn add_anywhere(
        &mut self,
        item: &Item,
        grid: Grid,
        catalogue: &Catalogue,
    ) -> Result<Id, Refusal> {
        let room = self.room(grid, catalogue);
        for turned in [false, true] {
            for (x, y) in (0..room.high).flat_map(|y| (0..room.wide).map(move |x| (x, y))) {
                let place = Place::Tiles { grid, x, y, turned };
                match self.add(item.clone(), place, catalogue) {
                    Err(Refusal::Unknown) => return Err(Refusal::Unknown),
                    Err(_) => {}
                    added => return added,
                }
            }
        }
        Err(Refusal::NoRoom)
    }

    /// Put something new where one has it with them: in a pocket, or else in the backpack.
    pub fn add_along(&mut self, item: &Item, catalogue: &Catalogue) -> Result<Id, Refusal> {
        let in_pocket = self.add_anywhere(item, Grid::Vest, catalogue);
        in_pocket.or_else(|_| self.add_anywhere(item, Grid::Backpack, catalogue))
    }

    /// The kinds of loose rounds that could go into a magazine or a tube now, and how many there are
    /// of each. Those in `without` do not count.
    pub fn rounds_for(
        &self,
        id: Id,
        without: &BTreeSet<Id>,
        catalogue: &Catalogue,
    ) -> Vec<(String, u16)> {
        self.loose_that(without, |from| self.fills(from, id, catalogue).is_ok())
    }

    pub(super) fn loose_that(
        &self,
        without: &BTreeSet<Id>,
        may: impl Fn(Id) -> bool,
    ) -> Vec<(String, u16)> {
        let mut all: Vec<(String, u16)> = Vec::new();
        let things = self.things().filter(|(id, _)| !without.contains(id));
        for (_, packed) in things.filter(|(id, _)| may(*id)) {
            let Item { kind, count, .. } = &packed.item;
            match all.iter_mut().find(|(known, _)| known == kind) {
                Some((_, all)) => *all = all.saturating_add(*count),
                None => all.push((kind.clone(), *count)),
            }
        }
        all
    }

    /// The loose rounds of a kind to take next for a magazine: those beside it first, and of
    /// them the fewest.
    pub fn next_for(&self, magazine: Id, kind: &str, without: &BTreeSet<Id>) -> Option<Id> {
        let grid = |place| match place {
            Place::Tiles { grid, .. } => Some(grid),
            _ => None,
        };
        let beside = self.get(magazine).and_then(|packed| grid(packed.place));
        let loose = self.things().filter(|(id, packed)| {
            packed.item.kind == kind && !without.contains(id) && grid(packed.place).is_some()
        });
        let next = loose.min_by_key(|(_, p)| (grid(p.place) != beside, p.item.count));
        next.map(|(id, _)| id)
    }

    /// A magazine is like this one from now on, or a gun has the same in its tube and ready to fire.
    /// Returns whether it looks different, and not only has more or fewer rounds.
    pub fn set_loaded(&mut self, id: Id, now: Item) -> bool {
        let Some(packed) = self.things.get_mut(&id) else {
            return false;
        };
        let looks = |item: &Item| (item.kind.clone(), item.count == 0, item.layers.len() > 1);
        let before = looks(&packed.item);
        packed.item = Item {
            dials: packed.item.dials,
            ..now
        };
        looks(&packed.item) != before
    }

    /// So many rounds are in a magazine from now on, and it is of this kind, with no others.
    pub fn set_rounds(&mut self, id: Id, kind: &str, count: u16) {
        if let Some(packed) = self.things.get_mut(&id) {
            packed.item.kind = kind.into();
            packed.item.count = count;
            packed.item.layers.clear();
        }
    }

    /// The selector, the sight and the stock of a gun are like this from now on.
    pub fn set_dials(&mut self, id: Id, dials: [u8; 3]) {
        if let Some(packed) = self.things.get_mut(&id) {
            packed.item.dials = dials;
        }
    }

    /// Armour can still take so much from now on.
    pub fn set_left(&mut self, id: Id, left: u16) {
        if let Some(packed) = self.things.get_mut(&id) {
            packed.item.count = left;
        }
    }

    /// Loose rounds of a kind that lie in these grids are used up, the fewest on a tile first.
    pub fn use_rounds(&mut self, kind: &str, grids: &[Grid], mut many: u16) {
        while many > 0 {
            let there = self.things.iter_mut().filter(|(_, packed)| {
                packed.item.kind == kind
                    && matches!(packed.place, Place::Tiles { grid: at, .. } if grids.contains(&at))
            });
            let Some((&id, fewest)) = there.min_by_key(|(_, packed)| packed.item.count) else {
                return;
            };
            let used = many.min(fewest.item.count);
            fewest.item.count -= used;
            many -= used;
            if fewest.item.count == 0 {
                self.things.remove(&id);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::Size;
    use super::super::packing::tests::{at, catalogue, item};
    use super::*;

    fn some(kind: &str, count: u16) -> Item {
        Item {
            count,
            ..item(kind)
        }
    }

    #[test]
    fn a_magazine_is_emptied_and_filled_with_other_rounds() {
        let all = catalogue();
        let mut stash = Stash::new(Size::new(8, 8));
        let magazine = stash.add(some("magazine", 4), at(0, 0), &all).unwrap();
        let slugs = stash.add(some("slug", 7), at(3, 0), &all).unwrap();
        let count = |stash: &Stash, id| stash.get(id).unwrap().item.count;
        assert_eq!(stash.empty(magazine, 1, &all), Ok(1));
        assert_eq!(stash.empty(magazine, 9, &all), Ok(3), "onto the first");
        let balls = |stash: &Stash| {
            let loose = stash.things().filter(|(_, p)| p.item.kind == "ball");
            loose.map(|(_, p)| p.item.count).collect::<Vec<_>>()
        };
        assert_eq!(balls(&stash), [4]);
        let none = BTreeSet::new();
        let rounds = stash.rounds_for(magazine, &none, &all);
        assert_eq!(rounds, [("slug".to_owned(), 7), ("ball".to_owned(), 4)]);
        assert_eq!(stash.fill(slugs, magazine, 2, &all), Ok(2));
        assert_eq!(stash.fill(slugs, magazine, 9, &all), Ok(3), "it holds 5");
        assert_eq!(stash.fill(slugs, magazine, 9, &all), Err(Refusal::Full));
        assert_eq!((count(&stash, magazine), count(&stash, slugs)), (5, 2));
        assert_eq!(stash.get(magazine).unwrap().item.kind, "magazine of slugs");
        assert!(stash.rounds_for(magazine, &none, &all).is_empty());
        assert_eq!(stash.empty(slugs, 1, &all), Err(Refusal::DoesNotFit));
    }

    #[test]
    fn loose_rounds_are_put_together_and_used_up() {
        let all = catalogue();
        let mut stash = Stash::new(Size::new(8, 8));
        let few = stash.add(some("ball", 3), at(0, 0), &all).unwrap();
        let more = stash.add(some("ball", 6), at(1, 0), &all).unwrap();
        assert_eq!(stash.fill(few, more, 99, &all), Ok(2), "a tile is full");
        assert_eq!(stash.fill(few, few, 99, &all), Err(Refusal::DoesNotFit));
        stash.use_rounds("ball", &[Grid::Stash], 4);
        assert!(stash.get(few).is_none(), "the fewest first");
        assert_eq!(stash.get(more).unwrap().item.count, 5);
        let weight = |count| all.grams(&some("magazine", count));
        assert_eq!((weight(0), weight(5)), (50, 200));
    }

    #[test]
    fn a_gun_has_its_magazine_in_a_place_of_its_own() {
        let all = catalogue();
        let mut stash = Stash::new(Size::new(8, 8));
        let dots = stash.add(item("gun"), at(0, 0), &all).unwrap();
        assert_eq!(stash.magazine_place(dots, &all), None, "only for sights");
        assert!(!stash.set_magazine(dots, Some(item("magazine")), &all));
        let gun = stash.add(item("fed gun"), at(0, 2), &all).unwrap();
        assert_eq!(stash.magazine_in(gun, &all), None);
        let now = |count| Some(some("magazine", count));
        assert!(stash.set_magazine(gun, now(4), &all), "it is new");
        assert!(!stash.set_magazine(gun, now(3), &all), "only a round less");
        assert!(stash.set_magazine(gun, now(0), &all), "it looks empty");
        let slugs = some("magazine of slugs", 5);
        assert!(stash.set_magazine(gun, Some(slugs.clone()), &all));
        assert_eq!(stash.magazine_in(gun, &all).unwrap().1, &slugs);
        assert_eq!(stash.value(gun, &all), 800 + 10 + 50);

        assert!(stash.set_magazine(gun, None, &all));
        assert_eq!(stash.magazine_in(gun, &all), None);
    }

    #[test]
    fn there_has_to_be_room_for_what_comes_out() {
        let all = catalogue();
        let mut stash = Stash::new(Size::new(1, 2));
        let magazine = stash.add(item("magazine"), at(0, 0), &all).unwrap();
        assert_eq!(stash.empty(magazine, 1, &all), Err(Refusal::NoRoom));
        assert_eq!(stash.get(magazine).unwrap().item.count, 5);
    }
}
