//! Loose rounds and what they go into. A magazine only ever has one kind in it.

use std::collections::BTreeSet;

use super::{Catalogue, Grid, Id, Item, Place, Refusal, Rounds, Stash};

impl Stash {
    /// How many rounds could go from loose ones to others, or into a magazine, and what that is
    /// then, or why none.
    fn fills(&self, from: Id, to: Id, catalogue: &Catalogue) -> Result<(u16, String), Refusal> {
        let item = |id: Id| Some(&self.get(id)?.item);
        let loose = item(from).ok_or(Refusal::Unknown)?;
        let into = item(to).ok_or(Refusal::Unknown)?;
        let rounds = |item| catalogue.kind(item)?.rounds.as_ref();
        if from == to || !matches!(rounds(loose), Some(Rounds::Loose { .. })) {
            return Err(Refusal::DoesNotFit);
        }
        let (most, kind) = match rounds(into) {
            Some(Rounds::Loose { most }) if into.kind == loose.kind => (*most, into.kind.as_str()),
            Some(Rounds::Magazine { holds, family, .. }) => {
                let with = catalogue.magazine(family, &loose.kind);
                (*holds, with.ok_or(Refusal::DoesNotFit)?)
            }
            _ => return Err(Refusal::DoesNotFit),
        };
        if into.count > 0 && into.kind != kind {
            return Err(Refusal::OtherRounds);
        }
        match most.saturating_sub(into.count).min(loose.count) {
            0 => Err(Refusal::Full),
            many => Ok((many, kind.into())),
        }
    }

    /// Move at most so many loose rounds onto others of their kind, or into a magazine. Returns
    /// how many.
    pub fn fill(
        &mut self,
        from: Id,
        to: Id,
        most: u16,
        catalogue: &Catalogue,
    ) -> Result<u16, Refusal> {
        let (many, kind) = self.fills(from, to, catalogue)?;
        let many = many.min(most);
        if let Some(into) = self.things.get_mut(&to) {
            into.item.count += many;
            into.item.kind = kind;
        }
        if let Some(loose) = self.things.get_mut(&from) {
            loose.item.count -= many;
            if loose.item.count == 0 {
                self.things.remove(&from);
            }
        }
        Ok(many)
    }

    /// Take at most so many rounds out of a magazine. They go to others of their kind beside it,
    /// or onto free tiles. Returns how many.
    pub fn empty(&mut self, id: Id, most: u16, catalogue: &Catalogue) -> Result<u16, Refusal> {
        let packed = self.get(id).ok_or(Refusal::Unknown)?;
        let kind = catalogue.kind(&packed.item).and_then(|k| k.rounds.as_ref());
        let Some(Rounds::Magazine { of, .. }) = kind else {
            return Err(Refusal::DoesNotFit);
        };
        let beside = match packed.place {
            Place::Tiles { grid, .. } => grid,
            _ => Grid::Backpack,
        };
        let mut left = most.min(packed.item.count);
        let mut moved = 0;
        while left > 0 {
            let many = self.lay_out(of, left, beside, catalogue);
            if many == 0 {
                break;
            }
            (left, moved) = (left - many, moved + many);
            if let Some(magazine) = self.things.get_mut(&id) {
                magazine.item.count -= many;
            }
        }
        match moved {
            0 => Err(Refusal::NoRoom),
            moved => Ok(moved),
        }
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

    /// The kinds of loose rounds that could go into a magazine now, and how many there are of
    /// each. Those in `without` do not count.
    pub fn rounds_for(
        &self,
        magazine: Id,
        without: &BTreeSet<Id>,
        catalogue: &Catalogue,
    ) -> Vec<(String, u16)> {
        let mut all: Vec<(String, u16)> = Vec::new();
        for (id, packed) in self.things().filter(|(id, _)| !without.contains(id)) {
            if self.fills(id, magazine, catalogue).is_err() {
                continue;
            }
            let Item { kind, count } = &packed.item;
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

    /// So many rounds are in a magazine from now on, and it is of this kind.
    pub fn set_rounds(&mut self, id: Id, kind: &str, count: u16) {
        if let Some(packed) = self.things.get_mut(&id) {
            packed.item = Item {
                kind: kind.into(),
                count,
            };
        }
    }

    /// Loose rounds of a kind are used up, the fewest on a tile first.
    pub fn use_rounds(&mut self, kind: &str, grid: Grid, mut many: u16) {
        while many > 0 {
            let there = self.things.iter_mut().filter(|(_, packed)| {
                packed.item.kind == kind
                    && matches!(packed.place, Place::Tiles { grid: at, .. } if at == grid)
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
        let mixed = stash.fill(slugs, magazine, 9, &all);
        assert_eq!(mixed, Err(Refusal::OtherRounds));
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
        stash.use_rounds("ball", Grid::Stash, 4);
        assert!(stash.get(few).is_none(), "the fewest first");
        assert_eq!(stash.get(more).unwrap().item.count, 5);
        let weight = |count| all.grams(&some("magazine", count));
        assert_eq!((weight(0), weight(5)), (50, 200));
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
