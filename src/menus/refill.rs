//! Magazines that a gun takes, but not with the rounds that are in them: emptied and loaded with its
//! own ones they fit.

use backup_sim::stash::{Id, Item, Rounds};

use crate::content::pack::calibre_name;
use crate::storage::stash::Locker;

/// The calibre to load a magazine with so that it goes into this gun. None if that would not help, or
/// if it goes there as it is. Ask only about what the gun refused.
pub fn with(locker: &Locker, magazine: &Item, gun: Id) -> Option<String> {
    let (stash, all) = (&locker.stash, &locker.catalogue);
    let family = |item: &Item| match &all.kind(item)?.rounds {
        Some(Rounds::Magazine { family, .. }) => Some(family.clone()),
        _ => None,
    };
    let own = family(magazine)?;
    let feeds = stash.fed_by(gun, all);
    let is_other = !feeds.contains(&magazine.kind.as_str());
    let mut feeds = feeds.into_iter().map(|kind| all.new_item(kind));
    let is_it = is_other && feeds.any(|item| family(&item).as_ref() == Some(&own));
    let calibre = stash.calibre(gun, all).filter(|_| is_it)?;
    Some(calibre_name(calibre).into())
}

/// What to do for that, in a few words.
pub fn how(magazine: &Item, calibre: &str) -> String {
    match magazine.count {
        0 => format!("load {calibre} into it first"),
        _ => format!("unload it, load {calibre}"),
    }
}

/// The same as a line of its own.
pub fn line(magazine: &Item, calibre: &str) -> String {
    let how = how(magazine, calibre);
    let (first, rest) = how.split_at(1);
    format!("{}{rest}", first.to_uppercase())
}

#[cfg(test)]
mod tests {
    use backup_sim::stash::{Grid, Stash};

    use super::*;
    use crate::content::{placeholders, traders};
    use crate::loot::Deed;
    use crate::menus::fits::{self, Fits};

    /// Only this gun, as it is sold.
    fn owner_of(gun: &str) -> (Locker, Id) {
        let mut locker = Locker::unsaved().unwrap();
        let all = locker.catalogue.clone();
        locker.stash = Stash::new(placeholders::STASH_SIZE);
        let item = all.new_item(gun);
        let gun = locker.stash.add_anywhere(&item, Grid::Stash, &all).unwrap();
        placeholders::fit_usual(&mut locker.stash, gun, &all).unwrap();
        (locker, gun)
    }

    #[test]
    fn traders_have_a_magazine_for_every_gun_that_takes_one() {
        for kind in placeholders::weapons() {
            let (locker, gun) = owner_of(kind);
            if placeholders::usual_magazine(kind).is_none() {
                continue;
            }
            let all = &locker.catalogue;
            let sold = traders::all().iter().flat_map(|trader| &trader.sells);
            let mut magazines = sold.map(|kind| all.new_item(kind)).filter(|item| {
                let rounds = all.kind(item).and_then(|kind| kind.rounds.as_ref());
                matches!(rounds, Some(Rounds::Magazine { .. }))
            });
            let is_for = |item: &Item| {
                let goes = fits::goes_on(&locker, item, gun);
                goes || with(&locker, item, gun).is_some()
            };
            assert!(magazines.any(|item| is_for(&item)), "{kind}");
        }
    }

    /// What the words say is what works, with everything that is sold and every gun.
    #[test]
    fn emptied_and_loaded_with_the_other_rounds_it_fits() {
        let mut done = Vec::new();
        for gun_kind in placeholders::weapons() {
            let (locker, gun) = owner_of(gun_kind);
            let all = locker.catalogue.clone();
            for kind in traders::all().iter().flat_map(|trader| &trader.sells) {
                let item = all.new_item(kind);
                let Some(calibre) = with(&locker, &item, gun) else {
                    continue;
                };
                assert!(!fits::goes_on(&locker, &item, gun), "{kind} in {gun_kind}");
                let mut stash = locker.stash.clone();
                let magazine = stash.add_anywhere(&item, Grid::Stash, &all).unwrap();
                let refused = stash.fit(magazine, gun, &all).unwrap_err();
                let words = fits::refusal(&locker, &item, None, gun, refused).unwrap();
                let says = format!("unload it, load {calibre}");
                assert!(words.ends_with(&says), "{words}");
                assert!(!Fits::of(&locker, &item).unwrap().goes_on_yours());
                let round = traders::all().iter().flat_map(|trader| &trader.sells);
                let mut round = round.filter(|kind| {
                    let loose = all.new_item(kind);
                    all.is_loose(&loose) && {
                        let feeds = stash.fed_by(gun, &all);
                        feeds.iter().any(|feeds| all.is_of(feeds, kind))
                    }
                });
                let round = round
                    .next()
                    .unwrap_or_else(|| panic!("no {calibre} is sold"));
                let rounds = all.new_item(round);
                stash.add_anywhere(&rounds, Grid::Stash, &all).unwrap();
                let own = Default::default();
                for deed in [
                    Deed::Unload {
                        id: magazine,
                        most: u16::MAX,
                    },
                    Deed::Load {
                        kind: (*round).into(),
                        to: magazine,
                        most: u16::MAX,
                    },
                    Deed::Fit {
                        id: magazine,
                        on: gun,
                    },
                ] {
                    deed.carry_out(&own, &mut stash, &all).unwrap();
                }
                let (inside, item) = stash.magazine_in(gun, &all).unwrap();
                assert!(inside == magazine && item.count > 0);
                done.push(format!("{kind} in {gun_kind} with {round}"));
            }
        }
        println!("{}", done.join("\n"));
        assert!(done.iter().any(|done| done.contains("placeholder:xrc")));
        assert!(done.iter().any(|done| done.contains("placeholder:jukebox")));
    }
}
