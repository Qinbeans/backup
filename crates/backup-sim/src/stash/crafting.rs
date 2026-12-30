//! Making things at home out of others, which are used up.

use std::collections::BTreeSet;

use super::{Catalogue, Grid, Id, Kind, Place, Stash};

/// How something is made. Each is made once, and stays made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recipe {
    pub id: String,
    /// The kinds that are used up, and how many of each.
    pub needs: Vec<(String, u16)>,
    /// The crafting level that it takes.
    pub level: u8,
    /// The recipe that has to be made before.
    pub after: Option<String>,
    pub gives: Gives,
}

/// What there is once it is made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gives {
    /// So many rows of tiles at home, in all.
    Rows(u8),
    /// The range is open. That it was made is all there is of it here.
    Range,
    /// The gunbench is there, and the same goes for it.
    Gunbench,
    /// So does it for the radio, without which nobody deals with other players.
    Radio,
}

/// Why something cannot be made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unmade {
    /// It is there already.
    Done,
    /// Something else has to be made first.
    TooEarly,
    /// It takes a higher crafting level.
    TooHard,
    /// There is not enough of something.
    Missing,
}

impl Kind {
    /// Whether it can be used up to make something: nothing is lost with it that is on it or in
    /// it.
    pub fn is_material(&self) -> bool {
        let is_plain = self.rounds.is_none() && self.lasts.is_none();
        is_plain && self.holds.is_none() && self.mounts.is_empty()
    }
}

impl Stash {
    /// What could be used up of a kind: first what lies at home, and then what its owner has in
    /// the backpack and in pockets.
    fn materials(&self, kind: &str) -> impl Iterator<Item = Id> {
        let [backpack, vest] = Grid::CARRIED;
        let grids = [Grid::Stash, backpack, vest].into_iter();
        grids.flat_map(move |wanted| {
            let things = self.things().filter(move |(_, packed)| {
                let lies = matches!(packed.place, Place::Tiles { grid, .. } if grid == wanted);
                lies && packed.item.kind == kind
            });
            things.map(|(id, _)| id)
        })
    }

    /// How many of a kind could be used up.
    pub fn to_use(&self, kind: &str) -> usize {
        self.materials(kind).count()
    }

    /// Whether something can be made by somebody with this crafting level, who has `made` the
    /// others before, or why not.
    pub fn can_make(
        &self,
        recipe: &Recipe,
        made: &BTreeSet<String>,
        level: u8,
    ) -> Result<(), Unmade> {
        if made.contains(&recipe.id) {
            return Err(Unmade::Done);
        }
        if recipe.after.as_ref().is_some_and(|id| !made.contains(id)) {
            return Err(Unmade::TooEarly);
        }
        if level < recipe.level {
            return Err(Unmade::TooHard);
        }
        let mut needs = recipe.needs.iter();
        if needs.any(|(kind, count)| self.to_use(kind) < usize::from(*count)) {
            return Err(Unmade::Missing);
        }
        Ok(())
    }

    /// Make it, and use up what it needs. If it is refused, nothing changes.
    pub fn make(
        &mut self,
        recipe: &Recipe,
        made: &mut BTreeSet<String>,
        level: u8,
        catalogue: &Catalogue,
    ) -> Result<(), Unmade> {
        self.can_make(recipe, made, level)?;
        let mut after = self.clone();
        for (kind, count) in &recipe.needs {
            let used: Vec<Id> = after.materials(kind).take(usize::from(*count)).collect();
            for id in used {
                let gone = after.use_up(id, catalogue);
                gone.map_err(|_| Unmade::Missing)?;
            }
        }
        match recipe.gives {
            Gives::Rows(rows) => after.grow(rows),
            Gives::Range | Gives::Gunbench | Gives::Radio => {}
        }
        made.insert(recipe.id.clone());
        *self = after;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::super::packing::tests::{at, catalogue, item, tiles};
    use super::super::{Size, Slot};
    use super::*;

    fn shelf() -> Recipe {
        Recipe {
            id: "shelf".into(),
            needs: vec![("dot".into(), 2), ("irons".into(), 1)],
            level: 4,
            after: None,
            gives: Gives::Rows(6),
        }
    }

    /// Two dots, one of them in the backpack, and irons, which are on a gun.
    fn stash() -> (Stash, Id) {
        let all = catalogue();
        let mut stash = Stash::new(Size::new(8, 5));
        let bag = Place::Worn(Slot::Backpack);
        stash.add(item("bag"), bag, &all).unwrap();
        let inside = tiles(Grid::Backpack, 1, 1, false);
        stash.add(item("dot"), inside, &all).unwrap();
        stash.add(item("dot"), at(7, 4), &all).unwrap();
        let gun = stash.add(item("gun"), at(0, 0), &all).unwrap();
        let irons = stash.add(item("irons"), at(0, 4), &all).unwrap();
        stash.fit(irons, gun, &all).unwrap();
        (stash, irons)
    }

    #[test]
    fn it_takes_what_it_needs_and_gives_room_once() {
        let all = catalogue();
        let (mut stash, irons) = stash();
        let mut made = BTreeSet::new();
        let before = stash.clone();
        // What is on a gun stays there.
        assert_eq!(stash.to_use("irons"), 0);
        let missing = stash.make(&shelf(), &mut made, 4, &all);
        assert_eq!(missing, Err(Unmade::Missing));
        assert_eq!((&stash, made.len()), (&before, 0));

        stash.put(irons, at(0, 4), &all).unwrap();
        let before = stash.clone();
        let hard = stash.make(&shelf(), &mut made, 3, &all);
        assert_eq!((hard, &stash), (Err(Unmade::TooHard), &before));
        assert_eq!(stash.make(&shelf(), &mut made, 4, &all), Ok(()));
        assert_eq!((stash.to_use("dot"), stash.to_use("irons")), (0, 0));
        assert_eq!(stash.room(Grid::Stash, &all), Size::new(8, 6));
        // The rest is where it was.
        let kept = |stash: &Stash| {
            let kept = stash.things().filter(|(_, p)| p.item.kind == "gun");
            kept.map(|(id, p)| (id, p.clone())).collect::<Vec<_>>()
        };
        assert_eq!(kept(&stash), kept(&before));
        assert_eq!(stash.things().count(), 2);
        let again = stash.make(&shelf(), &mut made, 10, &all);
        assert_eq!(again, Err(Unmade::Done));
    }

    #[test]
    fn what_lies_at_home_goes_first() {
        let all = catalogue();
        let (mut stash, _) = stash();
        let one = Recipe {
            needs: vec![("dot".into(), 1)],
            ..shelf()
        };
        stash.make(&one, &mut BTreeSet::new(), 4, &all).unwrap();
        let mut left = stash.things().filter(|(_, p)| p.item.kind == "dot");
        let inside = tiles(Grid::Backpack, 1, 1, false);
        assert_eq!(left.next().unwrap().1.place, inside);
    }

    #[test]
    fn one_after_the_other_and_never_smaller() {
        let all = catalogue();
        let mut stash = Stash::new(Size::new(8, 7));
        let mut made = BTreeSet::new();
        let free = Recipe {
            needs: Vec::new(),
            ..shelf()
        };
        let next = Recipe {
            id: "locker".into(),
            after: Some("shelf".into()),
            gives: Gives::Rows(9),
            ..free.clone()
        };
        let early = stash.make(&next, &mut made, 10, &all);
        assert_eq!(early, Err(Unmade::TooEarly));
        stash.make(&free, &mut made, 10, &all).unwrap();
        assert_eq!(stash.room(Grid::Stash, &all).high, 7, "it was larger");
        stash.make(&next, &mut made, 10, &all).unwrap();
        assert_eq!(stash.room(Grid::Stash, &all).high, 9);
    }

    #[test]
    fn the_range_takes_its_materials_once_and_no_room() {
        let all = catalogue();
        let (mut stash, _) = stash();
        let mut made = BTreeSet::new();
        let range = Recipe {
            id: "range".into(),
            needs: vec![("dot".into(), 1)],
            gives: Gives::Range,
            ..shelf()
        };
        let room = stash.room(Grid::Stash, &all);
        assert_eq!(stash.make(&range, &mut made, 4, &all), Ok(()));
        assert_eq!(stash.make(&range, &mut made, 4, &all), Err(Unmade::Done));
        assert_eq!(stash.to_use("dot"), 1);
        assert_eq!(stash.room(Grid::Stash, &all), room);
    }

    #[test]
    fn only_plain_things_are_materials() {
        let all = catalogue();
        let is = |kind: &str| all.kind(&item(kind)).unwrap().is_material();
        assert!(is("dot") && is("irons"));
        for kind in ["gun", "bag", "ball", "magazine"] {
            assert!(!is(kind), "{kind}");
        }
    }
}
