use backup_sim::stash::{Catalogue, Id, Place, Stash};

use super::layout::{self, TILE};
use crate::menus::input::Input;

/// Something held with the mouse.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Held {
    pub id: Id,
    pub turned: bool,
    /// The tile of the thing that the pointer holds, from its top left.
    pub by: (u8, u8),
    /// Where it would go, and whether it may.
    pub over: Option<(Place, bool)>,
}

/// Moves things around in a stash with the mouse.
#[derive(Debug, Default)]
pub struct Drag {
    pub held: Option<Held>,
}

impl Drag {
    /// What lies under a point.
    pub fn under(point: (f32, f32), stash: &Stash, catalogue: &Catalogue) -> Option<Id> {
        let covers = |place, item| layout::area(item, place, catalogue);
        let mut things = stash.things();
        let found = things.find(|(_, packed)| {
            covers(packed.place, &packed.item).is_some_and(|area| area.holds(point))
        });
        found.map(|(id, _)| id)
    }

    /// Returns whether something was moved.
    pub fn update(&mut self, input: &Input, stash: &mut Stash, catalogue: &Catalogue) -> bool {
        if input.click {
            self.held = Self::pick_up(input.pointer, stash, catalogue);
        }
        let Some(held) = &mut self.held else {
            return false;
        };
        if input.turn {
            held.turned = !held.turned;
            held.by = (held.by.1, held.by.0);
        }
        let place = layout::place(input.pointer, held.by, held.turned, stash, catalogue);
        held.over = place.map(|place| (place, stash.check(held.id, place, catalogue).is_ok()));
        if input.holding {
            return false;
        }
        // Let go of. What is refused is still where it was.
        let held = self.held.take();
        held.and_then(|held| {
            let (place, _) = held.over.filter(|(_, allowed)| *allowed)?;
            let moved = stash.get(held.id)?.place != place;
            stash.put(held.id, place, catalogue).ok()?;
            Some(moved)
        })
        .unwrap_or(false)
    }

    fn pick_up(point: (f32, f32), stash: &Stash, catalogue: &Catalogue) -> Option<Held> {
        let id = Self::under(point, stash, catalogue)?;
        let packed = stash.get(id)?;
        let (turned, by) = match packed.place {
            Place::Worn(_) => (false, (0, 0)),
            Place::Tiles { turned, .. } => {
                let area = layout::area(&packed.item, packed.place, catalogue)?;
                let tile = |at: f32, from: f32| ((at - from) / TILE) as u8;
                (turned, (tile(point.0, area.x), tile(point.1, area.y)))
            }
        };
        Some(Held {
            id,
            turned,
            by,
            over: None,
        })
    }
}

#[cfg(test)]
mod tests {
    use backup_sim::stash::{Grid, Slot};

    use super::*;
    use crate::storage::stash::Locker;

    /// The middle of a tile.
    fn tile(grid: Grid, x: u8, y: u8) -> (f32, f32) {
        let (left, top) = layout::grid(grid);
        let middle = |from: f32, n: u8| from + (f32::from(n) + 0.5) * TILE;
        (middle(left, x), middle(top, y))
    }

    fn worn(slot: Slot) -> (f32, f32) {
        let (area, _) = layout::slot(slot);
        (area.x + area.wide / 2.0, area.y + area.high / 2.0)
    }

    /// Drag from one point to another, turning on the way if asked to.
    fn drag(locker: &mut Locker, from: (f32, f32), to: (f32, f32), turn: bool) -> bool {
        let mut drag = Drag::default();
        let mut step = |pointer, click, holding, turn| {
            let input = Input {
                pointer,
                click,
                holding,
                turn,
                ..Default::default()
            };
            drag.update(&input, &mut locker.stash, &locker.catalogue)
        };
        assert!(!step(from, true, true, false));
        assert!(!step(to, false, true, turn));
        step(to, false, false, false)
    }

    fn place_of(locker: &Locker, kind: &str) -> Place {
        let mut things = locker.stash.things();
        let kind = format!("placeholder:{kind}");
        things.find(|(_, p)| p.item.kind == kind).unwrap().1.place
    }

    #[test]
    fn things_are_dragged_turned_worn_and_refused() {
        let mut locker = Locker::unsaved();
        let stash = |x, y| tile(Grid::Stash, x, y);
        // The submachine gun, held by its third tile, goes down and onto its side.
        assert!(drag(&mut locker, stash(2, 0), stash(8, 11), true));
        let turned = Place::Tiles {
            grid: Grid::Stash,
            x: 8,
            y: 9,
            turned: true,
        };
        assert_eq!(place_of(&locker, "smg9"), turned);
        // Onto the shotgun, and past the edge, it is refused.
        assert!(!drag(&mut locker, stash(8, 9), stash(0, 2), false));
        assert!(!drag(&mut locker, stash(8, 9), stash(9, 12), false));
        assert_eq!(place_of(&locker, "smg9"), turned);
        // It can be worn as a weapon and not on the head.
        assert!(!drag(&mut locker, stash(8, 9), worn(Slot::Helmet), false));
        assert!(drag(
            &mut locker,
            stash(8, 9),
            worn(Slot::SecondWeapon),
            false
        ));
        // The backpack gives room for a magazine, and stays on while that is in it.
        let inside = tile(Grid::Backpack, 3, 3);
        assert!(!drag(&mut locker, stash(8, 0), inside, false));
        assert!(drag(&mut locker, stash(1, 5), worn(Slot::Backpack), false));
        assert!(drag(&mut locker, stash(8, 0), inside, false));
        assert!(!drag(&mut locker, worn(Slot::Backpack), stash(0, 9), false));
        // Dropped nowhere, a thing stays where it was.
        assert!(!drag(
            &mut locker,
            worn(Slot::Backpack),
            (300.0, 230.0),
            false
        ));
        assert_eq!(place_of(&locker, "backpack"), Place::Worn(Slot::Backpack));
        assert!(locker.stash.missing(&locker.catalogue).is_empty());
    }
}
