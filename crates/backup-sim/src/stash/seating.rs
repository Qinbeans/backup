//! Parts on the rails of a gun: each is in a slot, and no two are over the same ones.

use std::collections::BTreeMap;

use super::terms::Whole;
use super::{Catalogue, Id, Kind, Mount, Place, Reach, Refusal, Side, Slots, Stash, Terms};

/// A row of slots on a gun, or that comes with something on it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rail {
    pub side: Side,
    /// Counted from the rearmost that there can be on that side of this gun, as long as sections of rail
    /// are where they go by themselves. One that is moved takes the numbers of its slots along.
    pub slots: Slots,
    /// What it takes for it to be there, such as the handguard that it is on.
    pub terms: Terms,
    /// Where a part goes by itself, by the names of the places.
    pub usual: BTreeMap<String, u8>,
}

/// A part that is in a slot, or would be.
struct Seat {
    id: Id,
    side: Side,
    reach: Reach,
    slot: Option<u8>,
    usual: u8,
    is_rear: bool,
}

/// An order from the back to the front in which all of these have room, the first of them if there are
/// several. A rail can have gaps, so a short one may have to go behind a long one.
fn with_room<'a>(left: &[&'a Seat], rail: Slots, behind: Option<u8>) -> Option<Vec<&'a Seat>> {
    if left.is_empty() {
        return Some(Vec::new());
    }
    (0..left.len()).find_map(|i| {
        let mut others = left.to_vec();
        let next = others.remove(i);
        if !next.is_rear && others.iter().any(|seat| seat.is_rear) {
            return None;
        }
        let fits = |slot: &u8| next.reach.fits(*slot, rail, Slots::NONE);
        let covered = (0..Slots::MOST)
            .filter(fits)
            .map(|slot| next.reach.covered(slot));
        let first = covered
            .into_iter()
            .find(|covered| covered.first() > behind)?;
        let mut all = with_room(&others, rail, first.last())?;
        all.insert(0, next);
        Some(all)
    })
}

/// Put all of these on a rail, each as near as it can be to where it should go, and in that order
/// if they have room like that.
fn arranged(seats: &[&Seat], rail: Slots) -> Option<Vec<(Id, u8)>> {
    let wanted = |seat: &Seat| seat.slot.unwrap_or(seat.usual);
    let mut seats = seats.to_vec();
    seats.sort_by_key(|seat| (!seat.is_rear, wanted(seat)));
    let seats = with_room(&seats, rail, None)?;
    let fits = |seat: &Seat, slot: u8| seat.reach.fits(slot, rail, Slots::NONE);
    // How far ahead each can be at most, for the ones ahead of it to have room.
    let mut latest = Vec::new();
    let mut end = Slots::MOST;
    for seat in seats.iter().rev() {
        let mut slots = (0..Slots::MOST).rev().filter(|slot| fits(seat, *slot));
        let slot = slots.find(|slot| seat.reach.covered(*slot).last() < Some(end))?;
        end = seat.reach.covered(slot).first()?;
        latest.push(slot);
    }
    let mut behind = None;
    let mut all = Vec::new();
    for (seat, latest) in seats.iter().zip(latest.iter().rev()) {
        let slots = (0..=*latest).filter(|slot| fits(seat, *slot));
        let free = slots.filter(|slot| seat.reach.covered(*slot).first() > behind);
        let slot = free.min_by_key(|slot| slot.abs_diff(wanted(seat)))?;
        behind = seat.reach.covered(slot).last();
        all.push((seat.id, slot));
    }
    Some(all)
}

/// Whether what has to be behind everything else is.
fn is_in_order(seats: &[&Seat]) -> bool {
    let rear = seats.iter().filter(|seat| seat.is_rear);
    let mut others = seats.iter().filter(|seat| !seat.is_rear);
    let last = rear.filter_map(|seat| seat.slot).max();
    others.all(|seat| seat.slot.is_none() || seat.slot > last)
}

impl Seat {
    fn covers(&self) -> Option<Slots> {
        Some(self.reach.covered(self.slot?))
    }
}

/// The rails that a gun has with this on it.
fn there<'a>(kind: &'a Kind, whole: &Whole<'a>) -> impl Iterator<Item = &'a Rail> {
    let rails = kind.rails.iter();
    rails.filter(|rail| whole.meets(&rail.terms))
}

fn slots<'a>(rails: impl Iterator<Item = &'a Rail>, side: Side) -> Slots {
    let rails = rails.filter(|rail| rail.side == side);
    rails.fold(Slots::NONE, |all, rail| all.with(rail.slots))
}

impl Stash {
    /// The slots along one side of a gun, with what is on it now.
    pub fn rail(&self, gun: Id, side: Side, catalogue: &Catalogue) -> Slots {
        let kind = self.get(gun).and_then(|gun| catalogue.kind(&gun.item));
        let whole = self.whole(gun, catalogue);
        kind.map_or(Slots::NONE, |kind| slots(there(kind, &whole), side))
    }

    /// Those that are under something, without what is under this one.
    pub fn taken(&self, gun: Id, side: Side, beside: Option<Id>, catalogue: &Catalogue) -> Slots {
        let seats = self.seats(gun, catalogue).into_iter();
        let others = seats.filter(|seat| seat.side == side && Some(seat.id) != beside);
        let covered = others.filter_map(|seat| seat.covers());
        covered.fold(Slots::NONE, Slots::with)
    }

    /// Everything on a gun that is clamped to a rail.
    fn seats(&self, gun: Id, catalogue: &Catalogue) -> Vec<Seat> {
        let Some(kind) = self.get(gun).and_then(|gun| catalogue.kind(&gun.item)) else {
            return Vec::new();
        };
        let whole = self.whole(gun, catalogue);
        let rail = |side| slots(there(kind, &whole), side);
        let seat = |(at, id, packed): (u8, Id, &super::Packed)| {
            let mount: &Mount = kind.mounts.get(usize::from(at))?;
            // Some guns have no teeth there, and then it is where it always was.
            let side = mount.side.filter(|side| !rail(*side).is_empty())?;
            let reach = catalogue.kind(&packed.item)?.reach?;
            let usual = there(kind, &whole)
                .filter(|rail| rail.side == side)
                .filter_map(|rail| rail.usual.get(&mount.name))
                .max();
            Some(Seat {
                id,
                side,
                reach,
                slot: packed.item.slot,
                usual: usual.copied().unwrap_or(0),
                is_rear: mount.is_rear,
            })
        };
        self.fitted(gun).filter_map(seat).collect()
    }

    /// Have every part in a slot that is there and that nothing else is over. Those that are in one
    /// stay, and the others go as near as they can to where they were, or to where they go by themselves.
    pub(super) fn seat(&mut self, gun: Id, catalogue: &Catalogue) -> Result<(), Refusal> {
        let mut seats = self.seats(gun, catalogue);
        for side in Side::ALL {
            if seats.iter().all(|seat| seat.side != side) {
                continue;
            }
            let rail = self.rail(gun, side, catalogue);
            let mut here: Vec<&mut Seat> =
                seats.iter_mut().filter(|seat| seat.side == side).collect();
            let before: Vec<Option<u8>> = here.iter().map(|seat| seat.slot).collect();
            let mut over = Slots::NONE;
            let mut left = Vec::new();
            for (i, seat) in here.iter().enumerate() {
                match seat.slot.filter(|slot| seat.reach.fits(*slot, rail, over)) {
                    Some(slot) => over = over.with(seat.reach.covered(slot)),
                    None => left.push(i),
                }
            }
            let mut has_room = true;
            for i in left {
                let seat = &mut here[i];
                let wanted = seat.slot.unwrap_or(seat.usual);
                seat.slot = seat.reach.nearest(wanted, rail, over);
                match seat.slot {
                    Some(slot) => over = over.with(seat.reach.covered(slot)),
                    None => has_room = false,
                }
            }
            let shared: Vec<&Seat> = here.iter().map(|seat| &**seat).collect();
            if has_room && is_in_order(&shared) {
                continue;
            }
            // The others make way, but no more than they have to.
            for (seat, before) in here.iter_mut().zip(before) {
                seat.slot = before;
            }
            let shared: Vec<&Seat> = here.iter().map(|seat| &**seat).collect();
            let all = arranged(&shared, rail).ok_or(Refusal::NoSlot)?;
            for seat in here {
                let found = all.iter().find(|(id, _)| *id == seat.id);
                seat.slot = found.map(|(_, slot)| *slot);
            }
        }
        for seat in seats {
            if let Some(part) = self.things.get_mut(&seat.id) {
                part.item.slot = seat.slot;
            }
        }
        Ok(())
    }

    /// Have the parts at these places in these slots, by the names of the places. Returns whether all of
    /// them could be there. Otherwise each is as near to that as there is room.
    pub fn seat_at<'a>(
        &mut self,
        gun: Id,
        slots: impl IntoIterator<Item = (&'a str, u8)>,
        catalogue: &Catalogue,
    ) -> Result<bool, Refusal> {
        let kind = self.get(gun).and_then(|gun| catalogue.kind(&gun.item));
        let mounts = &kind.ok_or(Refusal::Unknown)?.mounts;
        let mut after = self.clone();
        let mut wanted = Vec::new();
        for (name, slot) in slots {
            let at = mounts.iter().position(|mount| mount.name == name);
            let mut on = self.fitted(gun);
            let it = on.find(|(there, ..)| Some(usize::from(*there)) == at);
            let (_, id, _) = it.ok_or(Refusal::DoesNotFit)?;
            wanted.push((id, slot));
        }
        for (id, slot) in &wanted {
            let part = after.things.get_mut(id).ok_or(Refusal::Unknown)?;
            part.item.slot = Some(*slot);
        }
        after.seat(gun, catalogue)?;
        let is_there = |(id, slot): &(Id, u8)| {
            let part = after.get(*id);
            part.is_some_and(|part| part.item.slot == Some(*slot))
                && after.is_seated(*id, catalogue)
        };
        let all = wanted.iter().all(is_there);
        *self = after;
        Ok(all)
    }

    /// Whether something is clamped to a rail.
    pub fn is_seated(&self, id: Id, catalogue: &Catalogue) -> bool {
        let Some(Place::Fitted { to, .. }) = self.get(id).map(|part| part.place) else {
            return false;
        };
        self.seats(to, catalogue).iter().any(|seat| seat.id == id)
    }

    /// Clamp a part on a gun into another slot of the same rail.
    pub fn slide(&mut self, id: Id, slot: u8, catalogue: &Catalogue) -> Result<(), Refusal> {
        let place = self.get(id).ok_or(Refusal::Unknown)?.place;
        let Place::Fitted { to: gun, .. } = place else {
            return Err(Refusal::DoesNotFit);
        };
        let mut seats = self.seats(gun, catalogue);
        let seat = seats.iter().find(|seat| seat.id == id);
        let seat = seat.ok_or(Refusal::DoesNotFit)?;
        let rail = self.rail(gun, seat.side, catalogue);
        let taken = self.taken(gun, seat.side, Some(id), catalogue);
        if !seat.reach.fits(slot, rail, taken) {
            return Err(Refusal::NoSlot);
        }
        let side = seat.side;
        seats.retain(|seat| seat.side == side);
        for seat in seats.iter_mut().filter(|seat| seat.id == id) {
            seat.slot = Some(slot);
        }
        if !is_in_order(&seats.iter().collect::<Vec<_>>()) {
            return Err(Refusal::NoSlot);
        }
        let part = self.things.get_mut(&id).ok_or(Refusal::Unknown)?;
        part.item.slot = Some(slot);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::super::Size;
    use super::super::packing::tests::{at, of};
    use super::*;

    /// A gun with 10 slots on its top, and 10 more on a handguard. A sight takes 4 and a light 8.
    fn all() -> Catalogue {
        let rail = |first, needs: &[&str]| Rail {
            side: Side::Top,
            slots: Slots::row(first, 10),
            terms: Terms {
                needs: needs.iter().map(|kind| vec![(*kind).into()]).collect(),
                ..Terms::default()
            },
            usual: BTreeMap::from([("sight".into(), 3)]),
        };
        let on_top = |name: &str| Mount {
            side: Some(Side::Top),
            ..Mount::new(name, vec!["sight".into(), "light".into()])
        };
        let long = |ahead| Kind {
            reach: Some(Reach {
                clamp: [0, ahead],
                whole: [0, ahead],
            }),
            ..of(Size::new(1, 1), Vec::new())
        };
        let handguard = Mount::new("handguard", vec!["handguard".into()]);
        let mounts = vec![handguard, on_top("sight"), on_top("more"), on_top("most")];
        let gun = Kind {
            rails: vec![rail(0, &[]), rail(10, &["handguard"])],
            ..of(Size::new(4, 2), mounts)
        };
        Catalogue::new([
            ("gun".into(), gun),
            ("handguard".into(), of(Size::new(1, 1), Vec::new())),
            ("sight".into(), long(3)),
            ("light".into(), long(7)),
        ])
    }

    fn slot(stash: &Stash, id: Id) -> Option<u8> {
        stash.get(id).unwrap().item.slot
    }

    #[test]
    fn parts_go_beside_each_other_until_the_rail_is_full() {
        let all = all();
        let mut stash = Stash::new(Size::new(10, 10));
        let gun = stash.add(all.new_item("gun"), at(0, 0), &all).unwrap();
        let on = |place| Place::Fitted { to: gun, at: place };
        let sight = stash.add(all.new_item("sight"), on(1), &all).unwrap();
        assert_eq!(slot(&stash, sight), Some(3), "where it goes by itself");
        let light = stash.add(all.new_item("light"), at(5, 0), &all).unwrap();
        let before = stash.clone();
        assert_eq!(stash.fit_at(light, on(2), &all), Err(Refusal::NoSlot));
        assert_eq!(stash, before, "nothing changes if it is refused");
        stash.add(all.new_item("handguard"), on(0), &all).unwrap();
        stash.fit_at(light, on(2), &all).unwrap();
        assert_eq!(slot(&stash, light), Some(7), "right ahead of the sight");
        assert_eq!(slot(&stash, sight), Some(3), "it was pushed away");
        stash.put(light, at(5, 0), &all).unwrap();
        assert_eq!(slot(&stash, light), None, "it is on no rail any more");
    }

    #[test]
    fn a_short_part_makes_way_for_a_long_one_where_a_rail_has_gaps() {
        let all = all();
        let mut stash = Stash::new(Size::new(10, 10));
        let mut seat = |kind: &str, x, usual| Seat {
            id: stash.add(all.new_item(kind), at(x, 0), &all).unwrap(),
            side: Side::Top,
            reach: all.kind(&all.new_item(kind)).unwrap().reach.unwrap(),
            slot: None,
            usual,
            is_rear: false,
        };
        let (short, long) = (seat("sight", 0, 0), seat("light", 1, 1));
        let rail = Slots::row(0, 8).with(Slots::row(12, 4));
        let there = arranged(&[&short, &long], rail);
        assert_eq!(there, Some(vec![(long.id, 0), (short.id, 12)]));
    }

    #[test]
    fn what_was_on_a_rail_goes_to_another_when_that_one_is_taken_off() {
        let all = all();
        let mut stash = Stash::new(Size::new(10, 10));
        let gun = stash.add(all.new_item("gun"), at(0, 0), &all).unwrap();
        let on = |place| Place::Fitted { to: gun, at: place };
        let guard = stash.add(all.new_item("handguard"), on(0), &all).unwrap();
        let sight = stash.add(all.new_item("sight"), on(1), &all).unwrap();
        stash.slide(sight, 14, &all).unwrap();
        stash.put(guard, at(5, 0), &all).unwrap();
        assert_eq!(
            slot(&stash, sight),
            Some(6),
            "as far ahead as there is a rail"
        );
        stash.fit_at(guard, on(0), &all).unwrap();
        stash.add(all.new_item("light"), on(2), &all).unwrap();
        let before = stash.clone();
        let off = stash.put(guard, at(5, 0), &all);
        assert_eq!(off, Err(Refusal::NoSlot), "both have no room without it");
        assert_eq!(stash, before);
    }

    #[test]
    fn a_part_slides_only_to_where_there_is_room() {
        let all = all();
        let mut stash = Stash::new(Size::new(10, 10));
        let gun = stash.add(all.new_item("gun"), at(0, 0), &all).unwrap();
        let on = |place| Place::Fitted { to: gun, at: place };
        let rear = stash.add(all.new_item("sight"), on(1), &all).unwrap();
        stash.slide(rear, 0, &all).unwrap();
        let other = stash.add(all.new_item("sight"), on(2), &all).unwrap();
        assert_eq!(slot(&stash, other), Some(4));
        assert_eq!(stash.slide(other, 3, &all), Err(Refusal::NoSlot));
        assert_eq!(
            stash.slide(other, 7, &all),
            Err(Refusal::NoSlot),
            "over the end"
        );
        stash.slide(other, 6, &all).unwrap();
        assert_eq!(slot(&stash, other), Some(6));
        let mut ask = |slots: [(&str, u8); 2]| {
            let can = stash.seat_at(gun, slots, &all).unwrap();
            (can, slot(&stash, rear), slot(&stash, other))
        };
        // Both at once, even if each alone would be in the way of the other.
        let changed = ask([("sight", 6), ("more", 2)]);
        assert_eq!(changed, (true, Some(6), Some(2)));
        let before = stash.clone();
        let mut over = before.clone();
        let could = over.seat_at(gun, [("sight", 3), ("more", 2)], &all);
        assert_eq!(could, Ok(false), "they would be over each other");
        assert!(over.is_seated(rear, &all) && over.is_seated(other, &all));
        assert_ne!(slot(&over, rear), slot(&over, other));
        assert_eq!(stash.rail(gun, Side::Top, &all).count(), 10);
        assert!(matches!(
            stash.get(rear).unwrap().place,
            Place::Fitted { .. }
        ));
    }

    /// A handguard with 5 holes, a section that needs 2 of them, and a light on that.
    #[test]
    fn a_section_goes_from_hole_to_hole_with_what_is_on_it() {
        let needs = |kinds: &[&str]| Terms {
            needs: kinds.iter().map(|kind| vec![(*kind).into()]).collect(),
            ..Terms::default()
        };
        let rail = |side, slots, terms, usual: &[(&str, u8)]| Rail {
            side,
            slots,
            terms,
            usual: usual.iter().map(|(at, n)| ((*at).into(), *n)).collect(),
        };
        let mount = |name: &str, side, kind: &str| Mount {
            side,
            terms: needs(if name == "left" { &["section"] } else { &[] }),
            ..Mount::new(name, vec![kind.into()])
        };
        let gun = Kind {
            rails: vec![
                rail(Side::LeftHoles, Slots::row(0, 5), Terms::default(), &[]),
                rail(
                    Side::LeftHoles,
                    Slots::row(0, 5),
                    needs(&["section"]),
                    &[("left_mount", 1)],
                ),
                rail(
                    Side::Left,
                    Slots::row(4, 7),
                    needs(&["section"]),
                    &[("left", 7)],
                ),
            ],
            ..of(
                Size::new(4, 2),
                vec![
                    mount("left_mount", Some(Side::LeftHoles), "section"),
                    mount("left", Some(Side::Left), "light"),
                ],
            )
        };
        let long = |ahead| Kind {
            reach: Some(Reach {
                clamp: [0, ahead],
                whole: [0, ahead],
            }),
            ..of(Size::new(1, 1), Vec::new())
        };
        let all = Catalogue::new([
            ("gun".into(), gun),
            ("section".into(), long(1)),
            ("light".into(), long(2)),
        ]);
        let mut stash = Stash::new(Size::new(10, 10));
        let gun = stash.add(all.new_item("gun"), at(0, 0), &all).unwrap();
        let on = |place| Place::Fitted { to: gun, at: place };
        assert_eq!(stash.rail(gun, Side::LeftHoles, &all).count(), 5);
        let section = stash.add(all.new_item("section"), on(0), &all).unwrap();
        let light = stash.add(all.new_item("light"), on(1), &all).unwrap();
        let slots = |stash: &Stash| (slot(stash, section), slot(stash, light));
        assert_eq!(
            slots(&stash),
            (Some(1), Some(7)),
            "where they go by themselves"
        );
        for hole in 0..4 {
            stash.slide(section, hole, &all).unwrap();
            assert_eq!(slots(&stash), (Some(hole), Some(7)));
        }
        let beyond = stash.slide(section, 4, &all);
        assert_eq!(beyond, Err(Refusal::NoSlot), "one of its bolts has no hole");
        stash.slide(light, 8, &all).unwrap();
        assert_eq!(slots(&stash), (Some(3), Some(8)));
        let wanted = [("left_mount", 4), ("left", 5)];
        assert_eq!(stash.seat_at(gun, wanted, &all), Ok(false));
        let wanted = [("left_mount", 0), ("left", 5)];
        assert_eq!(stash.seat_at(gun, wanted, &all), Ok(true));
        assert_eq!(slots(&stash), (Some(0), Some(5)));
    }
}
