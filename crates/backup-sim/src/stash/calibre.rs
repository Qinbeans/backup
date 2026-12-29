//! The calibre of a weapon, which a part can change, and what may be on it with that. Rounds of
//! another one never get into a weapon, whatever is moved in which order.

use super::{Catalogue, Id, Item, Packed, Place, Refusal, Rounds, Stash};

impl Catalogue {
    /// Whether something may be on a weapon of this calibre. A magazine with nothing in it may.
    fn suits(&self, item: &Item, calibre: Option<&str>) -> bool {
        let Some(kind) = self.kind(item) else {
            return false;
        };
        let is_empty = self.is_magazine(item) && item.count == 0;
        let has = |calibre: &str| kind.suits.iter().any(|suits| suits == calibre);
        is_empty || kind.suits.is_empty() || calibre.is_some_and(has)
    }

    fn is_magazine(&self, item: &Item) -> bool {
        let rounds = self.kind(item).and_then(|kind| kind.rounds.as_ref());
        matches!(rounds, Some(Rounds::Magazine { .. }))
    }
}

impl Stash {
    /// The calibre of a weapon with what is on it now: what a part gives it, or else its own.
    pub fn calibre<'a>(&self, weapon: Id, catalogue: &'a Catalogue) -> Option<&'a str> {
        let on = self.fitted(weapon).map(|(_, _, packed)| &packed.item);
        self.calibre_with(weapon, on, catalogue)
    }

    fn calibre_with<'a, 'b>(
        &self,
        weapon: Id,
        mut on: impl Iterator<Item = &'b Item>,
        catalogue: &'a Catalogue,
    ) -> Option<&'a str> {
        let own = self.get(weapon)?;
        let of = |item: &Item| catalogue.kind(item)?.calibre.as_deref();
        on.find_map(of).or(of(&own.item))
    }

    /// The kinds that feed a weapon as it is now, the usual one of its calibre first.
    pub fn fed_by<'a>(&self, weapon: Id, catalogue: &'a Catalogue) -> Vec<&'a str> {
        let calibre = self.calibre(weapon, catalogue);
        let kind = self.get(weapon).and_then(|p| catalogue.kind(&p.item));
        let all = kind.map_or(&[][..], |kind| &kind.fed_by).iter();
        all.filter(|kind| catalogue.suits(&catalogue.new_item(kind), calibre))
            .map(String::as_str)
            .collect()
    }

    /// Whether a weapon could have this at one of its places, in place of what is there now, and
    /// everything else on it would still suit it. `itself` is the thing, if it is somewhere yet, and
    /// `off` is what comes off.
    pub(super) fn suits_with(
        &self,
        item: &Item,
        itself: Option<Id>,
        place: Place,
        off: &[Id],
        catalogue: &Catalogue,
    ) -> Result<(), Refusal> {
        let Place::Fitted { to, .. } = place else {
            return Ok(());
        };
        let stays =
            |id, packed: &Packed| Some(id) != itself && packed.place != place && !off.contains(&id);
        let calibre = self.suit_each_other(to, stays, Some(item), catalogue)?;
        match catalogue.suits(item, calibre) {
            true => Ok(()),
            false => Err(Refusal::OtherCalibre),
        }
    }

    /// Whether everything else on a weapon would suit it, if this were gone.
    pub(super) fn suits_without(
        &self,
        id: Id,
        weapon: Id,
        catalogue: &Catalogue,
    ) -> Result<(), Refusal> {
        let stays = |other, _: &Packed| other != id;
        let suits = self.suit_each_other(weapon, stays, None, catalogue);
        suits.map(|_| ())
    }

    /// What is on a weapon that `stays` and would not suit it with this on it too.
    pub(super) fn others_not_suited(
        &self,
        weapon: Id,
        item: &Item,
        stays: impl Fn(Id) -> bool,
        catalogue: &Catalogue,
    ) -> Vec<Id> {
        let on = || self.fitted(weapon).filter(|(_, id, _)| stays(*id));
        let with = on().map(|(_, _, packed)| &packed.item).chain([item]);
        let calibre = self.calibre_with(weapon, with, catalogue);
        let others = on().filter(|(_, _, packed)| !catalogue.suits(&packed.item, calibre));
        others.map(|(_, id, _)| id).collect()
    }

    /// Something on a weapon that is for another calibre than it has.
    pub(super) fn not_suited(&self, weapon: Id, catalogue: &Catalogue) -> Option<Id> {
        let calibre = self.calibre(weapon, catalogue);
        let mut on = self.fitted(weapon);
        let other = on.find(|(_, _, packed)| !catalogue.suits(&packed.item, calibre));
        other.map(|(_, id, _)| id)
    }

    /// The calibre that a weapon would have with only what `stays` on it and `more`.
    fn suit_each_other<'a>(
        &self,
        weapon: Id,
        stays: impl Fn(Id, &Packed) -> bool,
        more: Option<&Item>,
        catalogue: &'a Catalogue,
    ) -> Result<Option<&'a str>, Refusal> {
        let on = || {
            let on = self.fitted(weapon).filter(|(_, id, p)| stays(*id, p));
            on.map(|(_, _, packed)| &packed.item)
        };
        let calibre = self.calibre_with(weapon, on().chain(more), catalogue);
        match on().find(|item| !catalogue.suits(item, calibre)) {
            None => Ok(calibre),
            Some(item) if catalogue.is_magazine(item) => Err(Refusal::LoadedWithOther),
            Some(_) => Err(Refusal::HoldsOther),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::packing::tests::{at, of};
    use super::super::{Grid, Kind, Mount, Size};
    use super::*;
    use crate::utils::rng::Rng;

    /// A rifle with a barrel that it needs and a muzzle on that. Another barrel is a wide one, which
    /// takes the same magazines, but not with the same rounds.
    fn catalogue() -> Catalogue {
        let place = |name: &str, takes: &[&str]| {
            let takes = takes.iter().map(|&kind| kind.into()).collect();
            let is_needed = name == "barrel";
            let mut mount = Mount::new(name, takes);
            mount.is_needed = is_needed;
            mount
        };
        let fed_by = ["thin magazine", "wide magazine"];
        let mut muzzle = place("muzzle", &["thin brake", "can"]);
        muzzle.terms.needs = vec![vec!["barrel".into(), "wide barrel".into()]];
        let places = vec![
            place("magazine", &fed_by),
            place("barrel", &["barrel", "wide barrel"]),
            muzzle,
        ];
        let small = |calibre: Option<&str>, suits: &[&str]| Kind {
            calibre: calibre.map(Into::into),
            suits: suits.iter().map(|&s| s.into()).collect(),
            ..of(Size::new(1, 1), Vec::new())
        };
        let loose = || Kind {
            rounds: Some(Rounds::Loose { most: 9 }),
            ..small(None, &[])
        };
        let magazine = |calibre: &str| Kind {
            rounds: Some(Rounds::Magazine {
                holds: 5,
                of: calibre.into(),
                tracer: None,
                family: "magazine".into(),
                empty: 50,
            }),
            ..small(None, &[calibre])
        };
        let rifle = Kind {
            calibre: Some("thin".into()),
            fed_by: fed_by.map(Into::into).into(),
            ..of(Size::new(3, 1), places)
        };
        Catalogue::new([
            ("rifle".into(), rifle),
            ("barrel".into(), small(None, &[])),
            ("wide barrel".into(), small(Some("wide"), &[])),
            ("thin brake".into(), small(None, &["thin"])),
            ("can".into(), small(None, &[])),
            ("thin magazine".into(), magazine("thin")),
            ("wide magazine".into(), magazine("wide")),
            ("thin".into(), loose()),
            ("wide".into(), loose()),
        ])
    }

    const ALL: [&str; 9] = [
        "rifle",
        "barrel",
        "wide barrel",
        "thin brake",
        "can",
        "thin magazine",
        "wide magazine",
        "thin",
        "wide",
    ];

    fn id(kind: &str) -> Id {
        ALL.iter().position(|other| *other == kind).unwrap() as Id
    }

    /// A rifle with its barrel, and one of everything else below it.
    fn stash(all: &Catalogue) -> Stash {
        let mut stash = Stash::new(Size::new(4, 4));
        stash.add(all.new_item(ALL[0]), at(0, 0), all).unwrap();
        for (i, kind) in (0u8..).zip(&ALL[1..]) {
            let place = at(i % 4, 1 + i / 4);
            stash.add(all.new_item(kind), place, all).unwrap();
        }
        stash.fit(id("barrel"), id("rifle"), all).unwrap();
        stash
    }

    #[test]
    fn another_barrel_takes_other_rounds() {
        let all = catalogue();
        let mut stash = stash(&all);
        let gun = id("rifle");
        let (thin, wide) = (id("thin magazine"), id("wide magazine"));
        assert_eq!(stash.calibre(gun, &all), Some("thin"));
        assert_eq!(stash.fed_by(gun, &all), ["thin magazine"]);
        assert_eq!(stash.fit(wide, gun, &all), Err(Refusal::OtherCalibre));
        stash.fit(thin, gun, &all).unwrap();
        assert_eq!(stash.fit(wide, gun, &all), Err(Refusal::OtherCalibre));

        // First the magazine has to come out, and then the barrel can be changed.
        let before = stash.clone();
        let barrel = id("wide barrel");
        let changed = stash.fit(barrel, gun, &all);
        assert_eq!(changed, Err(Refusal::LoadedWithOther));
        assert_eq!(stash, before);
        stash.put(thin, at(0, 3), &all).unwrap();
        assert_eq!(stash.fit(barrel, gun, &all), Ok(()));
        assert_eq!(stash.calibre(gun, &all), Some("wide"));
        assert_eq!(stash.fed_by(gun, &all), ["wide magazine"]);
        assert_eq!(stash.fit(thin, gun, &all), Err(Refusal::OtherCalibre));
        assert_eq!(stash.fit(wide, gun, &all), Ok(()));

        // Nor does it come off, or go away, from under that magazine.
        let refused = Err(Refusal::LoadedWithOther);
        assert_eq!(stash.put(barrel, at(3, 3), &all), refused);
        assert_eq!(stash.throw_away(barrel, &all), refused);
        assert_eq!(stash.fit(id("barrel"), gun, &all), refused);
    }

    #[test]
    fn it_is_known_what_goes_on_what() {
        let all = catalogue();
        let hosts = |kind: &str| -> Vec<_> {
            let item = all.new_item(kind);
            let hosts = all
                .hosts(&item)
                .map(|(id, mount)| (id.to_owned(), mount.name.clone()));
            hosts.collect()
        };
        let on = |place: &str| vec![("rifle".to_owned(), place.to_owned())];
        assert_eq!(hosts("can"), on("muzzle"));
        assert_eq!(
            hosts("wide magazine"),
            on("magazine"),
            "with the other barrel"
        );
        assert_eq!(hosts("rifle"), []);
        assert_eq!(hosts("wide"), []);
        assert_eq!(all.fired_by("wide").collect::<Vec<_>>(), ["rifle"]);
        assert_eq!(all.fired_by("can").count(), 0);

        let mut stash = stash(&all);
        let gun = id("rifle");
        let takes = |stash: &Stash, kind: &str| stash.takes(gun, &all.new_item(kind), None, &all);
        assert_eq!(takes(&stash, "thin magazine"), Ok(0));
        assert_eq!(takes(&stash, "wide magazine"), Err(Refusal::OtherCalibre));
        assert_eq!(takes(&stash, "wide barrel"), Ok(1), "in place of the other");
        assert_eq!(takes(&stash, "thin"), Err(Refusal::DoesNotFit));
        assert_eq!(takes(&stash, "can"), Ok(2));
        let can = all.new_item("can");
        let wrong = stash.takes_at(gun, 1, &can, None, &all);
        assert_eq!(wrong, Err(Refusal::DoesNotFit));
        stash.put(id("barrel"), at(3, 3), &all).unwrap();
        assert_eq!(takes(&stash, "can"), Err(Refusal::NothingToBeOn));
    }

    #[test]
    fn an_empty_magazine_goes_in_and_is_filled_with_what_fits() {
        let all = catalogue();
        let mut stash = stash(&all);
        let (gun, magazine) = (id("rifle"), id("wide magazine"));
        stash.set_rounds(magazine, "wide magazine", 0);
        stash.fit(magazine, gun, &all).unwrap();
        let fill = |stash: &mut Stash, kind| stash.fill(id(kind), magazine, 9, &all);
        assert_eq!(fill(&mut stash, "wide"), Err(Refusal::OtherCalibre));
        let offered = stash.rounds_for(magazine, &Default::default(), &all);
        assert_eq!(offered, [("thin".to_owned(), 9)]);
        // While it is empty, the barrel can be changed too.
        stash.fit(id("wide barrel"), gun, &all).unwrap();
        assert_eq!(fill(&mut stash, "thin"), Err(Refusal::OtherCalibre));
        assert_eq!(fill(&mut stash, "wide"), Ok(5));
        assert_eq!(
            stash.magazine_in(gun, &all).unwrap().1.kind,
            "wide magazine"
        );
    }

    #[test]
    fn a_brake_that_is_too_narrow_has_to_come_off_first() {
        let all = catalogue();
        let mut stash = stash(&all);
        let (gun, barrel) = (id("rifle"), id("wide barrel"));
        stash.fit(id("thin brake"), gun, &all).unwrap();
        assert_eq!(stash.fit(barrel, gun, &all), Err(Refusal::HoldsOther));
        // A wide one goes on either.
        stash.fit(id("can"), gun, &all).unwrap();
        assert_eq!(stash.fit(barrel, gun, &all), Ok(()));
        let narrow = stash.fit(id("thin brake"), gun, &all);
        assert_eq!(narrow, Err(Refusal::OtherCalibre));
    }

    /// Whatever is tried, what is in the rifle can be fired from it.
    #[test]
    fn no_moves_load_a_weapon_with_other_rounds() {
        let all = catalogue();
        let mut rng = Rng::new(7);
        let mut stash = stash(&all);
        let gun = id("rifle");
        let mut loaded = [0; 2];
        for _ in 0..20_000 {
            let some = rng.below(9);
            match rng.below(5) {
                0 | 1 => {
                    let _ = stash.fit(some, gun, &all);
                }
                2 => {
                    let _ = stash.empty(some, 9, &all);
                }
                3 => {
                    // Loose ones have new numbers all the time.
                    let loose: Vec<Id> = stash.things().map(|(id, _)| id).collect();
                    let from = loose[rng.below(loose.len() as u32) as usize];
                    let _ = stash.fill(from, some, 9, &all);
                }
                _ => {
                    let place = at(rng.below(4) as u8, rng.below(4) as u8);
                    let _ = stash.put(some, place, &all);
                }
            }
            for (id, packed) in stash.things() {
                assert_eq!(stash.check(id, packed.place, &all), Ok(()), "{stash:?}");
            }
            // Taken along as it is, in whatever order it was put together.
            let mut along = Stash::new(Size::new(4, 4));
            let moved = along.add_from(&stash, |_| true, &all).unwrap();
            assert_eq!(moved.len(), stash.things().count());
            assert_eq!(along.calibre(moved[&gun], &all), stash.calibre(gun, &all));
            // So that they never run out.
            for kind in ["thin", "wide"] {
                if !stash.things().any(|(_, p)| p.item.kind == kind) {
                    let _ = stash.add_anywhere(&all.new_item(kind), Grid::Stash, &all);
                }
            }
            let inside = stash
                .magazine_in(gun, &all)
                .filter(|(_, item)| item.count > 0);
            if let Some((_, magazine)) = inside {
                let calibre = stash.calibre(gun, &all).unwrap();
                assert_eq!(magazine.kind, format!("{calibre} magazine"));
                loaded[usize::from(calibre == "wide")] += 1;
            }
        }
        assert!(loaded.iter().all(|&times| times > 100), "{loaded:?}");
    }
}
