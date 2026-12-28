//! What somebody has with them in a raid that the server runs. Both sides make it from the same
//! things, so that everything has the same number on both.

use std::collections::BTreeSet;

use anyhow::{Context, Result};
use backup_sim::stash::Place;

use crate::content::appearance::Appearance;
use crate::content::looks::Looks;
use crate::loot::Store;
use crate::online::live::Mate;
use crate::online::things::{Thing, stash, things};
use crate::storage::keeping::ROOM;
use crate::storage::stash::Locker;

/// As their game says it. Whatever there is not is the first of its kind.
pub fn looks(names: &[String]) -> Looks {
    let name = |number: usize| names.get(number).map_or("", String::as_str);
    Looks::named([name(0), name(1), name(2), name(3)])
}

/// What another player looks like when it begins.
pub fn appearance(mate: &Mate) -> Result<Appearance> {
    Ok(packed(&mate.worn)?.appearance(looks(&mate.looks)))
}

fn packed(taken: &[Thing]) -> Result<Locker> {
    let mut all = Locker::unsaved()?;
    all.stash = stash(taken, &BTreeSet::new(), &all.catalogue)?;
    all.taken_along(ROOM)
}

/// These things, as the player with this number takes them along.
pub fn taken(who: u8, taken: &[Thing]) -> Result<Locker> {
    Ok(Store::numbered(who, packed(taken)?))
}

/// What comes home of what somebody has.
pub fn home(pack: &Locker) -> Result<Vec<Thing>> {
    let home = things(pack, Place::goes_along);
    // Whatever comes home has to be something that can be there.
    packed(&home).context("nobody can carry this")?;
    Ok(home)
}

/// The kinds of what somebody takes home that others had come with, and the numbers of those.
pub fn of_others(who: u8, pack: &Locker) -> Vec<(u8, String)> {
    let all = pack.stash.things();
    let all = all.filter(|(_, packed)| packed.place.goes_along());
    let others = all.filter_map(|(id, packed)| {
        let other = Store::came_with(id).filter(|other| *other != who)?;
        Some((other, packed.item.kind.clone()))
    });
    others.collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whoever_does_nothing_comes_home_with_the_same() {
        let all = things(&Locker::dressed(), Place::goes_along);
        let mut home = home(&taken(2, &all).unwrap()).unwrap();
        let mut all = all;
        home.sort();
        all.sort();
        assert_eq!(home, all);
    }

    #[test]
    fn it_is_known_whose_things_somebody_has() {
        let all = things(&Locker::dressed(), Place::goes_along);
        let pack = taken(2, &all).unwrap();
        assert!(of_others(2, &pack).is_empty());
        let of_others = of_others(1, &pack);
        assert_eq!(of_others.len(), all.len());
        assert!(of_others.iter().all(|(who, _)| *who == 2));
    }
}
