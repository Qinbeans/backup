//! Secured containers: whoever dies keeps the one that they wear, and what is in it. Only small
//! things go in there, so that they soften a death without making it free.

use std::collections::BTreeMap;

use super::{Catalogue, Grid, Id, Item, Packed, Place, Rounds, Slot, Stash, Worn};

impl Place {
    /// Whether what is there is never lost. What is on something there is not either.
    pub fn is_kept(self) -> bool {
        match self {
            Self::Worn(slot) => slot == Slot::Container,
            Self::Tiles { grid, .. } => grid == Grid::Container,
            Self::Fitted { .. } => false,
        }
    }
}

impl Catalogue {
    /// Whether something is small enough: nothing that is worn or holds things, no armour, and no
    /// magazine with rounds in it.
    pub fn can_be_secured(&self, item: &Item) -> bool {
        self.kind(item).is_some_and(|kind| {
            let is_loaded = matches!(kind.rounds, Some(Rounds::Magazine { .. })) && item.count > 0;
            kind.worn.is_none() && kind.holds.is_none() && kind.lasts.is_none() && !is_loaded
        })
    }
}

impl Stash {
    /// Whether these are the tiles of a secured container, worn or not.
    pub(super) fn is_secured(&self, grid: Grid, catalogue: &Catalogue) -> bool {
        match grid {
            Grid::Container => true,
            Grid::Inside(bag) => {
                let kind = self.get(bag).and_then(|bag| catalogue.kind(&bag.item));
                kind.is_some_and(|kind| kind.worn == Some(Worn::Container))
            }
            _ => false,
        }
    }

    /// Take the secured container out that is worn, with everything in it. Each thing keeps its
    /// number and its place.
    pub fn take_kept(&mut self) -> BTreeMap<Id, Packed> {
        let is_kept = |id: &Id| self.under(*id).is_some_and(|(_, place)| place.is_kept());
        let kept: Vec<Id> = self.things.keys().copied().filter(is_kept).collect();
        let kept = kept.into_iter();
        kept.filter_map(|id| Some((id, self.things.remove(&id)?)))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::super::packing::tests::{at, catalogue, item, tiles};
    use super::super::{Refusal, Size};
    use super::*;

    const WORN: Place = Place::Worn(Slot::Container);

    fn with_a_box() -> (Stash, Id, Catalogue) {
        let all = catalogue();
        let mut stash = Stash::new(Size::new(10, 10));
        let own = stash.add(item("box"), WORN, &all).unwrap();
        (stash, own, all)
    }

    #[test]
    fn only_small_things_go_in_worn_or_not() {
        let (mut stash, own, all) = with_a_box();
        for lies in [false, true] {
            if lies {
                stash.put(own, at(0, 0), &all).unwrap();
            }
            let grid = if lies {
                Grid::Inside(own)
            } else {
                Grid::Container
            };
            let inside = tiles(grid, 0, 0, false);
            for kind in ["gun", "bag", "box"] {
                let refused = stash.clone().add(item(kind), inside, &all);
                assert_eq!(refused, Err(Refusal::NotSecured), "{kind}, {lies}");
            }
            assert!(stash.clone().add(item("irons"), inside, &all).is_ok());
            let empty = Item {
                count: 0,
                ..item("magazine")
            };
            let full = Item {
                count: 1,
                ..item("magazine")
            };
            assert!(stash.clone().add(empty, inside, &all).is_ok());
            let refused = stash.clone().add(full, inside, &all);
            assert_eq!(refused, Err(Refusal::NotSecured));
        }
    }

    #[test]
    fn it_is_taken_out_with_what_is_in_it_and_nothing_else() {
        let (mut stash, own, all) = with_a_box();
        let kept = tiles(Grid::Container, 0, 0, false);
        let kept = stash.add(item("irons"), kept, &all).unwrap();
        let bag = stash.add(item("bag"), Place::Worn(Slot::Backpack), &all);
        let packed = tiles(Grid::Backpack, 0, 0, false);
        let packed = stash.add(item("irons"), packed, &all).unwrap();
        let out = stash.take_kept();
        assert_eq!(out.keys().copied().collect::<Vec<_>>(), [own, kept]);
        assert_eq!(
            stash.things().map(|(id, _)| id).collect::<Vec<_>>(),
            [bag.unwrap(), packed]
        );
    }

    #[test]
    fn what_is_in_it_stays_in_it_when_it_is_taken_off_or_changed() {
        let (mut stash, own, all) = with_a_box();
        let inside = tiles(Grid::Container, 0, 0, false);
        let sight = stash.add(item("irons"), inside, &all).unwrap();
        let other = stash.add(item("box"), at(5, 5), &all).unwrap();
        stash.put(other, WORN, &all).unwrap();
        let there = tiles(Grid::Inside(own), 0, 0, false);
        assert_eq!(stash.get(sight).unwrap().place, there);
        stash.put(own, WORN, &all).unwrap();
        assert_eq!(stash.get(sight).unwrap().place, inside);
    }
}
