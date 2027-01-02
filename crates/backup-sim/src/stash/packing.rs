use std::collections::{BTreeMap, BTreeSet};

use super::{Catalogue, Grid, Item, Place, Size, Slot};

/// Tells one thing from another of the same kind.
pub type Id = u32;

/// Why something cannot go somewhere.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// There is no such thing.
    Unknown,
    /// It would stick out over the edge.
    Outside,
    /// Something else is there.
    Taken,
    /// It is not worn there.
    WrongSlot,
    /// There are still things in it.
    NotEmpty,
    /// Nobody has looked through that bag yet.
    Closed,
    /// Only small things go into a secured container.
    NotSecured,
    /// It is not made for that.
    DoesNotFit,
    /// There is no room for what it takes the place of.
    NoRoom,
    /// No more rounds go into it.
    Full,
    /// There are rounds of another calibre in it.
    OtherRounds,
    /// There is nothing in it.
    Empty,
    /// There is a round ready to fire already.
    Chambered,
    /// What it needs is missing, such as what it would be on.
    NothingToBeOn,
    /// Something on it cannot be together with it, and has to come off first.
    NotTogether,
    /// Something on it is for another calibre than it would have, and has to come off first.
    HoldsOther,
    /// It is not for the calibre that the weapon has now.
    OtherCalibre,
    /// The magazine in the weapon would not suit it any more, and has to come out first.
    LoadedWithOther,
    /// It has no stock that folds.
    DoesNotFold,
    /// The gun would be longer with it than there is room for.
    TooLong,
    /// The rail has no room left for it there.
    NoSlot,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Packed {
    pub item: Item,
    pub place: Place,
}

/// Everything a player owns, each in its place. Nothing ever overlaps.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stash {
    pub(super) size: Size,
    pub(super) things: BTreeMap<Id, Packed>,
    pub(super) next: Id,
    /// The bags in front of one that nobody has looked through yet.
    pub(super) closed: BTreeSet<Id>,
}

impl Stash {
    /// An empty one, with this many tiles at home.
    pub fn new(size: Size) -> Self {
        Self {
            size,
            things: BTreeMap::new(),
            next: 0,
            closed: BTreeSet::new(),
        }
    }

    pub fn things(&self) -> impl Iterator<Item = (Id, &Packed)> {
        self.things.iter().map(|(id, packed)| (*id, packed))
    }

    pub fn get(&self, id: Id) -> Option<&Packed> {
        self.things.get(&id)
    }

    pub fn worn(&self, slot: Slot) -> Option<&Packed> {
        let mut things = self.things.values();
        things.find(|packed| packed.place == Place::Worn(slot))
    }

    /// The tiles there are in a grid.
    pub fn room(&self, grid: Grid, catalogue: &Catalogue) -> Size {
        if let Grid::Inside(bag) = grid {
            return self.room_inside(bag, catalogue);
        }
        let Some(slot) = grid.given_by() else {
            return self.size;
        };
        let worn = self.worn(slot);
        let holds = worn.and_then(|worn| catalogue.kind(&worn.item)?.holds);
        holds.unwrap_or_default()
    }

    /// Have at least so many rows of tiles at home. Everything stays where it is.
    pub fn grow(&mut self, rows: u8) {
        self.size.high = self.size.high.max(rows);
    }

    /// Put something new somewhere.
    pub fn add(&mut self, item: Item, place: Place, catalogue: &Catalogue) -> Result<Id, Refusal> {
        self.fits(&item, None, place, catalogue)?;
        if let Place::Fitted { to, at } = place {
            self.comes_off_for(to, at, &item, None, catalogue)?;
        }
        let id = self.insert(item, place);
        if let Place::Fitted { to, .. } = place
            && let Err(why) = self.settle(to, catalogue)
        {
            self.things.remove(&id);
            self.next = id;
            return Err(why);
        }
        Ok(id)
    }

    /// The same without asking whether it fits.
    fn insert(&mut self, item: Item, place: Place) -> Id {
        let id = self.next;
        self.next += 1;
        self.things.insert(id, Packed { item, place });
        id
    }

    /// Add those of another's things that lie or are worn where `there` says, at the same
    /// places and with everything that is on them and in them. Returns the new number of each.
    pub fn add_from(
        &mut self,
        other: &Self,
        there: impl Fn(Place) -> bool,
        catalogue: &Catalogue,
    ) -> Result<BTreeMap<Id, Id>, Refusal> {
        let mut moved = BTreeMap::new();
        // Worn things first: without the backpack there is no room in it. The same goes for bags
        // that lie there. And what is on another thing last.
        let order = |place| match place {
            Place::Worn(_) => 0,
            Place::Tiles {
                grid: Grid::Inside(_),
                ..
            } => 2,
            Place::Tiles { .. } => 1,
            Place::Fitted { .. } => 3,
        };
        for now in 0..4 {
            for (id, Packed { item, place }) in other.things() {
                let place = match *place {
                    place if order(place) != now => continue,
                    Place::Fitted { to, at } => match moved.get(&to) {
                        Some(&to) => Place::Fitted { to, at },
                        None => continue,
                    },
                    Place::Tiles {
                        grid: Grid::Inside(bag),
                        x,
                        y,
                        turned,
                    } => match moved.get(&bag) {
                        Some(&bag) => Place::Tiles {
                            grid: Grid::Inside(bag),
                            x,
                            y,
                            turned,
                        },
                        None => continue,
                    },
                    place if there(place) => place,
                    _ => continue,
                };
                // What is on a thing suits it with all the rest there. One by one it might not:
                // the barrel that makes it another calibre can be the last that came.
                let added = match place {
                    Place::Fitted { .. } => self.insert(item.clone(), place),
                    _ => self.add(item.clone(), place, catalogue)?,
                };
                moved.insert(id, added);
            }
        }
        // What is on them can have made them longer.
        for &id in moved.values() {
            let Packed { item, place } = self.get(id).ok_or(Refusal::Unknown)?;
            if matches!(place, Place::Tiles { .. }) {
                self.fits(item, Some(id), *place, catalogue)?;
            }
        }
        Ok(moved)
    }

    /// Whether something could go there, or why not. What needs it where it is now comes off too,
    /// and has to have room somewhere.
    pub fn check(&self, id: Id, place: Place, catalogue: &Catalogue) -> Result<(), Refusal> {
        let packed = self.get(id).ok_or(Refusal::Unknown)?;
        if self.changes_with(id, place, catalogue).is_some() {
            return self.clone().put(id, place, catalogue);
        }
        if place == packed.place || self.comes_off(id, place, catalogue)?.is_empty() {
            return self.check_alone(id, place, catalogue);
        }
        self.clone().put(id, place, catalogue)
    }

    /// The same if nothing comes off with it.
    fn check_alone(&self, id: Id, place: Place, catalogue: &Catalogue) -> Result<(), Refusal> {
        let packed = self.get(id).ok_or(Refusal::Unknown)?;
        self.may_hold(id, place, catalogue)?;
        if place != packed.place
            && let Place::Tiles {
                grid: Grid::Inside(bag),
                ..
            } = place
            && self.is_closed(bag)
        {
            return Err(Refusal::Closed);
        }
        if let Place::Fitted { to, .. } = packed.place
            && place != packed.place
        {
            self.suits_without(id, to, catalogue)?;
        }
        self.fits(&packed.item, Some(id), place, catalogue)?;
        let asks_for_room = catalogue
            .kind(&packed.item)
            .is_some_and(|k| k.longer > 0 || k.reach.is_some());
        if let Place::Fitted { to, .. } = place
            && place != packed.place
            && asks_for_room
        {
            let mut after = self.clone();
            after.things.get_mut(&id).ok_or(Refusal::Unknown)?.place = place;
            after.settle(to, catalogue)?;
        }
        Ok(())
    }

    /// Move something there, and what needs it to wherever there is room. What is in a bag stays in
    /// it, and one that is put on changes with the one that is worn. If it is refused, everything
    /// stays where it was.
    pub fn put(&mut self, id: Id, place: Place, catalogue: &Catalogue) -> Result<(), Refusal> {
        let before = self.get(id).ok_or(Refusal::Unknown)?.place;
        if let Some(other) = self.changes_with(id, place, catalogue) {
            return self.change_bags(id, other, catalogue);
        }
        let off = match place == before {
            true => Vec::new(),
            false => self.comes_off(id, place, catalogue)?,
        };
        if off.is_empty() && !self.lets_out(id, before, place, catalogue) {
            return self.put_alone(id, place, catalogue);
        }
        let mut after = self.clone();
        let off = after.lift(&off, catalogue)?;
        after.put_alone(id, place, catalogue)?;
        after.set_down(off, place, catalogue)?;
        after.let_out(catalogue)?;
        *self = after;
        Ok(())
    }

    fn put_alone(&mut self, id: Id, place: Place, catalogue: &Catalogue) -> Result<(), Refusal> {
        self.check_alone(id, place, catalogue)?;
        let packed = self.things.get_mut(&id).ok_or(Refusal::Unknown)?;
        let before = std::mem::replace(&mut packed.place, place);
        let left = self.without_stock(id, before, catalogue);
        // A rail may have gone with it, and what was there goes on to another.
        let left = left.and_then(|()| match before {
            Place::Fitted { to, .. } if before != place => self.seat(to, catalogue),
            _ => Ok(()),
        });
        if before != place
            && let Err(why) = left
        {
            if let Some(packed) = self.things.get_mut(&id) {
                packed.place = before;
            }
            return Err(why);
        }
        self.keep_in(id, before);
        if before != place
            && let Some(packed) = self.things.get_mut(&id)
        {
            packed.item.slot = None;
        }
        if let Place::Fitted { to, .. } = place {
            // There is room for it, as was asked before.
            self.settle(to, catalogue)?;
        }
        Ok(())
    }

    /// It is used up. What is on it or in it stays, so only what has neither can go.
    pub fn use_up(&mut self, id: Id, catalogue: &Catalogue) -> Result<(), Refusal> {
        let packed = self.get(id).ok_or(Refusal::Unknown)?;
        let kind = catalogue.kind(&packed.item).ok_or(Refusal::Unknown)?;
        if kind.holds.is_some() || !kind.mounts.is_empty() {
            return Err(Refusal::NotEmpty);
        }
        self.things.remove(&id);
        Ok(())
    }

    /// Get rid of it for good, with everything that is on it and in it. What needs it on a gun
    /// is not lost, but comes off.
    pub fn throw_away(&mut self, id: Id, catalogue: &Catalogue) -> Result<(), Refusal> {
        let packed = self.get(id).ok_or(Refusal::Unknown)?;
        let place = packed.place;
        let mut after = self.clone();
        let off = after.lift(&self.comes_off_with(id, catalogue), catalogue)?;
        if let Place::Fitted { to, .. } = place {
            after.suits_without(id, to, catalogue)?;
        }
        after.without_stock(id, place, catalogue)?;
        after.remove(id);
        after.set_down(off, place, catalogue)?;
        after.let_out(catalogue)?;
        *self = after;
        Ok(())
    }

    /// Take it out with everything that is on it and in it.
    fn remove(&mut self, id: Id) {
        let on = self.fitted(id).map(|(_, on, _)| on);
        let on: Vec<Id> = on.chain(self.held_in(id).map(|(held, _)| held)).collect();
        for on in on {
            self.remove(on);
        }
        self.closed.remove(&id);
        self.things.remove(&id);
    }

    /// The kinds that worn weapons need and that their owner does not have with them.
    pub fn missing(&self, catalogue: &Catalogue) -> Vec<String> {
        let mut missing: Vec<String> = [Slot::FirstWeapon, Slot::SecondWeapon]
            .into_iter()
            .filter_map(|slot| {
                let mut things = self.things();
                let (gun, _) = things.find(|(_, p)| p.place == Place::Worn(slot))?;
                let fed_by = self.fed_by(gun, catalogue);
                let mut along = Grid::CARRIED
                    .into_iter()
                    .flat_map(|grid| self.in_grid(grid));
                let is_fed =
                    along.any(|p| p.item.count > 0 && fed_by.contains(&p.item.kind.as_str()));
                let usual = fed_by.first().filter(|_| !is_fed);
                usual.map(|&kind| kind.to_owned())
            })
            .collect();
        missing.dedup();
        missing
    }

    pub(super) fn in_grid(&self, wanted: Grid) -> impl Iterator<Item = &Packed> {
        self.things
            .values()
            .filter(move |p| matches!(p.place, Place::Tiles { grid, .. } if grid == wanted))
    }

    /// Whether `item` fits there, if `itself` were not in the way.
    pub(super) fn fits(
        &self,
        item: &Item,
        itself: Option<Id>,
        place: Place,
        catalogue: &Catalogue,
    ) -> Result<(), Refusal> {
        let kind = catalogue.kind(item).ok_or(Refusal::Unknown)?;
        if let Place::Worn(slot) = place
            && kind.worn != Some(slot.takes())
        {
            return Err(Refusal::WrongSlot);
        }
        if let Place::Fitted { to, at } = place {
            let host = self.get(to).filter(|_| Some(to) != itself);
            let host = catalogue.kind(&host.ok_or(Refusal::Unknown)?.item);
            let mount = host.and_then(|kind| kind.mounts.get(usize::from(at)));
            if !mount.is_some_and(|mount| mount.takes(&item.kind)) {
                return Err(Refusal::DoesNotFit);
            }
            self.suits_with(item, itself, place, &[], catalogue)?;
        }
        if let Place::Tiles { grid, .. } = place
            && self.is_secured(grid, catalogue)
            && !catalogue.can_be_secured(item)
        {
            return Err(Refusal::NotSecured);
        }
        let size = self.size_as(item, itself, catalogue);
        let area = Area::of(size.ok_or(Refusal::Unknown)?, place);
        if let (Some(area), Place::Tiles { grid, .. }) = (area, place) {
            let room = self.room(grid, catalogue);
            if area.right > u16::from(room.wide) || area.bottom > u16::from(room.high) {
                return Err(Refusal::Outside);
            }
        }
        for (id, other) in self.things().filter(|(id, _)| Some(*id) != itself) {
            let taken = match (place, other.place) {
                (Place::Worn(here), Place::Worn(there)) => here == there,
                (Place::Fitted { .. }, there) => place == there,
                (
                    Place::Tiles { grid: here, .. },
                    Place::Tiles {
                        grid: there, x, y, ..
                    },
                ) => {
                    // What begins right of it or below it is not in the way, however large it is.
                    let is_near = area.is_some_and(|area| {
                        u16::from(x) < area.right && u16::from(y) < area.bottom
                    });
                    let theirs = || {
                        let size = self.size_beside(id, itself, catalogue)?;
                        Area::of(size, other.place)
                    };
                    here == there
                        && is_near
                        && area.zip(theirs()).is_some_and(|(a, b)| a.overlaps(b))
                }
                _ => false,
            };
            if taken {
                return Err(Refusal::Taken);
            }
        }
        Ok(())
    }
}

/// The tiles something covers. Wider numbers, so that no place can overflow.
#[derive(Clone, Copy)]
struct Area {
    left: u16,
    top: u16,
    right: u16,
    bottom: u16,
}

impl Area {
    /// None if it does not lie on tiles.
    fn of(size: Size, place: Place) -> Option<Self> {
        let Place::Tiles { x, y, turned, .. } = place else {
            return None;
        };
        let size = size.turned(turned);
        let (left, top) = (u16::from(x), u16::from(y));
        Some(Self {
            left,
            top,
            right: left + u16::from(size.wide),
            bottom: top + u16::from(size.high),
        })
    }

    fn overlaps(self, other: Self) -> bool {
        self.left < other.right
            && other.left < self.right
            && self.top < other.bottom
            && other.top < self.bottom
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::stash::{Kind, Mount, Rounds, Worn};
    use crate::utils::rng::Rng;

    /// A gun takes both sights, and the second gun only one of them.
    pub fn catalogue() -> Catalogue {
        let kind = |size: Size, worn, holds, fed_by: Option<&str>| Kind {
            size,
            flipped: None,
            folds: false,
            longer: 0,
            grams: 100 * u32::from(size.wide) * u32::from(size.high),
            price: 100 * u32::from(size.wide) * u32::from(size.high),
            rounds: None,
            lasts: None,
            worn,
            holds,
            fed_by: fed_by.into_iter().map(Into::into).collect(),
            shells: 0,
            calibre: None,
            suits: Vec::new(),
            mounts: Vec::new(),
            rails: Vec::new(),
            reach: None,
        };
        let taking = |sights: &[&str]| Kind {
            mounts: vec![Mount::new(
                "sight",
                sights.iter().map(|&kind| kind.into()).collect(),
            )],
            ..kind(Size::new(4, 2), Some(Worn::Weapon), None, Some("magazine"))
        };
        let magazine = |id: &str, of: &str| -> (String, Kind) {
            let rounds = Rounds::Magazine {
                holds: 5,
                of: of.into(),
                family: "magazine".into(),
                empty: 50,
            };
            let kind = Kind {
                rounds: Some(rounds),
                price: 10,
                ..kind(Size::new(1, 2), None, None, None)
            };
            (id.into(), kind)
        };
        let loose = |id: &str| -> (String, Kind) {
            let kind = Kind {
                rounds: Some(Rounds::Loose { most: 8 }),
                price: 80,
                ..kind(Size::new(1, 1), None, None, None)
            };
            (id.into(), kind)
        };
        Catalogue::new([
            ("gun".into(), taking(&["dot", "irons"])),
            ("other gun".into(), taking(&["dot"])),
            (
                "fed gun".into(),
                Kind {
                    mounts: vec![Mount::new(
                        "magazine",
                        vec!["magazine".into(), "magazine of slugs".into()],
                    )],
                    ..taking(&[])
                },
            ),
            ("dot".into(), kind(Size::new(1, 1), None, None, None)),
            ("irons".into(), kind(Size::new(2, 1), None, None, None)),
            magazine("magazine", "ball"),
            magazine("magazine of slugs", "slug"),
            magazine("magazine of tracers", "tracer"),
            // It holds four, and two more with a longer tube.
            (
                "shotgun".into(),
                Kind {
                    mounts: vec![Mount::new("tube", vec!["long tube".into()])],
                    shells: 4,
                    fed_by: vec!["ball".into(), "slug".into()],
                    ..taking(&[])
                },
            ),
            (
                "long tube".into(),
                Kind {
                    shells: 2,
                    ..kind(Size::new(1, 1), None, None, None)
                },
            ),
            loose("ball"),
            loose("slug"),
            (
                "tracer".into(),
                Kind {
                    price: 160,
                    ..loose("tracer").1
                },
            ),
            (
                "box".into(),
                kind(
                    Size::new(2, 2),
                    Some(Worn::Container),
                    Some(Size::new(2, 2)),
                    None,
                ),
            ),
            (
                "bag".into(),
                kind(
                    Size::new(3, 3),
                    Some(Worn::Backpack),
                    Some(Size::new(4, 4)),
                    None,
                ),
            ),
        ])
    }

    /// Something of no use but to be on others, or to have others on it.
    pub fn of(size: Size, mounts: Vec<Mount>) -> Kind {
        Kind {
            size,
            flipped: None,
            folds: false,
            longer: 0,
            grams: 100,
            price: 100,
            rounds: None,
            lasts: None,
            worn: None,
            holds: None,
            fed_by: Vec::new(),
            shells: 0,
            calibre: None,
            suits: Vec::new(),
            mounts,
            rails: Vec::new(),
            reach: None,
        }
    }

    pub fn item(kind: &str) -> Item {
        catalogue().new_item(kind)
    }

    pub fn tiles(grid: Grid, x: u8, y: u8, turned: bool) -> Place {
        Place::Tiles { grid, x, y, turned }
    }

    pub fn at(x: u8, y: u8) -> Place {
        tiles(Grid::Stash, x, y, false)
    }

    /// The catalogue with a vest that has two pockets and a place for a plate, and the plate.
    fn with_vest() -> Catalogue {
        let takes = |kind: &str| Mount::new("front", vec![kind.into()]);
        let vest = Kind {
            worn: Some(Worn::Vest),
            holds: Some(Size::new(2, 1)),
            ..of(Size::new(2, 3), vec![takes("plate")])
        };
        let plate = Kind {
            lasts: Some(200),
            ..of(Size::new(2, 2), Vec::new())
        };
        let mut all = catalogue();
        all.0.insert("vest".into(), vest);
        all.0.insert("plate".into(), plate);
        all
    }

    #[test]
    fn pockets_are_there_while_the_vest_is_worn() {
        let all = with_vest();
        let mut stash = Stash::new(Size::new(6, 6));
        assert_eq!(stash.room(Grid::Vest, &all), Size::default());
        let vest = stash.add(all.new_item("vest"), at(0, 0), &all).unwrap();
        let ball = stash.add(all.new_item("ball"), at(4, 4), &all).unwrap();
        stash.quick_move(vest, &all).unwrap();
        assert_eq!(stash.get(vest).unwrap().place, Place::Worn(Slot::Vest));
        // Rounds go into a pocket, and are with their owner there.
        stash.quick_move(ball, &all).unwrap();
        let pocket = tiles(Grid::Vest, 0, 0, false);
        assert_eq!(stash.get(ball).unwrap().place, pocket);
        assert_eq!(stash.carried().count(), 2);
        // Taken off, it keeps what is in it.
        stash.put(vest, at(2, 0), &all).unwrap();
        let inside = tiles(Grid::Inside(vest), 0, 0, false);
        assert_eq!(stash.get(ball).unwrap().place, inside);
        assert_eq!(stash.carried().count(), 0);
        stash.put(vest, Place::Worn(Slot::Vest), &all).unwrap();
        assert_eq!(stash.get(ball).unwrap().place, pocket);
        stash.quick_move(ball, &all).unwrap();
        assert_eq!(stash.put(vest, pocket, &all), Err(Refusal::Outside));
        stash.put(vest, at(2, 0), &all).unwrap();
    }

    #[test]
    fn a_plate_goes_with_its_vest_and_is_worth_what_is_left_of_it() {
        let all = with_vest();
        let mut stash = Stash::new(Size::new(6, 6));
        let vest = all.new_item("vest");
        let vest = stash.add(vest, Place::Worn(Slot::Vest), &all).unwrap();
        let plate = all.new_item("plate");
        assert_eq!((plate.count, all.lasts(&plate)), (200, Some(200)));
        assert_eq!(all.most(&plate), None, "it has nothing to do with rounds");
        let plate = stash.add(plate, at(0, 0), &all).unwrap();
        stash.fit(plate, vest, &all).unwrap();
        assert_eq!(stash.carried().count(), 2);
        assert_eq!(stash.value(plate, &all), 100);
        stash.set_left(plate, 50);
        assert_eq!(stash.value(plate, &all), 25);
        stash.put(plate, at(0, 0), &all).unwrap();
        assert_eq!(stash.get(plate).unwrap().item.count, 50);
    }

    #[test]
    fn nothing_overlaps_or_sticks_out() {
        let all = catalogue();
        let mut stash = Stash::new(Size::new(6, 5));
        let gun = stash.add(item("gun"), at(0, 0), &all).unwrap();
        assert_eq!(
            stash.add(item("magazine"), at(3, 1), &all),
            Err(Refusal::Taken)
        );
        let magazine = stash.add(item("magazine"), at(4, 0), &all).unwrap();
        assert_eq!(stash.check(gun, at(3, 0), &all), Err(Refusal::Outside));
        assert_eq!(stash.check(gun, at(1, 0), &all), Err(Refusal::Taken));
        // It does not get in its own way.
        assert_eq!(stash.check(gun, at(0, 1), &all), Ok(()));
        assert_eq!(stash.check(gun, at(255, 255), &all), Err(Refusal::Outside));
        assert_eq!(stash.check(99, at(0, 0), &all), Err(Refusal::Unknown));
        // On its side it is 2 wide and 4 high.
        assert_eq!(stash.put(gun, tiles(Grid::Stash, 2, 1, true), &all), Ok(()));
        assert_eq!(
            stash.put(gun, tiles(Grid::Stash, 2, 2, true), &all),
            Err(Refusal::Outside)
        );
        assert_eq!(
            stash.get(gun).unwrap().place,
            tiles(Grid::Stash, 2, 1, true)
        );
        assert_eq!(stash.get(magazine).unwrap().place, at(4, 0));
    }

    #[test]
    fn worn_things_have_their_own_places() {
        let all = catalogue();
        let mut stash = Stash::new(Size::new(8, 8));
        let first = stash.add(item("gun"), at(0, 0), &all).unwrap();
        let second = stash.add(item("gun"), at(0, 2), &all).unwrap();
        let worn = Place::Worn(Slot::FirstWeapon);
        assert_eq!(
            stash.put(first, Place::Worn(Slot::Helmet), &all),
            Err(Refusal::WrongSlot)
        );
        assert_eq!(stash.put(first, worn, &all), Ok(()));
        assert_eq!(stash.put(second, worn, &all), Err(Refusal::Taken));
        assert_eq!(
            stash.put(second, Place::Worn(Slot::SecondWeapon), &all),
            Ok(())
        );
        assert_eq!(stash.missing(&all), ["magazine"]);
    }

    #[test]
    fn a_backpack_gives_room_while_it_is_worn() {
        let all = catalogue();
        let mut stash = Stash::new(Size::new(8, 8));
        let magazine = stash.add(item("magazine"), at(7, 0), &all).unwrap();
        let inside = tiles(Grid::Backpack, 3, 2, false);
        assert_eq!(stash.put(magazine, inside, &all), Err(Refusal::Outside));
        let bag = stash.add(item("bag"), at(0, 0), &all).unwrap();
        let worn = Place::Worn(Slot::Backpack);
        stash.put(bag, worn, &all).unwrap();
        assert_eq!(stash.put(magazine, inside, &all), Ok(()));
        // It cannot go into itself.
        let itself = tiles(Grid::Backpack, 0, 0, false);
        assert_eq!(stash.put(bag, itself, &all), Err(Refusal::NotEmpty));
        assert_eq!(stash.put(bag, worn, &all), Ok(()));
        stash.put(magazine, at(7, 0), &all).unwrap();
        assert_eq!(stash.put(bag, itself, &all), Err(Refusal::Outside));
        assert_eq!(stash.put(bag, at(0, 0), &all), Ok(()));
    }

    /// Whatever is tried, no tile is ever covered twice.
    #[test]
    fn any_moves_leave_everything_in_a_place_of_its_own() {
        let all = catalogue();
        let mut rng = Rng::new(3);
        let mut stash = Stash::new(Size::new(8, 8));
        for (kind, place) in [
            ("gun", at(0, 0)),
            ("gun", at(0, 2)),
            ("bag", at(0, 4)),
            ("magazine", at(4, 0)),
            ("magazine", at(5, 0)),
            ("dot", at(6, 0)),
            ("irons", at(6, 1)),
        ] {
            stash.add(item(kind), place, &all).unwrap();
        }
        let mut moved = 0;
        for _ in 0..20_000 {
            let id = rng.below(7);
            let place = if rng.below(3) == 0 {
                Place::Worn(Slot::ALL[rng.below(Slot::ALL.len() as u32) as usize])
            } else if rng.below(3) == 0 {
                moved += u32::from(stash.fit(id, rng.below(7), &all).is_ok());
                Place::Fitted {
                    to: rng.below(8),
                    at: rng.below(2) as u8,
                }
            } else {
                let grid = [Grid::Stash, Grid::Backpack][rng.below(2) as usize];
                let (x, y) = (rng.below(9) as u8, rng.below(9) as u8);
                tiles(grid, x, y, rng.below(2) == 0)
            };
            moved += u32::from(stash.put(id, place, &all).is_ok());
            // Each thing still fits where it is, with all the others in the way.
            for (id, packed) in stash.things() {
                assert_eq!(stash.check(id, packed.place, &all), Ok(()), "{stash:?}");
            }
            assert_eq!(stash.things().count(), 7);
        }
        assert!(moved > 1000, "{moved}");
    }

    #[test]
    fn what_is_thrown_away_is_gone_with_all_that_is_in_it() {
        let all = catalogue();
        let mut stash = Stash::new(Size::new(8, 8));
        let bag = stash.add(item("bag"), at(0, 0), &all).unwrap();
        let magazine = stash.add(item("magazine"), at(7, 0), &all).unwrap();
        stash.put(bag, Place::Worn(Slot::Backpack), &all).unwrap();
        let inside = tiles(Grid::Backpack, 0, 0, false);
        stash.put(magazine, inside, &all).unwrap();
        assert_eq!(stash.throw_away(magazine, &all), Ok(()));
        assert_eq!(stash.throw_away(magazine, &all), Err(Refusal::Unknown));
        let magazine = stash.add(item("magazine"), inside, &all).unwrap();
        stash.put(bag, at(0, 0), &all).unwrap();
        assert_eq!(stash.throw_away(bag, &all), Ok(()));
        assert_eq!(stash.get(magazine), None);
        assert_eq!(stash.things().count(), 0);
    }
}
