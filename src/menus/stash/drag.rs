use std::collections::BTreeSet;

use backup_sim::stash::{Catalogue, Id, Place, Refusal, Slot, Stash};

use super::layout::{self, TILE};
use crate::menus::input::Input;

/// Seconds for which it says why something was refused.
const SAID_FOR: f32 = 2.5;

/// Something held with the mouse.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Held {
    pub id: Id,
    pub turned: bool,
    /// The tile of the thing that the pointer holds, from its top left.
    pub by: (u8, u8),
    /// Where it would go, and whether it may.
    pub over: Option<(Target, Result<(), Refusal>)>,
}

/// Where something can be let go of.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Target {
    Place(Place),
    /// Onto another thing, to be fitted to it.
    Thing(Id),
}

/// Moves things around in a stash with the mouse, and onto each other.
#[derive(Debug, Default)]
pub struct Drag {
    pub held: Option<Held>,
    /// The gun whose places are shown.
    pub selected: Option<Id>,
    /// What stays where it is.
    pub fixed: BTreeSet<Id>,
    /// Why the last thing could not go there, and the seconds for which that is still said.
    refused: Option<(Target, Refusal, f32)>,
}

impl Drag {
    /// What lies under a point.
    pub fn under(&self, point: (f32, f32), stash: &Stash, catalogue: &Catalogue) -> Option<Id> {
        let covers = |place, item| layout::area(item, place, self.selected, catalogue);
        let mut things = stash.things();
        let found = things.find(|(_, packed)| {
            covers(packed.place, &packed.item).is_some_and(|area| area.holds(point))
        });
        found.map(|(id, _)| id)
    }

    /// What is wrong with where the thing is held, or was let go of a moment ago.
    pub fn refused(&self) -> Option<(Target, Refusal)> {
        match self.held {
            Some(held) => held.over.and_then(|(to, may)| Some((to, may.err()?))),
            None => self.refused.map(|(to, why, _)| (to, why)),
        }
    }

    /// Returns whether something was moved. `delta` is the time since the last frame.
    pub fn update(
        &mut self,
        input: &Input,
        stash: &mut Stash,
        catalogue: &Catalogue,
        delta: f32,
    ) -> bool {
        let refused = self.refused.map(|(to, why, left)| (to, why, left - delta));
        self.refused = refused.filter(|(.., left)| *left > 0.0);
        if self.selected.is_none() {
            let worn = [Slot::FirstWeapon, Slot::SecondWeapon].map(Place::Worn);
            let mut things = stash.things();
            let first = things.find(|(_, packed)| worn.contains(&packed.place));
            self.selected = first.map(|(id, _)| id);
        }
        if input.click {
            self.held = self.pick_up(input.pointer, stash, catalogue);
            self.refused = None;
            let id = self.held.map(|held| held.id);
            self.selected = id
                .filter(|id| has_places(*id, stash, catalogue))
                .or(self.selected);
        }
        let Some(mut held) = self.held else {
            return false;
        };
        if input.turn {
            held.turned = !held.turned;
            held.by = (held.by.1, held.by.0);
        }
        let target = self.target(input.pointer, held, stash, catalogue);
        held.over = target.map(|to| (to, go(held.id, to, &mut stash.clone(), catalogue)));
        self.held = Some(held);
        if input.holding {
            return false;
        }
        // Let go of. What is refused is still where it was.
        self.held = None;
        let Some((to, may)) = held.over else {
            return false;
        };
        if let Err(why) = may {
            self.refused = Some((to, why, SAID_FOR));
            return false;
        }
        let before = stash.get(held.id).map(|packed| packed.place);
        if go(held.id, to, stash, catalogue).is_err() {
            return false;
        }
        if let Target::Thing(gun) = to {
            // Show what became of it.
            self.selected = Some(gun);
        }
        stash.get(held.id).map(|packed| packed.place) != before
    }

    /// Where the held thing would go. What can be fitted goes onto things that have places.
    fn target(
        &self,
        point: (f32, f32),
        held: Held,
        stash: &Stash,
        catalogue: &Catalogue,
    ) -> Option<Target> {
        let item = &stash.get(held.id)?.item;
        if catalogue.is_fitted(item) {
            let mounts = self.selected.and_then(|to| {
                let kind = catalogue.kind(&stash.get(to)?.item)?;
                let mut mounts = (0..kind.mounts.len() as u8).map(|at| (at, layout::mount(at)));
                let (at, _) = mounts.find(|(_, area)| area.holds(point))?;
                Some(Target::Place(Place::Fitted { to, at }))
            });
            let thing = self.under(point, stash, catalogue);
            let thing = thing.filter(|id| *id != held.id && has_places(*id, stash, catalogue));
            if let Some(target) = mounts.or(thing.map(Target::Thing)) {
                return Some(target);
            }
        }
        let place = layout::place(point, held.by, held.turned, stash, catalogue);
        place.map(Target::Place)
    }

    fn pick_up(&self, point: (f32, f32), stash: &Stash, catalogue: &Catalogue) -> Option<Held> {
        let under = self.under(point, stash, catalogue);
        let id = under.filter(|id| !self.fixed.contains(id))?;
        let packed = stash.get(id)?;
        let (turned, by) = match packed.place {
            Place::Worn(_) | Place::Fitted { .. } => (false, (0, 0)),
            Place::Tiles { turned, .. } => {
                let area = layout::area(&packed.item, packed.place, None, catalogue)?;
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

/// Whether something can be fitted to it.
pub fn has_places(id: Id, stash: &Stash, catalogue: &Catalogue) -> bool {
    let kind = stash.get(id).and_then(|p| catalogue.kind(&p.item));
    kind.is_some_and(|kind| !kind.mounts.is_empty())
}

fn go(id: Id, to: Target, stash: &mut Stash, catalogue: &Catalogue) -> Result<(), Refusal> {
    match to {
        Target::Thing(gun) => stash.fit(id, gun, catalogue),
        Target::Place(place @ Place::Fitted { .. }) => stash.fit_at(id, place, catalogue),
        Target::Place(place) => stash.put(id, place, catalogue),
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
        drag_with(&mut Drag::default(), locker, from, to, turn)
    }

    fn drag_with(
        drag: &mut Drag,
        locker: &mut Locker,
        from: (f32, f32),
        to: (f32, f32),
        turn: bool,
    ) -> bool {
        let mut step = |pointer, click, holding, turn| {
            let input = Input {
                pointer,
                click,
                holding,
                turn,
                ..Default::default()
            };
            drag.update(&input, &mut locker.stash, &locker.catalogue, 0.1)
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
        let mut locker = Locker::with_everything().unwrap();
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

    #[test]
    fn attachments_are_dragged_onto_guns_and_off_again() {
        let mut locker = Locker::with_everything().unwrap();
        let mut drag = Drag::default();
        let stash = |x, y| tile(Grid::Stash, x, y);
        let mut go = |locker: &mut Locker, from, to| {
            let moved = drag_with(&mut drag, locker, from, to, false);
            let refused = drag.refused().map(|(_, why)| why);
            (moved, refused, drag.selected)
        };
        let id = |locker: &Locker, kind: &str| {
            let kind = format!("placeholder:{kind}");
            let mut things = locker.stash.things();
            things.find(|(_, p)| p.item.kind == kind).unwrap().0
        };
        // The red dot onto the submachine gun, in place of its irons, which need some room.
        let smg9 = id(&locker, "smg9");
        let (dot, gun) = (stash(6, 7), stash(1, 1));
        assert_eq!(go(&mut locker, dot, gun), (true, None, Some(smg9)));
        let fitted = Place::Fitted { to: smg9, at: 0 };
        assert_eq!(place_of(&locker, "red_dot"), fitted);
        assert!(matches!(
            place_of(&locker, "smg9_irons"),
            Place::Tiles { .. }
        ));
        // The shell holder does not go there, and it says so.
        let (holder, does_not) = (stash(7, 7), Some(Refusal::DoesNotFit));
        let before = place_of(&locker, "shell_holder");
        assert_eq!(go(&mut locker, holder, gun), (false, does_not, Some(smg9)));
        assert_eq!(place_of(&locker, "shell_holder"), before);
        let bernard = id(&locker, "bernard");
        let (moved, ..) = go(&mut locker, holder, stash(2, 3));
        assert!(moved);
        assert_eq!(locker.fitted(bernard).len(), 1);
        // From the places of the selected gun it goes back to the tiles, if they are free.
        let area = layout::mount(0);
        let mount = (area.x + 3.0, area.y + 3.0);
        let taken = Some(Refusal::Taken);
        assert_eq!(
            go(&mut locker, mount, stash(3, 7)),
            (false, taken, Some(bernard))
        );
        assert_eq!(
            go(&mut locker, mount, stash(7, 7)),
            (true, None, Some(bernard))
        );
        assert_eq!(place_of(&locker, "shell_holder"), before);
        // A click on another gun shows its places, and there it can be let go of too.
        assert_eq!(go(&mut locker, gun, gun), (false, None, Some(smg9)));
        let irons = locker.stash.get(id(&locker, "smg9_irons")).unwrap();
        let irons = layout::area(&irons.item, irons.place, None, &locker.catalogue).unwrap();
        let irons = (irons.x + 3.0, irons.y + 3.0);
        assert_eq!(go(&mut locker, irons, mount), (true, None, Some(smg9)));
        assert_eq!(place_of(&locker, "smg9_irons"), fitted);
    }
}
