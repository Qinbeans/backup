//! Loose rounds and what they go into. A magazine only ever has one kind in it, but every third round
//! can be a tracer instead.

use std::collections::BTreeSet;

use super::{Catalogue, Grid, Id, Item, Place, Refusal, Rounds, Stash};

impl Stash {
    /// How many rounds could go from loose ones to others, or into a magazine with one kind in it, and
    /// what that is then, or why none.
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
                let with = catalogue.magazine(family, &loose.kind, None);
                (*holds, with.ok_or(Refusal::DoesNotFit)?)
            }
            _ => return Err(Refusal::DoesNotFit),
        };
        if into.count > 0 && into.kind != kind {
            return Err(Refusal::OtherRounds);
        }
        if let Some(at @ Place::Fitted { .. }) = self.get(to).map(|packed| packed.place) {
            self.suits_with(&catalogue.new_item(kind), Some(to), at, &[], catalogue)?;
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
        self.fill_from(from, to, most, &BTreeSet::new(), catalogue)
    }

    /// The same. If tracers go in among others, whichever kind comes next is taken from others like
    /// them where `from` is not that, but not from those in `without`.
    pub fn fill_from(
        &mut self,
        from: Id,
        to: Id,
        most: u16,
        without: &BTreeSet<Id>,
        catalogue: &Catalogue,
    ) -> Result<u16, Refusal> {
        if let Some(kind) = self.mixes(from, to, catalogue) {
            let mut after = self.clone();
            let many = after.mix(from, to, &kind, most, without, catalogue)?;
            *self = after;
            return Ok(many);
        }
        let (many, kind) = self.fills(from, to, catalogue)?;
        let many = many.min(most);
        if let Some(into) = self.things.get_mut(&to) {
            into.item.count += many;
            into.item.kind = kind;
        }
        self.take_off(from, many);
        Ok(many)
    }

    /// So many of these loose rounds are gone.
    fn take_off(&mut self, from: Id, many: u16) {
        if let Some(loose) = self.things.get_mut(&from) {
            loose.item.count = loose.item.count.saturating_sub(many);
            if loose.item.count == 0 {
                self.things.remove(&from);
            }
        }
    }

    /// The kind that a magazine is with these loose rounds in it, if every third one is a tracer then:
    /// it is that already, or these are the tracers for what is in it.
    fn mixes(&self, from: Id, to: Id, catalogue: &Catalogue) -> Option<String> {
        let (loose, into) = (&self.get(from)?.item, &self.get(to)?.item);
        let rounds = catalogue.kind(into)?.rounds.as_ref()?;
        let Rounds::Magazine {
            of, tracer, family, ..
        } = rounds
        else {
            return None;
        };
        let kind = match tracer {
            _ if into.count == 0 => None,
            Some(tracer) => (loose.kind == *of || loose.kind == *tracer).then_some(&*into.kind),
            None => catalogue.magazine(family, of, Some(&loose.kind)),
        };
        kind.map(Into::into)
    }

    /// Put at most so many rounds into a magazine of which every third one is a tracer from now on. If
    /// there were none yet, that many of what is in it make room for them first. It may stop halfway.
    fn mix(
        &mut self,
        from: Id,
        to: Id,
        kind: &str,
        most: u16,
        without: &BTreeSet<Id>,
        catalogue: &Catalogue,
    ) -> Result<u16, Refusal> {
        let new = catalogue.new_item(kind);
        let rounds = catalogue.kind(&new).and_then(|kind| kind.rounds.as_ref());
        let rounds = rounds.ok_or(Refusal::Unknown)?;
        let packed = self.get(to).ok_or(Refusal::Unknown)?;
        let (was_mixed, mut count) = (packed.item.kind == kind, packed.item.count);
        let place = packed.place;
        let beside = match place {
            Place::Tiles { grid, .. } => Some(grid),
            _ => None,
        };
        let one = |all: &mut Self, wanted: &str| {
            let is_wanted = all.get(from).is_some_and(|p| p.item.kind == wanted);
            let from = is_wanted.then_some(from);
            let from = from.or_else(|| all.next_for(to, wanted, without));
            from.map(|from| all.take_off(from, 1))
                .ok_or(Refusal::NotInTurn)
        };
        let mut moved = 0;
        if !was_mixed {
            let own = rounds.at(0).ok_or(Refusal::Unknown)?;
            for wanted in (0..count).filter_map(|place| rounds.at(place)) {
                if wanted == own {
                    continue;
                }
                one(self, wanted)?;
                let laid = match beside {
                    Some(grid) => self.lay_out(own, 1, grid, catalogue),
                    None => self.lay_out_along(own, 1, catalogue),
                };
                if laid == 0 {
                    return Err(Refusal::NoRoom);
                }
                moved += 1;
            }
        }
        while moved < most && count < rounds.most() {
            let Some(wanted) = rounds.at(count) else {
                break;
            };
            match one(self, wanted) {
                Ok(()) => (count, moved) = (count + 1, moved + 1),
                Err(why) if moved == 0 => return Err(why),
                Err(_) => break,
            }
        }
        if moved == 0 {
            return Err(Refusal::Full);
        }
        self.set_rounds(to, kind, count);
        Ok(moved)
    }

    /// Take at most so many rounds out of a magazine. They go to others of their kind beside it,
    /// or onto free tiles. Returns how many.
    pub fn empty(&mut self, id: Id, most: u16, catalogue: &Catalogue) -> Result<u16, Refusal> {
        let packed = self.get(id).ok_or(Refusal::Unknown)?;
        let kind = catalogue.kind(&packed.item).and_then(|k| k.rounds.as_ref());
        let Some(rounds @ Rounds::Magazine { tracer, .. }) = kind else {
            return Err(Refusal::DoesNotFit);
        };
        let mut count = packed.item.count;
        let beside = match packed.place {
            Place::Tiles { grid, .. } => Some(grid),
            _ => None,
        };
        let mut left = most.min(packed.item.count);
        let mut moved = 0;
        while let Some(of) = rounds.at(count.wrapping_sub(1)).filter(|_| left > 0) {
            // With tracers among them, each is perhaps another kind than the one below it.
            let alike = if tracer.is_some() { 1 } else { left };
            let many = match beside {
                Some(grid) => self.lay_out(of, alike, grid, catalogue),
                None => self.lay_out_along(of, alike, catalogue),
            };
            if many == 0 {
                break;
            }
            (left, moved, count) = (left - many, moved + many, count - many);
            if let Some(magazine) = self.things.get_mut(&id) {
                magazine.item.count -= many;
            }
        }
        match moved {
            0 => Err(Refusal::NoRoom),
            moved => Ok(moved),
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

    /// There is this magazine in a gun from now on, or none. Returns whether it is of another
    /// kind than before, and not only with more or fewer rounds.
    pub fn set_magazine(&mut self, gun: Id, now: Option<Item>, catalogue: &Catalogue) -> bool {
        let Some(place) = self.magazine_place(gun, catalogue) else {
            return false;
        };
        let before = self.magazine_in(gun, catalogue);
        let before = before.map(|(id, item)| (id, item.kind.clone(), item.count));
        match (before, now) {
            (Some((id, kind, count)), Some(now)) => {
                self.set_rounds(id, &now.kind, now.count);
                kind != now.kind || (count == 0) != (now.count == 0)
            }
            (Some((id, ..)), None) => self.things.remove(&id).is_some(),
            (None, Some(now)) => self.add(now, place, catalogue).is_ok(),
            (None, None) => false,
        }
    }

    /// Take the round that is ready to fire out of a gun: back into its magazine, or else to
    /// the loose ones that its owner has. Without room for it, it is lost.
    pub fn unchamber(&mut self, gun: Id, round: &str, catalogue: &Catalogue) {
        let magazine = self.magazine_in(gun, catalogue).filter(|(_, item)| {
            let kind = catalogue.kind(item).and_then(|kind| kind.rounds.as_ref());
            kind.is_some_and(|kind| kind.at(item.count) == Some(round) && item.count < kind.most())
        });
        let id = magazine.map(|(id, _)| id);
        match id.and_then(|id| self.things.get_mut(&id)) {
            Some(magazine) => magazine.item.count += 1,
            None => {
                self.lay_out_along(round, 1, catalogue);
            }
        }
    }

    /// Put one loose round where one has it with them, or else onto the tiles in front of one,
    /// if there are any. Returns whether there was room for it.
    pub fn add_round(&mut self, kind: &str, in_front: bool, catalogue: &Catalogue) -> bool {
        self.lay_out_along(kind, 1, catalogue) > 0
            || in_front && self.lay_out(kind, 1, Grid::Stash, catalogue) > 0
    }

    /// The same in a pocket, or else in the backpack.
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
            let may = match self.mixes(id, magazine, catalogue) {
                Some(_) => {
                    let mut after = self.clone();
                    after.fill_from(id, magazine, 1, without, catalogue).is_ok()
                }
                None => self.fills(id, magazine, catalogue).is_ok(),
            };
            if !may {
                continue;
            }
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

    /// So many rounds are in a magazine from now on, and it is of this kind.
    pub fn set_rounds(&mut self, id: Id, kind: &str, count: u16) {
        if let Some(packed) = self.things.get_mut(&id) {
            packed.item.kind = kind.into();
            packed.item.count = count;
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
    use std::collections::BTreeMap;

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

    /// What there is of loose rounds, and in magazines, by their kinds.
    fn all_rounds(stash: &Stash, all: &Catalogue) -> BTreeMap<String, u16> {
        let mut found = BTreeMap::new();
        for (_, packed) in stash.things() {
            let kind = all.kind(&packed.item).unwrap();
            let own = [(packed.item.kind.as_str(), packed.item.count)];
            let inside = match kind.rounds.as_ref().unwrap() {
                Rounds::Loose { .. } => own.to_vec(),
                rounds => rounds.inside(packed.item.count),
            };
            for (kind, many) in inside {
                *found.entry(kind.to_owned()).or_default() += many;
            }
        }
        found
    }

    #[test]
    fn tracers_go_in_as_every_third_round_and_none_is_lost() {
        let all = catalogue();
        let mut stash = Stash::new(Size::new(8, 8));
        let magazine = stash.add(some("magazine", 4), at(0, 0), &all).unwrap();
        let glowing = stash.add(some("tracer", 6), at(3, 0), &all).unwrap();
        stash.add(some("ball", 3), at(4, 0), &all).unwrap();
        let before = all_rounds(&stash, &all);
        // One makes room for the first tracer, and then a ball comes next.
        assert_eq!(stash.fill(glowing, magazine, 1, &all), Ok(1));
        let item = |stash: &Stash| stash.get(magazine).unwrap().item.clone();
        assert_eq!(item(&stash), some("magazine of both", 4));
        assert_eq!(all_rounds(&stash, &all), before);
        assert_eq!(stash.fill(glowing, magazine, 9, &all), Ok(1), "it holds 5");
        assert_eq!(item(&stash).count, 5);
        assert_eq!(all_rounds(&stash, &all), before);
        let full = stash.fill(glowing, magazine, 9, &all);
        assert_eq!(full, Err(Refusal::Full));
        // The two on top are ball, and below them is the tracer.
        assert_eq!(stash.empty(magazine, 2, &all), Ok(2));
        assert_eq!(stash.get(glowing).unwrap().item.count, 5);
        assert_eq!(stash.empty(magazine, 9, &all), Ok(3));
        assert_eq!(stash.get(glowing).unwrap().item.count, 6);
        assert_eq!(all_rounds(&stash, &all), before);
        // Empty, it takes nothing but tracers as well.
        assert_eq!(stash.fill(glowing, magazine, 9, &all), Ok(5));
        assert_eq!(item(&stash), some("magazine of tracers", 5));
    }

    #[test]
    fn whichever_kind_comes_next_has_to_be_there() {
        let all = catalogue();
        let mut stash = Stash::new(Size::new(8, 8));
        let both = some("magazine of both", 2);
        let magazine = stash.add(both, at(0, 0), &all).unwrap();
        let balls = stash.add(some("ball", 8), at(3, 0), &all).unwrap();
        let before = stash.clone();
        let refused = Err(Refusal::NotInTurn);
        assert_eq!(stash.fill(balls, magazine, 9, &all), refused);
        assert_eq!(stash, before);
        assert_eq!(stash.rounds_for(magazine, &BTreeSet::new(), &all), []);
        let glowing = stash.add(some("tracer", 1), at(4, 0), &all).unwrap();
        // Nobody takes what they have not found yet.
        let unknown = BTreeSet::from([glowing]);
        let unseen = stash.fill_from(balls, magazine, 9, &unknown, &all);
        assert_eq!(unseen, refused);
        assert_eq!(stash.fill(balls, magazine, 9, &all), Ok(3));
        assert!(stash.get(glowing).is_none());
        // A ball costs 10 and a tracer 20, and the magazine itself 10.
        assert_eq!(all.value(&some("magazine of both", 5)), 10 + 40 + 20);
        assert_eq!(all.value(&some("magazine", 5)), 10 + 50);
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

        // What was ready to fire goes back in, if it is the same and there is room.
        let bag = Place::Worn(crate::stash::Slot::Backpack);
        stash.add(item("bag"), bag, &all).unwrap();
        stash.set_magazine(gun, Some(some("magazine of slugs", 4)), &all);
        stash.unchamber(gun, "slug", &all);
        assert_eq!(stash.magazine_in(gun, &all).unwrap().1.count, 5);
        for round in ["slug", "ball", "ball"] {
            stash.unchamber(gun, round, &all);
        }
        let loose = |kind: &str| {
            let mut things = stash.things();
            things.find(|(_, p)| p.item.kind == kind).unwrap().1.clone()
        };
        assert_eq!((loose("slug").item.count, loose("ball").item.count), (1, 2));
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
