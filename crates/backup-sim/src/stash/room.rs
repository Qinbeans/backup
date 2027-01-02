//! Room for what comes off a gun together with something else.

use super::{Catalogue, Grid, Id, Packed, Place, Refusal, Size, Stash};

impl Stash {
    /// Take these off the things that they are on, to be set down somewhere.
    pub(super) fn lift(
        &mut self,
        off: &[Id],
        catalogue: &Catalogue,
    ) -> Result<Vec<(Id, Packed)>, Refusal> {
        for &id in off {
            let place = self.get(id).ok_or(Refusal::Unknown)?.place;
            self.without_stock(id, place, catalogue)?;
        }
        let off = off
            .iter()
            .filter_map(|id| Some((*id, self.things.remove(id)?)));
        Ok(off.collect())
    }

    /// Lay down what was taken off: near a place if there is room, or else wherever there is. The
    /// largest come first, since they find room least easily.
    pub(super) fn set_down(
        &mut self,
        mut off: Vec<(Id, Packed)>,
        near: Place,
        catalogue: &Catalogue,
    ) -> Result<(), Refusal> {
        off.sort_by_key(|(_, packed)| {
            let size = catalogue.size(&packed.item).unwrap_or_default();
            std::cmp::Reverse(u16::from(size.wide) * u16::from(size.high))
        });
        for (id, Packed { mut item, .. }) in off {
            item.slot = None;
            let mut places = self.places_near(near, catalogue);
            let free = places.find(|place| self.fits(&item, None, *place, catalogue).is_ok());
            drop(places);
            let place = free.ok_or(Refusal::NoRoom)?;
            self.things.insert(id, Packed { item, place });
        }
        Ok(())
    }

    /// All tiles there are: that one, those of the same grid, and then of the others. What one
    /// has with them stays with them as long as there is room.
    fn places_near(&self, near: Place, catalogue: &Catalogue) -> impl Iterator<Item = Place> {
        let (first, turned) = match near {
            Place::Tiles { grid, turned, .. } => (grid, turned),
            Place::Worn(_) | Place::Fitted { .. } => (Grid::Stash, false),
        };
        let grids = match first {
            Grid::Stash => vec![Grid::Stash, Grid::Backpack, Grid::Vest],
            Grid::Backpack => vec![Grid::Backpack, Grid::Vest, Grid::Stash],
            Grid::Vest => vec![Grid::Vest, Grid::Backpack, Grid::Stash],
            Grid::Container => vec![first, Grid::Backpack, Grid::Vest, Grid::Stash],
            Grid::Inside(_) => vec![first, Grid::Stash, Grid::Backpack, Grid::Vest],
        };
        let near = Some(near).filter(|near| matches!(near, Place::Tiles { .. }));
        let anywhere = grids.into_iter().flat_map(move |grid| {
            let Size { wide, high } = self.room(grid, catalogue);
            let tiles = (0..high).flat_map(move |y| (0..wide).map(move |x| (x, y)));
            tiles.flat_map(move |(x, y)| {
                [turned, !turned].map(|turned| Place::Tiles { grid, x, y, turned })
            })
        });
        near.into_iter().chain(anywhere)
    }
}
