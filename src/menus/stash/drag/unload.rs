//! Unloading a gun from its list: the magazine comes out with its rounds in it, and then the round
//! that is ready to fire. Both are what the player could do one by one.

use backup_sim::stash::{Catalogue, Id, Stash};

use super::super::work::Work;
use super::{Drag, SAID_FOR, Target};
use crate::loot::Deed;

/// What has to be done for that, one after the other.
fn deeds(gun: Id, stash: &Stash, all: &Catalogue) -> impl Iterator<Item = Deed> {
    let magazine = stash.magazine_in(gun, all).map(|(id, _)| id);
    let chamber = stash.get(gun).and_then(|gun| gun.item.chamber.as_ref());
    let clears = chamber.map(|_| Deed::Clear(gun));
    magazine.map(Deed::Across).into_iter().chain(clears)
}

impl Drag {
    /// All of it, or nothing if there is no room for something. In a raid it takes as long as
    /// one by one. Returns whether anything was moved already.
    pub(super) fn unload(&mut self, gun: Id, stash: &mut Stash, all: &Catalogue) -> bool {
        let deeds: Vec<_> = deeds(gun, stash, all).collect();
        let mut after = stash.clone();
        let mut tried = deeds.iter();
        let may = tried.try_for_each(|deed| deed.carry_out(&self.fixed, &mut after, all));
        self.refused = may.err().map(|why| (Target::Across, why, SAID_FOR));
        if may.is_err() {
            self.let_go = Some(gun);
            return false;
        }
        let mut left = deeds.into_iter();
        let Some(first) = left.next() else {
            return false;
        };
        if self.takes_time(&first, stash, all) {
            if let Some(swap) = &mut self.swap {
                swap.then = left.next();
            }
            return false;
        }
        if self.in_raid {
            return self.work_on(Work::new(first), stash, all);
        }
        let mut moved = false;
        for deed in std::iter::once(first).chain(left) {
            moved |= self.act(deed, stash, all).is_ok();
        }
        moved
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use backup_sim::STEP_RATE;
    use backup_sim::stash::{Grid, Place, Size, Slot};

    use super::super::super::context::{Choice, Context};
    use super::*;
    use crate::content::placeholders;
    use crate::menus::input::Input;
    use crate::storage::stash::Locker;

    const ROUND: &str = "placeholder:9mm";

    /// Somebody who wears a G9 with 15 rounds in its magazine, or none, and perhaps one ready.
    fn with(magazine: bool, chamber: bool) -> (Locker, Id) {
        let mut locker = Locker::with_a_pistol().unwrap();
        let all = locker.catalogue.clone();
        locker.stash = Stash::new(placeholders::STASH_SIZE);
        let item = all.new_item("placeholder:g9");
        let gun = locker.stash.add_anywhere(&item, Grid::Stash, &all).unwrap();
        placeholders::fit_usual(&mut locker.stash, gun, &all).unwrap();
        let place = Place::Worn(Slot::SecondWeapon);
        locker.stash.put(gun, place, &all).unwrap();
        if !magazine {
            let (id, _) = locker.stash.magazine_in(gun, &all).unwrap();
            locker.stash.throw_away(id, &all).unwrap();
        }
        let round = chamber.then(|| ROUND.to_owned());
        locker.stash.set_chamber(gun, round);
        (locker, gun)
    }

    fn words(locker: &Locker, id: Id, fixed: &BTreeSet<Id>) -> Vec<String> {
        let (stash, all) = (&locker.stash, &locker.catalogue);
        let context = Context::new(id, (9.0, 9.0), 427.0, stash, all, fixed, false).unwrap();
        context
            .choices
            .into_iter()
            .map(|(_, words)| words)
            .collect()
    }

    fn unload(drag: &mut Drag, locker: &mut Locker, gun: Id) -> bool {
        let all = locker.catalogue.clone();
        drag.choose(Choice::UnloadGun, gun, &mut locker.stash, &all)
    }

    /// All rounds of the kind: in the magazine, loose, and in the chamber.
    fn rounds(locker: &Locker) -> usize {
        let things = locker.stash.things().map(|(_, packed)| &packed.item);
        let each = things.map(|item| {
            let ready = usize::from(item.chamber.is_some());
            let has_rounds = locker.catalogue.most(item).is_some();
            ready
                + if has_rounds {
                    usize::from(item.count)
                } else {
                    0
                }
        });
        each.sum()
    }

    #[test]
    fn a_gun_is_unloaded_at_once_at_home_and_nothing_is_lost() {
        for (magazine, chamber) in [(true, true), (true, false), (false, true)] {
            let (mut locker, gun) = with(magazine, chamber);
            let all = locker.catalogue.clone();
            let before = rounds(&locker);
            let words = words(&locker, gun, &BTreeSet::new());
            let says = |what: &str| words.iter().filter(|words| *words == what).count();
            assert_eq!(says("Unload"), 1, "{words:?}");
            // Without a magazine both would be the same.
            assert_eq!(says("Clear the chamber") == 1, magazine && chamber);
            let inside = locker.stash.magazine_in(gun, &all).map(|(id, _)| id);
            let mut drag = Drag::default();
            assert!(unload(&mut drag, &mut locker, gun));
            assert!(drag.refused.is_none() && drag.deeds.is_empty());
            assert!(locker.stash.magazine_in(gun, &all).is_none());
            assert_eq!(locker.stash.get(gun).unwrap().item.chamber, None);
            if let Some(id) = inside {
                let there = locker.stash.get(id).unwrap();
                assert_eq!(there.item.count, 15, "its rounds stay in it");
                assert!(matches!(
                    there.place,
                    Place::Tiles {
                        grid: Grid::Stash,
                        ..
                    }
                ));
            }
            assert_eq!(rounds(&locker), before);
        }
    }

    #[test]
    fn it_is_only_offered_where_there_is_something_to_unload() {
        let (locker, gun) = with(false, false);
        let has = |words: Vec<String>| words.iter().any(|words| words == "Unload");
        assert!(!has(words(&locker, gun, &BTreeSet::new())));
        let (locker, gun) = with(true, true);
        assert!(!has(words(&locker, gun, &BTreeSet::from([gun]))));
        // A tube is emptied as before, round by round, and its chamber apart from that.
        let mut locker = Locker::with_a_pistol().unwrap();
        let all = locker.catalogue.clone();
        let mut tubes = 0;
        for kind in placeholders::weapons() {
            locker.stash = Stash::new(placeholders::STASH_SIZE);
            let mut item = all.new_item(kind);
            if !all.has_tube(&item) {
                continue;
            }
            item.count = 2;
            let gun = locker.stash.add_anywhere(&item, Grid::Stash, &all).unwrap();
            let (stash, at) = (&locker.stash, (9.0, 9.0));
            let list = Context::new(gun, at, 427.0, stash, &all, &BTreeSet::new(), false);
            let choices = list.unwrap().choices;
            let unloads = choices.iter().filter(|(_, words)| words == "Unload");
            let unloads: Vec<_> = unloads.map(|(choice, _)| choice.clone()).collect();
            assert_eq!(unloads, [Choice::Unload], "{kind}");
            tubes += 1;
        }
        assert!(tubes > 0);
    }

    #[test]
    fn without_room_for_all_of_it_the_gun_stays_as_it_was() {
        // On a gun that lies there, there is room for the magazine and not for the round.
        for free in [0, 1] {
            let (mut locker, gun) = with(true, true);
            let all = locker.catalogue.clone();
            let (magazine, _) = locker.stash.magazine_in(gun, &all).unwrap();
            let size = locker.stash.size(magazine, &all).unwrap();
            let Size { wide, high } = placeholders::STASH_SIZE;
            let spare = usize::from(size.wide) * usize::from(size.high) * free;
            let filler = all.new_item("placeholder:bandage");
            let tiles = (0..high).flat_map(|y| (0..wide).map(move |x| (x, y)));
            let taken = tiles.filter(|(x, y)| {
                let is_free = *x < size.wide && *y < size.high;
                spare == 0 || !is_free
            });
            for (x, y) in taken {
                let turned = false;
                let place = Place::Tiles {
                    grid: Grid::Stash,
                    x,
                    y,
                    turned,
                };
                let _ = locker.stash.add(filler.clone(), place, &all);
            }
            let before = locker.stash.clone();
            let mut drag = Drag::default();
            assert!(!unload(&mut drag, &mut locker, gun));
            assert_eq!(locker.stash, before, "{free}");
            assert!(matches!(drag.refused, Some((Target::Across, ..))));
        }
    }

    #[test]
    fn in_a_raid_the_magazine_comes_first_and_then_the_round() {
        let (mut locker, gun) = with(true, true);
        let all = locker.catalogue.clone();
        let (magazine, _) = locker.stash.magazine_in(gun, &all).unwrap();
        let before = rounds(&locker);
        let mut drag = Drag {
            in_raid: true,
            ..Drag::default()
        };
        assert!(!unload(&mut drag, &mut locker, gun));
        let swap = drag.swap.as_mut().expect("it takes time");
        let weapon = locker.gun(gun).unwrap().rules().unwrap();
        swap.takes(&[weapon]);
        let seconds = swap.seconds();
        assert!(seconds > 0.0);
        let mut seen = Vec::new();
        for _ in 0..(seconds as u32 + 3) * STEP_RATE {
            let input = Input::default();
            if drag.update(&input, &mut locker.stash, &all, 1.0 / STEP_RATE as f32) {
                let is_in = locker.stash.magazine_in(gun, &all).is_some();
                let is_ready = locker.stash.get(gun).unwrap().item.chamber.is_some();
                seen.push((is_in, is_ready));
            }
        }
        assert_eq!(seen, [(false, true), (false, false)]);
        assert_eq!(drag.deeds, [Deed::Across(magazine), Deed::Clear(gun)]);
        assert!(drag.swap.is_none() && drag.work.is_none());
        assert_eq!(rounds(&locker), before);
    }

    #[test]
    fn a_click_in_a_raid_ends_it_before_the_round_too() {
        let (mut locker, gun) = with(true, true);
        let all = locker.catalogue.clone();
        let mut drag = Drag {
            in_raid: true,
            ..Drag::default()
        };
        unload(&mut drag, &mut locker, gun);
        let before = locker.stash.clone();
        let click = Input {
            click: true,
            ..Input::default()
        };
        drag.update(&click, &mut locker.stash, &all, 0.1);
        for _ in 0..200 {
            drag.update(&Input::default(), &mut locker.stash, &all, 0.1);
        }
        assert_eq!(locker.stash, before);
        assert!(drag.deeds.is_empty());
    }
}
