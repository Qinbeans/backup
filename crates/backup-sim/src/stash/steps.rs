//! The order in which to buy and fit things, so that something can go on a gun in the end.

use super::terms::{Lack, On, Whole};
use super::{Catalogue, Id, Kind, Stash};

/// What it takes to have something on a gun that cannot go there yet.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Steps {
    /// The kinds that have to go on first, one after the other, each with the number of its place.
    /// Of several that would do, each is the one with the fewest steps, and then the cheapest.
    pub first: Vec<(u8, String)>,
    /// The kinds that have to come off, since they cannot be together with it.
    pub off: Vec<(u8, String)>,
}

/// No part needs this many others one after the other, so that a circle of them is noticed.
const DEEPEST: usize = 8;

/// A gun that is being built.
#[derive(Clone)]
struct Build<'a> {
    catalogue: &'a Catalogue,
    gun: &'a Kind,
    whole: Whole<'a>,
    steps: Steps,
}

impl<'a> Build<'a> {
    fn kind(&self, kind: &str) -> Option<&'a Kind> {
        self.catalogue.0.get(kind)
    }

    fn calibre(&self) -> Option<&'a str> {
        let mut on = self.whole.on.iter();
        let brought = on.find_map(|on| self.kind(on.kind)?.calibre.as_deref());
        brought.or(self.gun.calibre.as_deref())
    }

    fn suits(&self, kind: &str) -> bool {
        let suits = self.kind(kind).map_or(&[][..], |kind| &kind.suits);
        let calibre = self.calibre();
        suits.is_empty() || suits.iter().any(|suits| Some(suits.as_str()) == calibre)
    }

    /// What would give the gun a calibre that suits this kind.
    fn barrels_for(&self, kind: &str) -> Vec<String> {
        let suits = self.kind(kind).map_or(&[][..], |kind| &kind.suits);
        let is_wanted = |calibre: Option<&str>| suits.iter().any(|suits| Some(&**suits) == calibre);
        let is_own = is_wanted(self.gun.calibre.as_deref());
        let gives = |kind: &&String| {
            let calibre = self.kind(kind).and_then(|kind| kind.calibre.as_deref());
            calibre.map_or(is_own, |calibre| is_wanted(Some(calibre)))
        };
        let changes = |takes: &&String| self.kind(takes).is_some_and(|k| k.calibre.is_some());
        let mounts = self.whole.mounts.iter();
        let mounts = mounts.filter(|mount| mount.takes.iter().any(|kind| changes(&kind)));
        let takes = mounts.flat_map(|mount| mount.takes.iter().filter(gives));
        takes.cloned().collect()
    }

    /// Put it there, and before it all that it needs. None if that cannot be.
    fn with(mut self, new: On<'a>, deep: usize) -> Option<Self> {
        if deep > DEEPEST {
            return None;
        }
        // What is there now stays until its turn, since what goes on first may not go with that.
        if let Some(lack) = self.whole.lacks(new).next() {
            return self.with_one_of(lack, new, deep);
        }
        let before = self.clone();
        self.whole.on.retain(|on| on.at != new.at);
        self.whole.on.push(new);
        if !self.suits(new.kind) {
            let barrels = self.barrels_for(new.kind);
            return before.with_one_of((&barrels, &[]), new, deep);
        }
        let mut off: Vec<_> = self.whole.rivals(new).copied().collect();
        let others = self.whole.on.iter().filter(|on| on.at != new.at);
        off.extend(others.filter(|on| !self.suits(on.kind)));
        self.whole.on.retain(|on| !off.contains(on));
        // What needs those, or what this took the place of, comes off by itself.
        self.whole.drop_lost();
        let is_on = |at: u8, kind: &str| {
            let mut on = self.whole.on.iter();
            on.any(|on| on.at == at && on.kind == kind)
        };
        let first = &self.steps.first;
        if !is_on(new.at, new.kind) || !first.iter().all(|(at, kind)| is_on(*at, kind)) {
            return None;
        }
        off.sort_unstable_by_key(|on| on.at);
        off.dedup();
        let off = off.into_iter().map(|on| (on.at, on.kind.to_owned()));
        self.steps.off.extend(off);
        Some(self)
    }

    /// The same with one of these on it before that: the one with which it takes the least in the end.
    fn with_one_of(&self, (kinds, at): Lack<'_>, new: On<'a>, deep: usize) -> Option<Self> {
        let places = (0u8..).zip(self.whole.mounts);
        let places = places.filter(|(_, mount)| at.is_empty() || at.contains(&mount.name));
        // What was put on once is not changed again, so that there is an end to it.
        let is_done = |at: u8| self.steps.first.iter().any(|(done, _)| *done == at);
        let places = places.filter(|(at, _)| *at != new.at && !is_done(*at));
        let all = places.flat_map(|(at, mount)| {
            let takes = mount.takes.iter().filter(|kind| kinds.contains(*kind));
            takes.map(move |kind| On { id: None, at, kind })
        });
        let ways = all.filter_map(|on| {
            let mut with = self.clone().with(on, deep + 1)?;
            with.steps.first.push((on.at, on.kind.to_owned()));
            with.with(new, deep)
        });
        ways.min_by_key(Self::effort)
    }

    /// How much has to be done, and then what that costs.
    fn effort(&self) -> (usize, u32) {
        let Steps { first, off } = &self.steps;
        let price = |(_, kind): &(u8, String)| self.kind(kind).map_or(0, |kind| kind.price);
        (first.len() + off.len(), first.iter().map(price).sum())
    }
}

impl Catalogue {
    /// What it takes to have a part at a place of a gun of this kind, that has these on it: each
    /// with the number of its place. None if it can never go there.
    pub fn steps<'a>(
        &'a self,
        gun: &str,
        on: impl IntoIterator<Item = (u8, &'a str)>,
        at: u8,
        part: &str,
    ) -> Option<Steps> {
        let gun = self.0.get(gun)?;
        let mount = gun.mounts.get(usize::from(at))?;
        let kind = mount.takes.iter().find(|takes| *takes == part)?;
        let on = on.into_iter().map(|(at, kind)| On { id: None, at, kind });
        let build = Build {
            catalogue: self,
            gun,
            whole: Whole {
                mounts: &gun.mounts,
                on: on.collect(),
            },
            steps: Steps::default(),
        };
        let new = On { id: None, at, kind };
        build.with(new, 0).map(|build| build.steps)
    }
}

impl Stash {
    /// The same for a gun that somebody has, as it is now.
    pub fn steps(&self, gun: Id, at: u8, part: &str, catalogue: &Catalogue) -> Option<Steps> {
        let on = self.fitted(gun);
        let on: Vec<_> = on.map(|(at, _, on)| (at, on.item.kind.clone())).collect();
        let on = on.iter().filter_map(|(at, kind)| {
            // The names in the catalogue, which live as long as that.
            let (kind, _) = catalogue.0.get_key_value(kind)?;
            Some((*at, kind.as_str()))
        });
        catalogue.steps(&self.get(gun)?.item.kind, on, at, part)
    }
}

#[cfg(test)]
mod tests {
    use super::super::packing::tests::{at, of};
    use super::super::{Grid, Mount, Place, Refusal, Size, Terms};
    use super::*;
    use crate::utils::rng::Rng;

    fn terms(needs: &[&[&str]], not_with: &[&str]) -> Terms {
        let list = |kinds: &[&str]| kinds.iter().map(|&kind| kind.into()).collect();
        Terms {
            needs: needs.iter().map(|kinds| list(kinds)).collect(),
            not_with: list(not_with),
            ..Terms::default()
        }
    }

    /// A clamp needs a plate, which cannot be with the tube stock, and the can a thread on the
    /// barrel. The two rings need each other, so neither can ever be there.
    fn catalogue() -> Catalogue {
        let place = |name: &str, takes: &[&str]| {
            Mount::new(name, takes.iter().map(|&kind| kind.into()).collect())
        };
        let mut places = vec![
            place("stock", &["tube", "clamp"]),
            place("plate", &["plate", "gold plate"]),
            place("barrel", &["smooth", "threaded"]),
            place("muzzle", &["prong", "cap"]),
            place("can", &["can"]),
            place("a", &["one ring"]),
            place("b", &["other ring"]),
        ];
        let plates = terms(&[&["gold plate", "plate"]], &[]);
        places[0].parts.insert("clamp".into(), plates);
        for plate in ["plate", "gold plate"] {
            places[1].parts.insert(plate.into(), terms(&[], &["tube"]));
        }
        places[3].terms = terms(&[&["threaded"]], &[]);
        places[4].terms = terms(&[&["prong"]], &[]);
        places[5].terms = terms(&[&["other ring"]], &[]);
        places[6].terms = terms(&[&["one ring"]], &[]);
        let all = ["tube", "clamp", "plate", "gold plate", "smooth", "threaded"];
        let all = all
            .into_iter()
            .chain(["prong", "cap", "can", "one ring", "other ring"]);
        let parts = all.map(|kind| {
            let price = if kind == "gold plate" { 900 } else { 100 };
            let part = of(Size::new(1, 1), Vec::new());
            (kind.into(), Kind { price, ..part })
        });
        let gun = ("gun".to_owned(), of(Size::new(3, 1), places));
        Catalogue::new(parts.chain([gun]))
    }

    /// A gun with these on it, and everything else beside it.
    fn with(on: &[(u8, &str)], all: &Catalogue) -> (Stash, Id) {
        let mut stash = Stash::new(Size::new(4, 4));
        let gun = stash.add(all.new_item("gun"), at(0, 0), all).unwrap();
        let parts = on.iter().map(|&(at, kind)| (at, all.new_item(kind)));
        stash.fit_all(gun, parts.collect(), all).unwrap();
        (stash, gun)
    }

    fn on(stash: &Stash, gun: Id) -> Vec<&str> {
        let mut on: Vec<_> = stash
            .fitted(gun)
            .map(|(at, _, on)| (at, &*on.item.kind))
            .collect();
        on.sort_unstable();
        on.into_iter().map(|(_, kind)| kind).collect()
    }

    #[test]
    fn what_a_part_needs_goes_on_first() {
        let all = catalogue();
        let (mut stash, gun) = with(&[(0, "tube")], &all);
        let clamp = stash.add(all.new_item("clamp"), at(0, 1), &all).unwrap();
        let plate = stash.add(all.new_item("plate"), at(1, 1), &all).unwrap();
        let clamp_there = Place::Fitted { to: gun, at: 0 };
        assert_eq!(stash.fit(clamp, gun, &all), Err(Refusal::NothingToBeOn));
        let kind = all.new_item("clamp");
        let needs = stash.needs_first(gun, 0, &kind, None, &all);
        assert_eq!(needs, [["gold plate", "plate"]]);
        // The tube has to come off for the plate, and is not taken off by itself.
        assert_eq!(stash.fit(plate, gun, &all), Err(Refusal::NotTogether));
        let tube = stash.in_the_way(gun, 1, &all.new_item("plate"), None, &all);
        assert_eq!(stash.get(tube[0]).unwrap().item.kind, "tube");
        stash.put(tube[0], at(2, 1), &all).unwrap();
        assert_eq!(stash.fit(plate, gun, &all), Ok(()));
        assert_eq!(stash.fit(clamp, gun, &all), Ok(()));
        // It is the same the other way round.
        assert_eq!(stash.fit(tube[0], gun, &all), Err(Refusal::NotTogether));
        // Another plate can take its place, and then holds the clamp.
        let gold = stash
            .add(all.new_item("gold plate"), at(3, 1), &all)
            .unwrap();
        assert_eq!(stash.fit(gold, gun, &all), Ok(()));
        assert_eq!(stash.get(clamp).unwrap().place, clamp_there);
        assert_eq!(stash.is_sound(gun, &all), Ok(()));
        // The new one alone cannot be added either.
        let more = stash.add(all.new_item("tube"), Place::Fitted { to: gun, at: 0 }, &all);
        assert!(more.is_err());
    }

    #[test]
    fn what_needs_a_part_comes_off_with_it() {
        let all = catalogue();
        let parts = [
            (4, "can"),
            (3, "prong"),
            (2, "threaded"),
            (1, "plate"),
            (0, "clamp"),
        ];
        let (mut stash, gun) = with(&parts, &all);
        let find = |stash: &Stash, kind: &str| {
            let mut all = stash.things();
            all.find(|(_, p)| p.item.kind == kind).unwrap().0
        };
        let [barrel, prong, can] = ["threaded", "prong", "can"].map(|kind| find(&stash, kind));
        assert_eq!(stash.comes_off_with(barrel, &all), [prong, can]);
        assert_eq!(stash.comes_off_with(can, &all), []);
        // Another barrel, which has no thread.
        let smooth = stash.add(all.new_item("smooth"), at(0, 1), &all).unwrap();
        let there = Place::Fitted { to: gun, at: 2 };
        assert_eq!(stash.comes_off(smooth, there, &all), Ok(vec![prong, can]));
        let mut other = stash.clone();
        assert_eq!(other.fit(smooth, gun, &all), Ok(()));
        assert_eq!(on(&other, gun), ["clamp", "plate", "smooth"]);
        assert_eq!(other.things().count(), stash.things().count());
        // Off, all three lie there, and nothing is on anything else.
        let mut other = stash.clone();
        assert_eq!(other.put(barrel, at(3, 3), &all), Ok(()));
        assert_eq!(other.get(barrel).unwrap().place, at(3, 3));
        assert_eq!(on(&other, gun), ["clamp", "plate"]);
        // What is thrown away does not take the others with it.
        let mut other = stash.clone();
        assert_eq!(other.throw_away(barrel, &all), Ok(()));
        assert_eq!(other.things().count(), stash.things().count() - 1);
        // Without room for all of them, nothing changes.
        while stash
            .add_anywhere(&all.new_item("cap"), super::super::Grid::Stash, &all)
            .is_ok()
        {}
        let caps = stash.things().find(|(_, p)| p.place == at(3, 3)).unwrap().0;
        stash.throw_away(caps, &all).unwrap();
        let before = stash.clone();
        assert_eq!(stash.check(barrel, at(3, 3), &all), Err(Refusal::NoRoom));
        assert_eq!(stash.put(barrel, at(3, 3), &all), Err(Refusal::NoRoom));
        assert_eq!(stash.fit(smooth, gun, &all), Err(Refusal::NoRoom));
        assert_eq!(stash.throw_away(barrel, &all), Err(Refusal::NoRoom));
        assert_eq!(stash, before);
    }

    #[test]
    fn it_knows_the_order_and_that_some_things_never_go_on() {
        let all = catalogue();
        let steps = |on: &[(u8, &'static str)], at, part| {
            let steps = all.steps("gun", on.iter().copied(), at, part)?;
            let names = |all: Vec<(u8, String)>| all.into_iter().map(|(_, kind)| kind).collect();
            let [first, off]: [Vec<String>; 2] = [steps.first, steps.off].map(names);
            Some((first.join(" "), off.join(" ")))
        };
        let is = |first: &str, off: &str| Some((first.to_owned(), off.to_owned()));
        assert_eq!(steps(&[], 0, "tube"), is("", ""));
        // The cheaper plate, for which the stock has to be gone already.
        assert_eq!(steps(&[(0, "tube")], 0, "clamp"), is("plate", "tube"));
        assert_eq!(steps(&[(0, "tube")], 1, "plate"), is("", "tube"));
        assert_eq!(steps(&[(2, "smooth")], 4, "can"), is("threaded prong", ""));
        assert_eq!(steps(&[(2, "threaded")], 4, "can"), is("prong", ""));
        // Neither ring can ever be there.
        assert_eq!(steps(&[], 5, "one ring"), None);
        let mut stash = Stash::new(Size::new(4, 4));
        let gun = stash.add(all.new_item("gun"), at(0, 0), &all).unwrap();
        let rings = [(5, "one ring"), (6, "other ring")].map(|(at, kind)| (at, all.new_item(kind)));
        let (_, why) = stash.fit_all(gun, rings.into(), &all).unwrap_err();
        assert_eq!(why, Refusal::NothingToBeOn);
        assert_eq!(stash.fitted(gun).count(), 0);
        assert_eq!(all.steps("gun", [], 0, "can"), None, "not at that place");
    }

    /// Whatever is moved in whatever order, the gun could be a real one and nothing is lost.
    #[test]
    fn no_moves_make_a_gun_that_cannot_be() {
        let all = catalogue();
        let mut rng = Rng::new(11);
        let mut done = [0; 2];
        for _ in 0..40 {
            let mut stash = Stash::new(Size::new(4, 3));
            let gun = stash.add(all.new_item("gun"), at(0, 0), &all).unwrap();
            for kind in [
                "tube", "clamp", "plate", "smooth", "threaded", "prong", "can",
            ] {
                let item = all.new_item(kind);
                stash.add_anywhere(&item, Grid::Stash, &all).unwrap();
            }
            let count = stash.things().count();
            for _ in 0..80 {
                let ids: Vec<_> = stash.things().map(|(id, _)| id).collect();
                let id = ids[rng.below(ids.len() as u32) as usize];
                let place = if rng.below(2) == 0 {
                    let at = rng.below(7) as u8;
                    Place::Fitted { to: gun, at }
                } else {
                    at(rng.below(4) as u8, rng.below(3) as u8)
                };
                let before = stash.clone();
                let said = stash.check(id, place, &all);
                let went = match place {
                    Place::Fitted { .. } => stash.fit_at(id, place, &all),
                    _ => stash.put(id, place, &all),
                };
                match went {
                    Ok(()) => assert_eq!(stash.get(id).unwrap().place, place),
                    Err(_) => assert_eq!(stash, before, "{said:?}"),
                }
                done[usize::from(went.is_ok())] += 1;
                assert_eq!(stash.is_sound(gun, &all), Ok(()));
                assert_eq!(stash.things().count(), count);
            }
        }
        assert!(done.iter().all(|many| *many > 200), "{done:?}");
    }
}
