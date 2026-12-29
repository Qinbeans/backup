//! Rounds of several kinds in one magazine or tube, and the one that is ready to fire. The last that
//! went in is the first that comes out.

use std::collections::BTreeSet;

use super::{Catalogue, Id, Item, Kind, Place, Refusal, Rounds, Stash};
use crate::player::TUBE;

/// Kinds of loose rounds from the bottom up, with how many there are of each before another one comes.
pub type Layers = Vec<(String, u16)>;

/// So many more on top.
pub fn put_on(layers: &mut Layers, kind: &str, many: u16) {
    match layers.last_mut().filter(|(top, _)| top == kind) {
        Some((_, count)) => *count = count.saturating_add(many),
        None if many > 0 => layers.push((kind.into(), many)),
        None => {}
    }
}

/// So many of the topmost layer are gone.
pub(super) fn taken_off(layers: &mut Layers, many: u16) {
    if let Some((_, count)) = layers.last_mut() {
        *count = count.saturating_sub(many);
        if *count == 0 {
            layers.pop();
        }
    }
}

impl Catalogue {
    pub fn is_loose(&self, item: &Item) -> bool {
        let rounds = self.kind(item).and_then(|kind| kind.rounds.as_ref());
        matches!(rounds, Some(Rounds::Loose { .. }))
    }

    /// Whether it is a gun with a tube.
    pub fn has_tube(&self, item: &Item) -> bool {
        self.kind(item)
            .is_some_and(|kind| kind.shells > 0 && !kind.fed_by.is_empty())
    }

    /// Whether it is a magazine, or has a tube.
    pub fn can_be_filled(&self, item: &Item) -> bool {
        let rounds = self.kind(item).and_then(|kind| kind.rounds.as_ref());
        matches!(rounds, Some(Rounds::Magazine { .. })) || self.has_tube(item)
    }

    /// Whether two kinds of magazine have rounds of the same calibre in them.
    pub(super) fn are_alike(&self, one: &str, other: &str) -> bool {
        let suits = |kind: &str| self.0.get(kind).map(|kind| &kind.suits);
        suits(one) == suits(other)
    }

    /// What is in a magazine or a tube.
    pub fn layers(&self, item: &Item) -> Layers {
        let rounds = self.kind(item).and_then(|kind| kind.rounds.as_ref());
        match rounds {
            Some(Rounds::Magazine { of, .. }) if item.layers.is_empty() && item.count > 0 => {
                vec![(of.clone(), item.count)]
            }
            _ => item.layers.clone(),
        }
    }

    /// The same magazine or gun with these in it. None if they do not go in there together, or if there
    /// are more than there is room for.
    pub fn filled(&self, item: &Item, with: Layers) -> Option<Item> {
        let known = self.kind(item)?;
        let mut layers = Layers::new();
        for (kind, many) in with {
            put_on(&mut layers, &kind, many);
        }
        let all = layers.iter().map(|(_, many)| u32::from(*many)).sum::<u32>();
        let most = match &known.rounds {
            Some(Rounds::Magazine { holds, .. }) => *holds,
            _ if self.has_tube(item) => TUBE as u16,
            _ => return None,
        };
        let count = u16::try_from(all).ok().filter(|count| *count <= most)?;
        let mut filled = Item {
            count,
            ..item.clone()
        };
        let Some(Rounds::Magazine { family, .. }) = &known.rounds else {
            let goes = |(kind, _): &(String, u16)| known.fed_by.contains(kind);
            filled.layers = layers;
            return filled.layers.iter().all(goes).then_some(filled);
        };
        let mut kinds = layers.iter().map(|(kind, _)| self.magazine(family, kind));
        if let Some(bottom) = kinds.next() {
            let bottom = bottom?;
            if !kinds.all(|kind| kind.is_some_and(|kind| self.are_alike(kind, bottom))) {
                return None;
            }
            filled.kind = bottom.into();
        }
        // One kind is in the kind of the magazine already.
        filled.layers = if layers.len() > 1 {
            layers
        } else {
            Layers::new()
        };
        Some(filled)
    }

    /// The same gun with this round ready to fire, or none. None if it never fires that.
    pub fn chambered(&self, gun: &Item, round: Option<String>) -> Option<Item> {
        let fed_by = &self.kind(gun)?.fed_by;
        let fires = |round: &String| fed_by.iter().any(|feeds| self.is_of(feeds, round));
        let goes = round.as_ref().is_none_or(fires);
        goes.then(|| Item {
            chamber: round,
            ..gun.clone()
        })
    }

    /// The loose rounds in something and in its chamber, with how many there are of each.
    pub(super) fn loose_in(&self, item: &Item) -> impl Iterator<Item = (&Kind, u16)> {
        let chamber = item.chamber.clone().map(|kind| (kind, 1));
        let all = self.layers(item).into_iter().chain(chamber);
        all.filter_map(|(kind, count)| Some((self.0.get(&kind)?, count)))
    }
}

impl Stash {
    /// How many shells go into the tube of a gun with what is on it, if it has one.
    pub fn tube(&self, gun: Id, catalogue: &Catalogue) -> Option<u16> {
        let item = &self.get(gun)?.item;
        let own = catalogue.kind(item)?.shells;
        let on = self.fitted(gun);
        let more = on.filter_map(|(_, _, on)| Some(catalogue.kind(&on.item)?.shells));
        let has_tube = catalogue.has_tube(item);
        has_tube.then(|| more.fold(own, u16::saturating_add))
    }

    /// Whether a gun fires this kind of loose rounds as it is now.
    pub(super) fn fires(&self, gun: Id, round: &str, catalogue: &Catalogue) -> bool {
        let fed_by = self.fed_by(gun, catalogue);
        fed_by.iter().any(|feeds| catalogue.is_of(feeds, round))
    }

    fn chambers(&self, from: Id, gun: Id, catalogue: &Catalogue) -> Result<(), Refusal> {
        let loose = &self.get(from).ok_or(Refusal::Unknown)?.item;
        let packed = self.get(gun).ok_or(Refusal::Unknown)?;
        if !catalogue.is_loose(loose) || !self.fires(gun, &loose.kind, catalogue) {
            return Err(Refusal::DoesNotFit);
        }
        match packed.item.chamber {
            Some(_) => Err(Refusal::Chambered),
            None => Ok(()),
        }
    }

    /// One of these loose rounds is ready to fire in a gun from now on.
    pub fn chamber(&mut self, from: Id, gun: Id, catalogue: &Catalogue) -> Result<(), Refusal> {
        self.chambers(from, gun, catalogue)?;
        let round = self.get(from).map(|packed| packed.item.kind.clone());
        let packed = self.things.get_mut(&gun).ok_or(Refusal::Unknown)?;
        packed.item.chamber = round;
        self.take_off(from, 1);
        Ok(())
    }

    /// The kinds of loose rounds that could go into the chamber of a gun now, and how many there are of
    /// each. Those in `without` do not count.
    pub fn rounds_to_chamber(
        &self,
        gun: Id,
        without: &BTreeSet<Id>,
        catalogue: &Catalogue,
    ) -> Layers {
        self.loose_that(without, |from| self.chambers(from, gun, catalogue).is_ok())
    }

    /// Take the round that is ready to fire out of a gun. It goes where [`Self::empty`] says.
    pub fn clear(&mut self, gun: Id, catalogue: &Catalogue) -> Result<(), Refusal> {
        let round = self.get(gun).ok_or(Refusal::Unknown)?.item.chamber.clone();
        let round = round.ok_or(Refusal::Empty)?;
        if self.lay_beside(gun, &round, 1, catalogue) == 0 {
            return Err(Refusal::NoRoom);
        }
        if let Some(packed) = self.things.get_mut(&gun) {
            packed.item.chamber = None;
        }
        Ok(())
    }

    /// This is ready to fire in a gun from now on, or nothing.
    pub fn set_chamber(&mut self, gun: Id, round: Option<String>) {
        if let Some(packed) = self.things.get_mut(&gun) {
            packed.item.chamber = round;
        }
    }

    /// What a gun is fed from: its magazine, or itself if it has a tube.
    fn feeds(&self, gun: Id, catalogue: &Catalogue) -> Option<Id> {
        let magazine = self.magazine_in(gun, catalogue).map(|(id, _)| id);
        let own = self.get(gun)?;
        magazine.or(catalogue.has_tube(&own.item).then_some(gun))
    }

    /// Have the next round in a gun ready to fire, if there is none.
    pub fn make_ready(&mut self, gun: Id, catalogue: &Catalogue) {
        let is_ready = |packed: &super::Packed| packed.item.chamber.is_some();
        if self.get(gun).is_none_or(is_ready) {
            return;
        }
        let Some(from) = self.feeds(gun, catalogue) else {
            return;
        };
        let Some(before) = self.get(from).map(|packed| packed.item.clone()) else {
            return;
        };
        let mut layers = catalogue.layers(&before);
        let Some((round, _)) = layers.last().cloned() else {
            return;
        };
        taken_off(&mut layers, 1);
        if let Some(fewer) = catalogue.filled(&before, layers) {
            self.set_loaded(from, fewer);
            if let Some(packed) = self.things.get_mut(&gun) {
                packed.item.chamber = Some(round);
            }
        }
    }

    /// Put the round that is ready to fire back on top of the others that a gun is fed with. If they
    /// are full, or there is no magazine in it, it stays where it is.
    pub fn make_safe(&mut self, gun: Id, catalogue: &Catalogue) {
        let round = self.get(gun).and_then(|packed| packed.item.chamber.clone());
        let Some((round, into)) = round.zip(self.feeds(gun, catalogue)) else {
            return;
        };
        let most = match into == gun {
            true => self.tube(gun, catalogue),
            false => self.get(into).and_then(|p| catalogue.most(&p.item)),
        };
        let before = self.get(into).map(|packed| packed.item.clone());
        let Some(before) = before.filter(|item| Some(item.count) < most) else {
            return;
        };
        let mut layers = catalogue.layers(&before);
        put_on(&mut layers, &round, 1);
        if let Some(more) = catalogue.filled(&before, layers) {
            self.set_loaded(into, more);
            if let Some(packed) = self.things.get_mut(&gun) {
                packed.item.chamber = None;
            }
        }
    }

    /// Whether moving something can change how much goes into a gun, or what it fires.
    pub(super) fn lets_out(&self, id: Id, from: Place, to: Place, catalogue: &Catalogue) -> bool {
        let is_on = |place| matches!(place, Place::Fitted { .. });
        let kind = self.get(id).and_then(|packed| catalogue.kind(&packed.item));
        (is_on(from) || is_on(to))
            && kind.is_some_and(|kind| kind.shells > 0 || kind.calibre.is_some())
    }

    /// What has no room any more in a tube, or is not for the calibre of its gun, comes out of it. If
    /// there is no room for that anywhere, it is refused, and only some of it may be out.
    pub(super) fn let_out(&mut self, catalogue: &Catalogue) -> Result<(), Refusal> {
        let loaded = |item: &Item| item.chamber.is_some() || catalogue.has_tube(item);
        let guns = self.things().filter(|(_, packed)| loaded(&packed.item));
        let guns: Vec<Id> = guns.map(|(id, _)| id).collect();
        for gun in guns {
            let Some(item) = self.get(gun).map(|packed| packed.item.clone()) else {
                continue;
            };
            let holds = self.tube(gun, catalogue).unwrap_or(u16::MAX);
            let mut over = item.count.saturating_sub(holds);
            while over > 0 {
                over -= self.empty(gun, over, catalogue)?;
            }
            let round = item.chamber.as_deref();
            if round.is_some_and(|round| !self.fires(gun, round, catalogue)) {
                self.clear(gun, catalogue)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::super::packing::tests::{at, catalogue, item, tiles};
    use super::super::{Grid, Size, Slot};
    use super::*;
    use crate::utils::rng::Rng;

    fn some(kind: &str, count: u16) -> Item {
        Item {
            count,
            ..item(kind)
        }
    }

    fn layers(of: &[(&str, u16)]) -> Layers {
        of.iter()
            .map(|(kind, many)| ((*kind).into(), *many))
            .collect()
    }

    /// What there is of rounds, wherever they are, by their kinds.
    fn all_rounds(stash: &Stash, all: &Catalogue) -> BTreeMap<String, u16> {
        let mut found = BTreeMap::new();
        for (_, packed) in stash.things() {
            let own = (packed.item.kind.clone(), packed.item.count);
            let own = Some(own).filter(|_| all.is_loose(&packed.item));
            let chamber = packed.item.chamber.clone().map(|kind| (kind, 1));
            let inside = all.layers(&packed.item).into_iter();
            for (kind, many) in inside.chain(own).chain(chamber) {
                *found.entry(kind).or_default() += many;
            }
        }
        found
    }

    #[test]
    fn the_last_in_is_the_first_out() {
        let all = catalogue();
        let mut stash = Stash::new(Size::new(8, 8));
        let magazine = stash.add(some("magazine", 0), at(0, 0), &all).unwrap();
        let balls = stash.add(some("ball", 8), at(3, 0), &all).unwrap();
        let glowing = stash.add(some("tracer", 4), at(4, 0), &all).unwrap();
        for (from, many) in [(balls, 2), (glowing, 1), (balls, 1)] {
            assert_eq!(stash.fill(from, magazine, many, &all), Ok(many));
        }
        let inside = |stash: &Stash| all.layers(&stash.get(magazine).unwrap().item);
        assert_eq!(
            inside(&stash),
            layers(&[("ball", 2), ("tracer", 1), ("ball", 1)])
        );
        // A ball costs 10 and a tracer 20, and the magazine itself 10.
        assert_eq!(stash.value(magazine, &all), 10 + 30 + 20);
        assert_eq!(stash.empty(magazine, 2, &all), Ok(2));
        assert_eq!(
            (inside(&stash), stash.get(glowing).unwrap().item.count),
            (layers(&[("ball", 2)]), 4)
        );
        // It is like one that never had others in it.
        assert_eq!(stash.get(magazine).unwrap().item, some("magazine", 2));
        assert_eq!(stash.empty(magazine, 9, &all), Ok(2));
        assert_eq!(stash.empty(magazine, 9, &all), Err(Refusal::Empty));
        // Whatever goes in first tells what kind of magazine it is.
        stash.fill(glowing, magazine, 1, &all).unwrap();
        assert_eq!(stash.fill(balls, magazine, 9, &all), Ok(4), "it holds 5");
        let item = &stash.get(magazine).unwrap().item;
        assert_eq!(item.kind, "magazine of tracers");
        assert_eq!(item.layers, layers(&[("tracer", 1), ("ball", 4)]));
    }

    #[test]
    fn a_tube_is_loaded_and_unloaded_and_the_chamber_holds_one_more() {
        let all = catalogue();
        let mut stash = Stash::new(Size::new(12, 8));
        let gun = stash.add(item("shotgun"), at(0, 0), &all).unwrap();
        let slugs = stash.add(some("slug", 6), at(5, 0), &all).unwrap();
        let there = |stash: &Stash| stash.get(gun).unwrap().item.clone();
        assert_eq!(there(&stash).layers, layers(&[("ball", 4)]), "as it comes");
        assert_eq!(stash.fill(slugs, gun, 1, &all), Err(Refusal::Full));
        stash.chamber(slugs, gun, &all).unwrap();
        assert_eq!(there(&stash).chamber.as_deref(), Some("slug"));
        let again = stash.chamber(slugs, gun, &all);
        assert_eq!(again, Err(Refusal::Chambered));
        assert_eq!(stash.empty(gun, 3, &all), Ok(3));
        assert_eq!(stash.fill(slugs, gun, 9, &all), Ok(3));
        assert_eq!(there(&stash).layers, layers(&[("ball", 1), ("slug", 3)]));
        let before = all_rounds(&stash, &all);
        stash.make_safe(gun, &all);
        assert!(there(&stash).chamber.is_some(), "the tube is full");
        stash.clear(gun, &all).unwrap();
        assert_eq!(stash.clear(gun, &all), Err(Refusal::Empty));
        stash.make_ready(gun, &all);
        assert_eq!(
            (there(&stash).count, there(&stash).chamber.as_deref()),
            (3, Some("slug"))
        );
        stash.make_safe(gun, &all);
        assert_eq!((there(&stash).count, there(&stash).chamber), (4, None));
        assert_eq!(all_rounds(&stash, &all), before);
        let glowing = stash.add(some("tracer", 1), at(6, 0), &all).unwrap();
        assert_eq!(stash.chamber(glowing, gun, &all), Err(Refusal::DoesNotFit));
    }

    #[test]
    fn a_shorter_tube_lets_out_what_has_no_room_or_is_refused() {
        let all = catalogue();
        let mut stash = Stash::new(Size::new(6, 2));
        let gun = stash.add(item("shotgun"), at(0, 0), &all).unwrap();
        let long = stash.add(item("long tube"), at(4, 0), &all).unwrap();
        stash.fit(long, gun, &all).unwrap();
        let slugs = stash.add(some("slug", 2), at(4, 0), &all).unwrap();
        assert_eq!(stash.fill(slugs, gun, 9, &all), Ok(2));
        let more = [(4, 0), (5, 0), (4, 1)];
        let more = more.map(|(x, y)| stash.add(some("ball", 8), at(x, y), &all).unwrap());
        let before = stash.clone();
        // There is room for the tube, but not for the slugs.
        assert_eq!(stash.put(long, at(5, 1), &all), Err(Refusal::NoRoom));
        assert_eq!(stash, before);
        stash.throw_away(more[0], &all).unwrap();
        stash.put(long, at(5, 1), &all).unwrap();
        let item = &stash.get(gun).unwrap().item;
        assert_eq!((item.count, &item.layers), (4, &layers(&[("ball", 4)])));
        assert_eq!(all_rounds(&stash, &all)["slug"], 2);
    }

    /// Whatever is done in whichever order, no round is lost and none is there twice.
    #[test]
    fn no_round_is_lost_or_doubled() {
        let all = catalogue();
        let mut stash = Stash::new(Size::new(9, 4));
        let mut ids = Vec::new();
        let bag = Place::Worn(Slot::Backpack);
        stash.add(item("bag"), bag, &all).unwrap();
        for (kind, count, place) in [
            ("shotgun", 4, at(0, 0)),
            ("fed gun", 0, Place::Worn(Slot::FirstWeapon)),
            ("long tube", 0, at(0, 2)),
            ("magazine", 5, at(4, 0)),
            ("magazine of slugs", 3, tiles(Grid::Backpack, 0, 0, false)),
            ("ball", 7, at(5, 0)),
            ("slug", 5, tiles(Grid::Backpack, 1, 0, false)),
            ("tracer", 6, at(6, 0)),
        ] {
            ids.push(stash.add(some(kind, count), place, &all).unwrap());
        }
        let before = all_rounds(&stash, &all);
        let mut rng = Rng::new(7);
        let mut done = [0; 7];
        for _ in 0..6000 {
            let loose: Vec<Id> = stash.things().map(|(id, _)| id).collect();
            let mut one = |of: &[Id]| of[rng.below(of.len() as u32) as usize];
            let (a, b) = (one(&loose), one(&ids[..5]));
            let (what, many) = (one(&[0, 1, 2, 3, 4, 5, 6]), one(&[1, 2, 9]) as u16);
            let (x, y) = (one(&[0, 3, 5, 7]) as u8, one(&[0, 1, 2]) as u8);
            let then = stash.clone();
            let result = match what {
                0 => stash.fill(a, b, many, &all).map(|_| ()),
                1 => stash.empty(b, many, &all).map(|_| ()),
                2 => stash.chamber(a, b, &all),
                3 => stash.clear(b, &all),
                4 => stash.fit(a, b, &all),
                5 => stash.put(a, at(x, y), &all),
                _ => {
                    stash.make_safe(b, &all);
                    stash.make_ready(b, &all);
                    Ok(())
                }
            };
            match result {
                Ok(()) => done[what as usize] += 1,
                Err(_) => assert_eq!(stash, then, "{what}"),
            }
            assert_eq!(all_rounds(&stash, &all), before, "{what}");
        }
        assert!(done.iter().all(|done| *done > 10), "{done:?}");
    }
}
