//! Building a gun as it is wanted: every part at once, and either all of it or nothing.

use std::collections::{BTreeMap, BTreeSet};

use super::terms::{On, Whole};
use super::{Catalogue, Id, Item, Packed, Place, Refusal, Rounds, Stash};

/// The kinds that are on a gun, each by the number of its place.
pub type Fitted = BTreeMap<u8, String>;

/// Where a part comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    /// It is on that gun already, or lies somewhere.
    Own(Id),
    New(Item),
}

impl Catalogue {
    /// The same with only those parts for a gun of this kind that `is_there` says.
    pub fn with_only(&self, gun: &str, is_there: impl Fn(&str) -> bool) -> Self {
        let mut all = self.clone();
        for mount in all.0.get_mut(gun).into_iter().flat_map(|k| &mut k.mounts) {
            mount.takes.retain(|kind| is_there(kind));
        }
        all
    }

    /// What is on a gun of this kind once this part is there: what it needs goes on before it, and what
    /// is in its way or cannot stay comes off. None if it can never go there.
    pub fn with_part(&self, gun: &str, on: &Fitted, at: u8, part: &str) -> Option<Fitted> {
        let on_now = on.iter().map(|(at, kind)| (*at, kind.as_str()));
        let steps = self.steps(gun, on_now, at, part)?;
        let mut on = on.clone();
        for (at, kind) in &steps.off {
            // Something that goes on first may have its place by now.
            on.retain(|there, is| (there, &*is) != (at, kind));
        }
        on.extend(steps.first);
        on.insert(at, part.into());
        let on = self.that_stay(gun, on);
        (on.get(&at).map(String::as_str) == Some(part)).then_some(on)
    }

    /// The same once nothing is at a place.
    pub fn without_part(&self, gun: &str, on: &Fitted, at: u8) -> Fitted {
        let mut on = on.clone();
        on.remove(&at);
        self.that_stay(gun, on)
    }

    /// Whether a part, or the rounds in a magazine, are for the calibre that a gun of this kind has with
    /// these on it.
    pub fn suits_with(&self, gun: &str, on: &Fitted, item: &Item) -> bool {
        let brought = on
            .values()
            .find_map(|kind| self.0.get(kind)?.calibre.as_deref());
        let own = || self.0.get(gun)?.calibre.as_deref();
        let calibre = brought.or_else(own);
        let suits = self.kind(item).map_or(&[][..], |kind| &kind.suits);
        suits.is_empty() || suits.iter().any(|one| Some(&**one) == calibre)
    }

    /// The magazine that this is, whatever it is loaded with.
    pub fn family(&self, kind: &str) -> Option<&str> {
        match &self.0.get(kind)?.rounds {
            Some(Rounds::Magazine { family, .. }) => Some(family),
            _ => None,
        }
    }

    /// Any kind that is this magazine with something in it.
    pub fn one_of_family(&self, wanted: &str) -> Option<&str> {
        let mut kinds = self.0.keys();
        let kind = kinds.find(|kind| self.family(kind) == Some(wanted));
        kind.map(String::as_str)
    }

    /// Those that have all that they need, and are for the calibre that the gun has with them.
    fn that_stay(&self, gun: &str, on: Fitted) -> Fitted {
        let Some(gun) = self.0.get(gun) else {
            return on;
        };
        let all = on.iter().map(|(at, kind)| On {
            id: None,
            at: *at,
            kind,
        });
        let mut whole = Whole {
            mounts: &gun.mounts,
            on: all.collect(),
        };
        loop {
            whole.drop_lost();
            let kinds = whole.on.iter().filter_map(|on| self.0.get(on.kind));
            let brought = kinds.clone().find_map(|kind| kind.calibre.as_deref());
            let calibre = brought.or(gun.calibre.as_deref());
            let suits = |on: &On| {
                let suits = self.0.get(on.kind).map_or(&[][..], |kind| &kind.suits);
                suits.is_empty() || suits.iter().any(|one| Some(&**one) == calibre)
            };
            let before = whole.on.len();
            whole.on.retain(suits);
            if whole.on.len() == before {
                break;
            }
        }
        let on = whole.on.iter().map(|on| (on.at, on.kind.to_owned()));
        on.collect()
    }
}

impl Stash {
    /// Have exactly these on a gun, each at the place with its number. Everything else that is on it is
    /// laid down, with the rounds that are in it. Returns what that is. If it is refused, nothing
    /// changes.
    pub fn rebuild(
        &mut self,
        gun: Id,
        parts: Vec<(u8, Source)>,
        catalogue: &Catalogue,
    ) -> Result<Vec<Id>, Refusal> {
        let mut after = self.clone();
        let near = self.get(gun).ok_or(Refusal::Unknown)?.place;
        let stays: BTreeSet<Id> = parts
            .iter()
            .filter_map(|(at, part)| match part {
                Source::Own(id) => {
                    let place = self.get(*id)?.place;
                    (place == Place::Fitted { to: gun, at: *at }).then_some(*id)
                }
                Source::New(_) => None,
            })
            .collect();
        let off = self.fitted(gun).map(|(_, id, _)| id);
        let off: Vec<Id> = off.filter(|id| !stays.contains(id)).collect();
        let lifted = after.lift(&off, catalogue)?;
        for (at, part) in parts {
            let place = Place::Fitted { to: gun, at };
            match part {
                Source::Own(id) if stays.contains(&id) => {}
                Source::Own(id) => {
                    // What is on something else stays there.
                    let part = after.things.get_mut(&id).ok_or(Refusal::Unknown)?;
                    if !matches!(part.place, Place::Tiles { .. }) {
                        return Err(Refusal::Taken);
                    }
                    (part.place, part.item.slot) = (place, None);
                }
                Source::New(item) => {
                    let id = after.next;
                    after.next += 1;
                    after.things.insert(id, Packed { item, place });
                }
            }
        }
        let mut places = BTreeSet::new();
        if !after.fitted(gun).all(|(at, ..)| places.insert(at)) {
            return Err(Refusal::Taken);
        }
        after.is_sound(gun, catalogue).map_err(|(_, why)| why)?;
        after.settle(gun, catalogue)?;
        after.set_down(lifted, near, catalogue)?;
        after.let_out(catalogue)?;
        *self = after;
        Ok(off)
    }
}

#[cfg(test)]
mod tests {
    use super::super::calibre::tests::{catalogue, id, stash};
    use super::*;

    const MAGAZINE: u8 = 0;
    const BARREL: u8 = 1;
    const MUZZLE: u8 = 2;

    #[test]
    fn a_gun_is_built_at_once() {
        let all = catalogue();
        let mut stash = stash(&all);
        let gun = id("rifle");
        let thin = [id("barrel"), id("thin magazine")];
        stash.fit(thin[1], gun, &all).unwrap();

        // One by one this takes three steps, as the magazine is in the way of the barrel.
        let wide = vec![
            (MAGAZINE, Source::Own(id("wide magazine"))),
            (BARREL, Source::Own(id("wide barrel"))),
            (MUZZLE, Source::New(all.new_item("can"))),
        ];
        let mut off = stash.rebuild(gun, wide, &all).unwrap();
        off.sort_unstable();
        assert_eq!(off, thin);
        assert_eq!(stash.calibre(gun, &all), Some("wide"));
        assert_eq!(stash.fitted(gun).count(), 3);
        for id in thin {
            let place = stash.get(id).unwrap().place;
            assert!(matches!(place, Place::Tiles { .. }));
        }
    }

    #[test]
    fn what_cannot_be_built_changes_nothing() {
        let all = catalogue();
        let mut stash = stash(&all);
        let (gun, barrel, can) = (id("rifle"), id("barrel"), id("can"));
        let before = stash.clone();
        let own = |at: u8, id: Id| (at, Source::Own(id));
        let wrong = [
            (
                vec![own(BARREL, barrel), own(MUZZLE, 9999)],
                Refusal::Unknown,
            ),
            (
                vec![own(BARREL, barrel), own(BARREL, id("wide barrel"))],
                Refusal::Taken,
            ),
            (vec![own(MUZZLE, can)], Refusal::NothingToBeOn),
            (
                vec![own(BARREL, barrel), own(MAGAZINE, id("wide magazine"))],
                Refusal::OtherCalibre,
            ),
        ];
        for (parts, why) in wrong {
            assert_eq!(stash.rebuild(gun, parts, &all), Err(why));
            assert_eq!(stash, before);
        }
    }
}
