//! Moving something to the other side at once, wherever there is room for it.

use super::{Catalogue, Grid, Id, Place, Refusal, Slot, Stash};

impl Stash {
    /// From the stash, or a body that is searched, it is put on if nothing like it is worn, or
    /// else goes to what one has with them. The same goes for what is in a bag there. From anywhere
    /// else it goes to the stash.
    pub fn quick_move(&mut self, id: Id, catalogue: &Catalogue) -> Result<(), Refusal> {
        let packed = self.get(id).ok_or(Refusal::Unknown)?;
        if matches!(
            packed.place,
            Place::Tiles {
                grid: Grid::Stash | Grid::Inside(_),
                ..
            }
        ) {
            let free = |slot: &Slot| self.worn(*slot).is_none();
            let slots: Vec<Slot> = Slot::ALL.into_iter().filter(free).collect();
            for slot in slots {
                if self.put(id, Place::Worn(slot), catalogue).is_ok() {
                    return Ok(());
                }
            }
            return self.stow(id, catalogue);
        }
        self.move_to(id, Grid::Stash, catalogue)
    }

    /// Into the backpack or a pocket, wherever there is room. What a gun is loaded with goes
    /// into pockets first, and the rest only if the backpack is full.
    pub fn stow(&mut self, id: Id, catalogue: &Catalogue) -> Result<(), Refusal> {
        let packed = self.get(id).ok_or(Refusal::Unknown)?;
        let mut grids = Grid::CARRIED;
        if catalogue.most(&packed.item).is_some() {
            grids.reverse();
        }
        let first = self.move_to(id, grids[0], catalogue);
        first.or_else(|why| self.move_to(id, grids[1], catalogue).map_err(|_| why))
    }

    fn move_to(&mut self, id: Id, to: Grid, catalogue: &Catalogue) -> Result<(), Refusal> {
        self.join(id, to, catalogue);
        match self.get(id) {
            Some(_) => self.lay_down(id, to, catalogue),
            None => Ok(()),
        }
    }

    /// Put loose rounds to others of their kind in a grid, as far as there is room.
    fn join(&mut self, id: Id, to: Grid, catalogue: &Catalogue) {
        let there = |place| matches!(place, Place::Tiles { grid, .. } if grid == to);
        let others = self.things().filter(|(_, packed)| there(packed.place));
        let others: Vec<Id> = others.map(|(other, _)| other).collect();
        for other in others {
            // Not into magazines: that is only done when it is asked for.
            let same = self.get(id).map(|p| &p.item.kind) == self.get(other).map(|p| &p.item.kind);
            if same {
                let _ = self.fill(id, other, u16::MAX, catalogue);
            }
        }
    }

    /// Move something to the first free tiles of a grid.
    pub fn lay_down(&mut self, id: Id, to: Grid, catalogue: &Catalogue) -> Result<(), Refusal> {
        let place = self.free_place(id, to, catalogue)?;
        self.put(id, place, catalogue)
    }

    /// The first free tiles of a grid where something could go, or why there are none.
    pub fn free_place(&self, id: Id, to: Grid, catalogue: &Catalogue) -> Result<Place, Refusal> {
        let place = self.get(id).ok_or(Refusal::Unknown)?.place;
        let turned = matches!(place, Place::Tiles { turned: true, .. });
        let room = self.room(to, catalogue);
        let mut why = Refusal::NoRoom;
        for turned in [turned, !turned] {
            for (x, y) in (0..room.high).flat_map(|y| (0..room.wide).map(move |x| (x, y))) {
                let place = Place::Tiles {
                    grid: to,
                    x,
                    y,
                    turned,
                };
                match self.check(id, place, catalogue) {
                    Ok(()) => return Ok(place),
                    // Free tiles would not help.
                    Err(no @ (Refusal::NotEmpty | Refusal::Closed)) => why = no,
                    Err(_) => {}
                }
            }
        }
        Err(why)
    }
}

#[cfg(test)]
mod tests {
    use super::super::packing::tests::{at, catalogue, item, tiles};
    use super::super::{Size, Worn};
    use super::*;

    #[test]
    fn it_goes_to_the_other_side_and_back() {
        let all = catalogue();
        let mut stash = Stash::new(Size::new(8, 8));
        let bag = stash.add(item("bag"), at(0, 0), &all).unwrap();
        let magazine = stash.add(item("magazine"), at(5, 5), &all).unwrap();
        assert_eq!(stash.quick_move(magazine, &all), Err(Refusal::NoRoom));
        assert_eq!(stash.quick_move(bag, &all), Ok(()), "it is put on");
        let worn = stash.get(bag).unwrap().place;
        assert!(matches!(worn, Place::Worn(slot) if slot.takes() == Worn::Backpack));
        assert_eq!(stash.quick_move(magazine, &all), Ok(()));
        let inside = tiles(Grid::Backpack, 0, 0, false);
        assert_eq!(stash.get(magazine).unwrap().place, inside);
        assert_eq!(stash.quick_move(bag, &all), Ok(()), "with what is in it");
        assert_eq!(stash.quick_move(bag, &all), Ok(()));
        assert_eq!(stash.get(magazine).unwrap().place, inside);
        assert_eq!(stash.quick_move(magazine, &all), Ok(()));
        assert_eq!(stash.get(magazine).unwrap().place, at(0, 0));
        assert_eq!(stash.quick_move(bag, &all), Ok(()));
        assert_eq!(stash.quick_move(99, &all), Err(Refusal::Unknown));
    }

    #[test]
    fn what_is_on_a_gun_comes_off() {
        let all = catalogue();
        let mut stash = Stash::new(Size::new(8, 8));
        let gun = stash.add(item("gun"), at(0, 0), &all).unwrap();
        let dot = stash.add(item("dot"), at(7, 7), &all).unwrap();
        stash.fit(dot, gun, &all).unwrap();
        assert_eq!(stash.quick_move(dot, &all), Ok(()));
        assert!(matches!(stash.get(dot).unwrap().place, Place::Tiles { .. }));
        assert_eq!(stash.fitted(gun).count(), 0);
    }
}
