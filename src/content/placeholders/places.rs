//! The places on things, what goes there, and what each part needs first or cannot be with. It all
//! comes from the core pack: from its files, and from the points of its models.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};

use anyhow::{Context, Result};
use backup_sim::stash::{Mount, Rail, Side, Slots, Terms};

use super::fitted_kind;
use crate::content::models::{self, Shape, bolted, rails};
use crate::content::pack;

/// The ids of what goes to each place, by the names of those.
type Places = BTreeMap<String, Vec<String>>;

/// The rail that a part is clamped to at a place of this name.
pub fn side(place: &str) -> Option<Side> {
    match place {
        "sight" | "canted" | "magnifier" | "top_2" => Some(Side::Top),
        "left" | "left_2" => Some(Side::Left),
        "right" | "right_2" => Some(Side::Right),
        "under" | "under_2" => Some(Side::Below),
        _ => None,
    }
}

/// The point of a model that a second place on a rail has, and whether the first one has to have a slot
/// there. Any other place has a point of its own name.
pub fn first_of(place: &str) -> Option<&'static str> {
    match place {
        "top_2" => Some("sight"),
        "left_2" => Some("left"),
        "right_2" => Some("right"),
        "under_2" => Some("under"),
        _ => None,
    }
}

/// The point that a second sight or a magnifier is at where a gun has none for it: on the rail of the
/// first one.
pub fn shares(place: &str) -> Option<&'static str> {
    matches!(place, pack::CANTED | pack::MAGNIFIER).then_some("sight")
}

/// What a part adds to a gun along its length, from its front to its rear.
struct Along {
    spots: BTreeMap<String, f32>,
    /// On which side, where the rearmost slot begins, and how many there are.
    rows: Vec<(Side, f32, u8)>,
    /// For sections of rail.
    holes: bolted::Holes,
}

impl Along {
    /// What stays of a shape when nothing is at these places.
    fn of(shape: &Shape, places: &[&str]) -> Self {
        let spots = shape.spots(places).map(|(name, at)| (name.to_owned(), at));
        let mut spots: BTreeMap<String, f32> = spots.collect();
        // What has holes, or goes into some, has only what it says.
        let is_plain = !bolted::MOUNTS.iter().any(|(at, _)| spots.contains_key(*at));
        if let (Some(&left), None, true) = (spots.get("left"), spots.get("right"), is_plain) {
            spots.insert("right".into(), left);
        }
        let rows = shape.all_rows().iter();
        let rows = rows.filter(|row| !shape.is_part_of(row.piece, places));
        let mut holes = shape.holes();
        holes.retain(|at, _| spots.contains_key(at));
        Self {
            spots,
            holes,
            rows: rows.map(|row| (row.side, row.from, row.slots)).collect(),
        }
    }
}

/// The rows that a gun can have, with where the first slot of each side is.
#[derive(Clone, Debug, Default)]
pub struct Rails {
    pub all: Vec<Rail>,
    /// Where the rearmost slot of a side begins, in voxels from the front of the gun as its model is.
    pub first: BTreeMap<Side, f32>,
}

/// What was read of a part.
struct Sheet {
    /// The names of the points of its model.
    points: Vec<String>,
    tags: Vec<String>,
    terms: pack::Terms,
}

/// The parts that were looked at, by their ids.
#[derive(Default)]
pub(super) struct Sheets(BTreeMap<String, Sheet>);

/// What is known of parts already, by their folders. It takes a while to read all the models, and they do not
/// change.
static KNOWN: Mutex<BTreeMap<String, Arc<Along>>> = Mutex::new(BTreeMap::new());

/// A thing as it is at a place.
fn known(place: &str, id: &str) -> Result<Arc<Along>> {
    let all = || KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
    let folder = bolted::folder(place, &pack::Item::folder(id)?);
    if let Some(found) = all().get(&folder) {
        return Ok(found.clone());
    }
    let new = Arc::new(Along::of(&Shape::load(&folder)?, &[]));
    all().insert(folder, new.clone());
    Ok(new)
}

/// Where the rearmost slot of each side begins on a gun, by its folder, in voxels from its front as its
/// model is.
pub fn first_slots(gun: &str) -> Result<Arc<BTreeMap<Side, f32>>> {
    static FOUND: Mutex<BTreeMap<String, Arc<BTreeMap<Side, f32>>>> = Mutex::new(BTreeMap::new());
    let all = || FOUND.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(found) = all().get(gun) {
        return Ok(found.clone());
    }
    let rails = Sheets::rails(&pack::Weapon::load(gun)?.places, &Shape::load(gun)?)?;
    let new = Arc::new(rails.first);
    all().insert(gun.to_owned(), new.clone());
    Ok(new)
}

impl Sheets {
    fn read(&mut self, id: &str) -> Result<&Sheet> {
        if !self.0.contains_key(id) {
            let folder = pack::Item::folder(id)?;
            let item = pack::Item::load(&folder)?;
            let sheet = Sheet {
                points: models::points(&folder)?,
                tags: item.tags,
                terms: pack::Terms {
                    needs: item.needs,
                    not_with: item.not_with,
                },
            };
            self.0.insert(id.to_owned(), sheet);
        }
        self.0.get(id).context("it was just read")
    }

    /// All places of a thing. `shape` is that of a gun, and `parts` is what only this one says of
    /// some parts.
    pub fn mounts(
        &mut self,
        places: &Places,
        shape: Option<&Shape>,
        rails: &[Rail],
        needed: &[String],
        parts: &BTreeMap<String, pack::Terms>,
    ) -> Result<Vec<Mount>> {
        // Two things are only beside each other where there are slots to tell them apart.
        let has_rail = |name: &str| {
            let is_there = |side| rails.iter().any(|rail| rail.side == side);
            first_of(name).is_none() || side(name).is_some_and(is_there)
        };
        let there = places.iter().filter(|(name, _)| has_rail(name));
        let all = there.map(|(name, ids)| {
            let takes = ids.iter().map(|id| fitted_kind(id).map(Into::into));
            let mut mount = Mount::new(name, takes.collect::<Result<_>>()?);
            mount.is_needed = needed.contains(name);
            mount.is_rear = name == pack::MAGNIFIER;
            let side = side(name).or_else(|| bolted::side(name));
            mount.side = side.filter(|_| shape.is_some());
            if let Some(shape) = shape {
                if let Some((kinds, at)) = self.below(name, places, shape)? {
                    mount.terms.needs.push(kinds);
                    mount.terms.at = at;
                }
                for (id, kind) in ids.iter().zip(&mount.takes) {
                    let own = self.read(id)?.terms.clone();
                    let mut terms = Terms::default();
                    for all in [Some(&own), parts.get(id)].into_iter().flatten() {
                        self.add(all, places, &mut terms)?;
                    }
                    terms.needs.extend(holed(name, id, places, shape)?);
                    if terms != Terms::default() {
                        mount.parts.insert(kind.clone(), terms);
                    }
                }
            }
            Ok(mount)
        });
        all.collect()
    }

    /// The kinds one of which has to be on a gun for it to have this place, if it does not always:
    /// all at the place that it is on, or those whose own model has a point of that name. With them
    /// come the places where they have to be, if that matters.
    fn below(&mut self, name: &str, places: &Places, shape: &Shape) -> Result<Option<Below>> {
        let kinds = |ids: &[String]| {
            let kinds = ids.iter().map(|id| fitted_kind(id).map(Into::into));
            kinds
                .collect::<Result<_>>()
                .map(|kinds| Some((kinds, Vec::new())))
        };
        let name = first_of(name).unwrap_or(name);
        let has_sections =
            |(at, on): &&(&str, &str)| (*at == name || *on == name) && places.contains_key(*at);
        if bolted::MOUNTS.iter().find(has_sections).is_some() {
            return brought(name, places, shape);
        }
        // What has a side has both.
        let other = if name == "right" { "left" } else { name };
        let on = shape.on(name);
        let on = on.or_else(|| shape.on("left").filter(|_| name == "right"));
        if let Some(on) = on {
            return places.get(on).map_or(Ok(None), |ids| kinds(ids));
        }
        // Parts at more than one place can bring it, as a cover and a mount at the side both have a rail.
        let mut bring = Vec::new();
        // What is clamped beside the barrel has such a point for itself, and brings none.
        let holds = |place: &str| match side(place) {
            Some(Side::Top) => place != "top_2" && place != name,
            Some(_) => false,
            None => place != name,
        };
        for (_, ids) in places.iter().filter(|(place, _)| holds(place)) {
            for id in ids {
                let points = &self.read(id)?.points;
                if points.iter().any(|point| point == name || point == other) {
                    bring.push(id.clone());
                }
            }
        }
        match shares(name) {
            Some(other) if bring.is_empty() => return self.below(other, places, shape),
            _ => anyhow::ensure!(!bring.is_empty(), "nothing has a place {name}"),
        }
        kinds(&bring)
    }

    /// Every rail that there can be on a gun: its own, and those of whatever can be on it, each with what
    /// it takes for it to be there.
    pub fn rails(places: &Places, shape: &Shape) -> Result<Rails> {
        let names: Vec<&str> = places.keys().map(String::as_str).collect();
        // What is there, where it begins, and the kinds it takes, each on the one before it.
        let bare = Along::of(shape, &names);
        let mut rows = Vec::new();
        // The holes with a section in some of them, and where that goes by itself.
        let mut bolted_in = Vec::new();
        let mut next = vec![(bare, Vec::new())];
        while let Some((along, needs)) = next.pop() {
            for (place, at) in &along.spots {
                // What is clamped to a rail brings none that others could go on.
                let Some(ids) = places.get(place).filter(|_| side(place).is_none()) else {
                    continue;
                };
                for id in ids {
                    let part = known(place, id)?;
                    let Some(foot) = part.spots.get(place) else {
                        continue;
                    };
                    let mut at = *at;
                    let mut needs: Vec<(String, String)> = needs.clone();
                    needs.push((place.clone(), fitted_kind(id)?.into()));
                    if let Some(side) = bolted::side(place) {
                        let takes = bolted::takes(&pack::Item::folder(id)?)?;
                        let takes = takes.filter(|takes| takes.fit(&along.holes, place));
                        let Some(takes) = takes else { continue };
                        let spot = |name: &str| along.spots.get(name).copied();
                        let there = bolted::place(place, &takes, None, spot)?;
                        at = there.at;
                        bolted_in.push(Rail {
                            side,
                            slots: Slots::row(0, along.holes[place].1),
                            terms: with(&needs),
                            usual: BTreeMap::from([(place.clone(), there.hole)]),
                        });
                    }
                    let by = at - foot;
                    let spots = part.spots.iter().filter(|(name, _)| *name != place);
                    let spots = spots.map(|(name, at)| (name.clone(), at + by));
                    let on_it = Along {
                        spots: spots.collect(),
                        holes: part.holes.clone(),
                        rows: part
                            .rows
                            .iter()
                            .map(|&(s, at, n)| (s, at + by, n))
                            .collect(),
                    };
                    next.push((on_it, needs));
                }
            }
            rows.push((along, needs));
        }
        let mut first: BTreeMap<Side, f32> = BTreeMap::new();
        for &(side, from, _) in rows.iter().flat_map(|(along, _)| &along.rows) {
            let rearmost = first.entry(side).or_insert(from);
            *rearmost = rearmost.max(from);
        }
        let mut all = bolted_in;
        for (along, needs) in rows {
            all.extend(along.holes.iter().filter_map(|(mount, (_, many))| {
                Some(Rail {
                    side: bolted::side(mount)?,
                    slots: Slots::row(0, *many),
                    terms: with(&needs),
                    usual: BTreeMap::new(),
                })
            }));
            for &(on, from, many) in &along.rows {
                let count = |at: f32| rails::number(first[&on], at);
                let usual = along
                    .spots
                    .iter()
                    .filter(|(name, _)| side(name) == Some(on));
                all.push(Rail {
                    side: on,
                    slots: Slots::row(count(from), many),
                    terms: with(&needs),
                    usual: {
                        let all = usual.map(|(name, at)| (name.clone(), count(*at)));
                        let mut all: BTreeMap<String, u8> = all.collect();
                        // What is on top beside a sight is as far ahead as it can be, and the others
                        // are beside the first.
                        for second in ["left_2", "right_2", "under_2"] {
                            let first = first_of(second).and_then(|first| all.get(first).copied());
                            all.extend(first.map(|slot| (second.to_owned(), slot)));
                        }
                        if on == Side::Top {
                            let last = count(from).saturating_add(many.saturating_sub(1));
                            all.insert("top_2".into(), last);
                            // Without a point of its own it is ahead of the first sight.
                            all.entry(pack::CANTED.into()).or_insert(last);
                        }
                        all
                    },
                });
            }
        }
        Ok(Rails { all, first })
    }

    /// Add what a file says, with its tags as the kinds that they mean on this gun.
    fn add(&mut self, from: &pack::Terms, places: &Places, to: &mut Terms) -> Result<()> {
        let mut meant = |entries: &[String]| -> Result<Vec<String>> {
            let mut kinds = Vec::new();
            for id in places.values().flatten() {
                let tags = &self.read(id)?.tags;
                if entries.iter().any(|one| pack::Terms::means(one, id, tags)) {
                    kinds.push(fitted_kind(id)?.into());
                }
            }
            Ok(kinds)
        };
        for list in &from.needs {
            to.needs.push(meant(list)?);
        }
        to.not_with.extend(meant(&from.not_with)?);
        Ok(())
    }
}

/// What it takes for something to be there that is on all of these, by their places.
fn with(needs: &[(String, String)]) -> Terms {
    Terms {
        needs: needs.iter().map(|(_, kind)| vec![kind.clone()]).collect(),
        at: needs.iter().map(|(at, _)| at.clone()).collect(),
        not_with: Vec::new(),
    }
}

/// Some kinds, and the places that one of them has to be at.
type Below = (Vec<String>, Vec<String>);

/// What brings a place on a gun on which sections of rail can be bolted: the handguards and sections that
/// have it. None if it is on the gun itself.
fn brought(name: &str, places: &Places, shape: &Shape) -> Result<Option<Below>> {
    let names: Vec<&str> = places.keys().map(String::as_str).collect();
    if Along::of(shape, &names).spots.contains_key(name) {
        return Ok(None);
    }
    let (mut kinds, mut at) = (Vec::new(), Vec::new());
    let others = places.iter().filter(|(place, _)| side(place).is_none());
    for (place, ids) in others.filter(|(place, _)| *place != name) {
        for id in ids {
            if known(place, id)?.spots.contains_key(name) {
                kinds.push(fitted_kind(id)?.into());
                at.push(place.clone());
            }
        }
    }
    at.dedup();
    anyhow::ensure!(!kinds.is_empty(), "nothing has a place {name}");
    Ok(Some((kinds, at)))
}

/// The kinds that have the holes for a section at this place, if it is one. None if the gun has them.
fn holed(name: &str, id: &str, places: &Places, shape: &Shape) -> Result<Option<Vec<String>>> {
    let Some(takes) = bolted::takes(&pack::Item::folder(id)?)? else {
        return Ok(None);
    };
    let names: Vec<&str> = places.keys().map(String::as_str).collect();
    if takes.fit(&Along::of(shape, &names).holes, name) {
        return Ok(None);
    }
    let mut kinds = Vec::new();
    for id in places.get("handguard").into_iter().flatten() {
        if takes.fit(&known("handguard", id)?.holes, name) {
            kinds.push(fitted_kind(id)?.into());
        }
    }
    Ok(Some(kinds))
}

#[cfg(test)]
mod tests {
    use backup_sim::stash::{
        Catalogue, Grid, Id, Item, Packed, Place, Refusal, Side, Size, Slots, Stash,
    };

    use super::super::*;
    use super::pack::{Container, Npc};

    const BENCH: Size = Size::new(60, 60);

    /// A gun with nothing in it that is loaded, as it comes, on an empty bench.
    fn bench(gun: &str, catalogue: &Catalogue) -> (Stash, Id) {
        let mut stash = Stash::new(BENCH);
        let gun = catalogue.new_item(gun);
        let id = stash.add_anywhere(&gun, Grid::Stash, catalogue).unwrap();
        fit_usual(&mut stash, id, catalogue).unwrap();
        stash.set_magazine(id, None, catalogue);
        (stash, id)
    }

    /// Something new, where no gun reaches it, however long it gets.
    fn beside(stash: &mut Stash, item: &Item, catalogue: &Catalogue) -> Id {
        let (grid, turned) = (Grid::Stash, false);
        let mut places = (10..BENCH.high)
            .flat_map(|y| (0..BENCH.wide).map(move |x| Place::Tiles { grid, x, y, turned }));
        let added = places.find_map(|place| stash.add(item.clone(), place, catalogue).ok());
        added.unwrap()
    }

    fn mounts(kind: &str, catalogue: &Catalogue) -> Vec<Mount> {
        let kind = catalogue.kind(&catalogue.new_item(kind));
        kind.map_or(Vec::new(), |kind| kind.mounts.clone())
    }

    /// Whether a list with one to choose from says something that is on the gun.
    fn is_met(kinds: &[String], stash: &Stash, id: Id) -> bool {
        let mut on = stash.fitted(id);
        on.any(|(_, _, on)| kinds.contains(&on.item.kind))
    }

    /// Without the rules that did it: what is on a gun has what it needs, and nothing that it cannot
    /// be with.
    fn is_like_a_real_one(stash: &Stash, id: Id, catalogue: &Catalogue) {
        assert_eq!(stash.is_sound(id, catalogue), Ok(()));
        let mounts = mounts(&stash.get(id).unwrap().item.kind, catalogue);
        for (at, _, on) in stash.fitted(id) {
            let mount = &mounts[usize::from(at)];
            let own = mount.parts.get(&on.item.kind);
            for terms in [Some(&mount.terms), own].into_iter().flatten() {
                let has_all = terms.needs.iter().all(|kinds| is_met(kinds, stash, id));
                assert!(has_all, "{} lacks something", on.item.kind);
                assert!(!is_met(&terms.not_with, stash, id), "{}", on.item.kind);
            }
        }
    }

    #[test]
    fn what_a_gun_comes_with_is_in_slots() {
        let all = catalogue().unwrap();
        let guns = things().filter(|thing| thing.worn == Some(Worn::Weapon));
        for gun in guns {
            let (stash, id) = bench(gun.id, &all);
            let kind = all.kind(&stash.get(id).unwrap().item).unwrap();
            let rails = Side::ALL.map(|side| (side, stash.rail(id, side, &all)));
            let on = stash.fitted(id).filter_map(|(at, _, on)| {
                let mount = &kind.mounts[usize::from(at)];
                Some((mount.name.as_str(), mount.side?, on))
            });
            let on: Vec<_> = on
                .map(|(n, side, on)| (n, side, on.item.slot, all.kind(&on.item).unwrap().reach))
                .collect();
            println!(
                "{} {:?} on {:?}",
                gun.id,
                rails.map(|(_, s)| (s.each().next(), s.count())),
                on
            );
            for (name, side, slot, reach) in on {
                let (_, rail) = rails.iter().find(|(of, _)| *of == side).unwrap();
                if let (false, Some(reach)) = (rail.is_empty(), reach) {
                    assert!(
                        reach.fits(slot.unwrap(), *rail, Slots::NONE),
                        "{} {name}",
                        gun.id
                    );
                }
            }
        }
    }

    /// Beside a handguard with holes nothing goes without a section of rail, and one on the left is none for
    /// what is on the right. What is missing goes on first by itself, where it has to be.
    #[test]
    fn a_handguard_with_holes_needs_a_section_first() {
        let all = catalogue().unwrap();
        let sides = [
            ("left", "shurfire_torch"),
            ("right", "lazer_box"),
            ("under", "slanted_foregrip"),
        ];
        for gun in [
            "mk7", "canis", "huntx", "hyna", "jukebox", "xrc", "novacain", "giselle",
        ] {
            let gun = format!("placeholder:{gun}");
            let mounts = mounts(&gun, &all);
            let at = |name: &str| {
                let at = mounts.iter().position(|mount| mount.name == name);
                u8::try_from(at.unwrap_or_else(|| panic!("no {name} on {gun}"))).unwrap()
            };
            for (i, (side, part)) in sides.into_iter().enumerate() {
                let part = format!("placeholder:{part}");
                let (mut stash, id) = bench(&gun, &all);
                let (other, thing) = sides[(i + 1) % 3];
                for name in [None, Some(other)] {
                    if let Some(name) = name {
                        let thing = format!("placeholder:{thing}");
                        let steps = stash.steps(id, at(name), &thing, &all).unwrap();
                        let (mount, section) = &steps.first[0];
                        let section = all.new_item(section);
                        stash.fit_all(id, vec![(*mount, section)], &all).unwrap();
                    }
                    let steps = stash.steps(id, at(side), &part, &all);
                    let steps = steps.unwrap_or_else(|| panic!("{part} on {gun}"));
                    let first: Vec<_> = steps.first.iter().map(|(at, _)| *at).collect();
                    assert_eq!(first, [at(&format!("{side}_mount"))], "{side} of {gun}");
                    let alone = stash.fit_all(id, vec![(at(side), all.new_item(&part))], &all);
                    assert_eq!(
                        alone.unwrap_err().1,
                        Refusal::NothingToBeOn,
                        "{side} of {gun}"
                    );
                }
                let steps = stash.steps(id, at(side), &part, &all).unwrap();
                let new = steps
                    .first
                    .iter()
                    .map(|(at, kind)| (*at, all.new_item(kind)));
                let new = new.chain([(at(side), all.new_item(&part))]).collect();
                stash.fit_all(id, new, &all).unwrap();
            }
        }
    }

    /// Lights and lasers go on every side that has a rail, several of them, each in slots of its own, and a
    /// gun with all of that on it can be drawn.
    #[test]
    fn a_rail_holds_more_than_one_thing() {
        let all = catalogue().unwrap();
        let (mut stash, gun) = bench("placeholder:mk4", &all);
        let places = ["right", "right_2", "left", "left_2", "top_2"];
        for (place, part) in places.into_iter().zip([
            "peck_15",
            "shurfire_torch",
            "lazer_box",
            "lazer_box",
            "shurfire_torch",
        ]) {
            let item = all.new_item(&format!("placeholder:{part}"));
            let id = stash.add_anywhere(&item, Grid::Stash, &all).unwrap();
            let mounts = mounts("placeholder:mk4", &all);
            let at = mounts.iter().position(|mount| mount.name == place);
            let at = u8::try_from(at.unwrap_or_else(|| panic!("no {place}"))).unwrap();
            let fitted = stash.fit_at(id, Place::Fitted { to: gun, at }, &all);
            // One of these is as long as most of the rail.
            let has_room = place != "right_2";
            assert_eq!(fitted.is_ok(), has_room, "{part} at {place}: {fitted:?}");
            assert!(!has_room || stash.is_seated(id, &all), "{place}");
        }
        for gun in weapons() {
            let folder = things()
                .find(|thing| thing.id == gun)
                .unwrap()
                .model
                .unwrap();
            let own = new_gun(folder).unwrap();
            for mount in mounts(gun, &all) {
                if super::side(&mount.name).is_none() || mount.name == "sight" {
                    continue;
                }
                for part in &mount.takes {
                    let part = things().find(|thing| thing.id == part).unwrap();
                    let with = own.clone().with(&mount.name, part.model.unwrap());
                    let drawn = Shape::of_gun(&with);
                    let needs_a_rail = drawn.as_ref().is_err_and(|error| {
                        format!("{error:#}").contains("the gun has no such point")
                    });
                    assert!(
                        drawn.is_ok() || needs_a_rail,
                        "{gun} {} {}: {:?}",
                        mount.name,
                        part.id,
                        drawn.err()
                    );
                }
            }
        }
    }

    /// What a gun comes with is drawn where it always was, or up to half a slot from there, and each slot
    /// further is 10 mm ahead.
    #[test]
    fn a_part_is_drawn_where_its_slot_is() {
        let all = catalogue().unwrap();
        let guns = things().filter(|thing| thing.worn == Some(Worn::Weapon));
        let mut wrong = Vec::new();
        for gun in guns {
            let (stash, id) = bench(gun.id, &all);
            let kind = all.kind(&stash.get(id).unwrap().item).unwrap();
            let plain = new_gun(gun.model.unwrap()).unwrap();
            let at = |gun: &Gun, place: &str| {
                let shape = Shape::of_gun(gun).unwrap();
                shape.point(place).unwrap()[2] - shape.point("grip").unwrap()[2]
            };
            for (place, part, on) in stash.fitted(id) {
                let name = kind.mounts[usize::from(place)].name.as_str();
                let Some(slot) = on.item.slot.filter(|_| stash.is_seated(part, &all)) else {
                    continue;
                };
                let [old, here, ahead] = [
                    plain.clone(),
                    plain.clone().in_slot(name, slot),
                    plain.clone().in_slot(name, slot + 1),
                ]
                .map(|gun| at(&gun, name));
                // That of the MN40GL stood out over the end of its rail.
                let most = if gun.id.ends_with("mn40gl") { 8.0 } else { 2.0 };
                if (here - old).abs() > most || here - ahead != super::rails::EVERY {
                    wrong.push(format!("{} {name} {slot}: {old} {here} {ahead}", gun.id));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Every part of the pack can be put on every gun that says that it takes it, by doing what the
    /// game says has to be done before. So nothing needs itself, or what can never be there.
    #[test]
    fn every_part_goes_on_every_gun_that_takes_it() {
        let catalogue = catalogue().unwrap();
        let mut most = 0;
        let mut full = Vec::new();
        for gun in weapons() {
            let (new, id) = bench(gun, &catalogue);
            is_like_a_real_one(&new, id, &catalogue);
            for (at, mount) in (0u8..).zip(&mounts(gun, &catalogue)) {
                'parts: for part in mount.takes.iter().filter(|_| mount.name != MAGAZINE) {
                    let mut stash = new.clone();
                    let steps = stash.steps(id, at, part, &catalogue);
                    let steps = steps.unwrap_or_else(|| panic!("{part} can never be on {gun}"));
                    most = most.max(steps.first.len());
                    for (at, kind) in &steps.off {
                        let is_it = |(place, _, on): &(u8, Id, &Packed)| {
                            place == at && on.item.kind == *kind
                        };
                        let there = stash.fitted(id).find(is_it).map(|(_, id, _)| id);
                        let Some(there) = there else { continue };
                        stash.lay_down(there, Grid::Stash, &catalogue).unwrap();
                    }
                    for (at, kind) in steps.first.iter().chain([&(at, part.clone())]) {
                        let new = catalogue.new_item(kind);
                        let new = beside(&mut stash, &new, &catalogue);
                        let place = Place::Fitted { to: id, at: *at };
                        let went = stash.fit_at(new, place, &catalogue);
                        // A short rail can be full of what the gun comes with.
                        if went == Err(Refusal::NoSlot) {
                            full.push(format!("{gun} {} {part}", mount.name));
                            continue 'parts;
                        }
                        assert_eq!(went, Ok(()), "{kind} for {part} on {gun}: {steps:?}");
                    }
                    let mut on = stash.fitted(id);
                    assert!(on.any(|(place, _, on)| place == at && on.item.kind == *part));
                    is_like_a_real_one(&stash, id, &catalogue);
                }
            }
        }
        assert!(most >= 2, "some need two others first");
        println!("no room as they come: {full:#?}");
        let may = |one: &String| {
            [" top_2 ", " canted ", " magnifier "]
                .iter()
                .any(|at| one.contains(at))
        };
        assert!(full.iter().all(may), "{full:#?}");
    }

    /// What others carry, and what lies around.
    #[test]
    fn every_gun_of_the_pack_could_be_a_real_one() {
        let catalogue = catalogue().unwrap();
        let bare = |name: &String| name.trim_end_matches(".json").to_owned();
        let npcs = pack::names("npcs").unwrap();
        let npcs = npcs.iter().filter(|name| name.ends_with(".json"));
        let npcs = npcs.map(|name| Npc::load(&bare(name)).unwrap());
        let carried = npcs.flat_map(|npc| npc.things().cloned().collect::<Vec<_>>());
        let containers = pack::names("containers").unwrap();
        let containers = containers.iter().filter(|name| name.ends_with(".json"));
        let lies = containers.flat_map(|name| Container::load(&bare(name)).unwrap().things);
        let mut guns = 0;
        for thing in carried.chain(lies) {
            let kind = kind(&thing.item).unwrap();
            if !is_gun(kind) {
                continue;
            }
            guns += 1;
            let mut parts = comes_with(kind).unwrap();
            // It is one that suits the parts, as on a body.
            parts.remove(MAGAZINE);
            for (place, on) in &thing.fitted {
                parts.insert(place.clone(), super::super::kind(on).unwrap());
            }
            let (mut stash, new) = (Stash::new(BENCH), catalogue.new_item(kind));
            let id = stash.add_anywhere(&new, Grid::Stash, &catalogue).unwrap();
            let parts = parts.iter();
            let parts = parts.map(|(place, on)| (place.as_str(), catalogue.new_item(on)));
            fit_all(&mut stash, id, parts, &catalogue).unwrap();
            is_like_a_real_one(&stash, id, &catalogue);
        }
        assert!(guns >= 5, "{guns}");
    }

    /// A gun with these parts on it, and what comes of putting another one on.
    fn try_on(
        catalogue: &Catalogue,
        gun: &str,
        before: &[&str],
        part: &str,
    ) -> (Result<(), Refusal>, Stash, Id) {
        let (mut stash, id) = bench(&format!("placeholder:{gun}"), catalogue);
        let mut fit = |kind: &str, makes_way: bool| {
            let item = catalogue.new_item(&format!("placeholder:{kind}"));
            let part = beside(&mut stash, &item, catalogue);
            let Ok(Place::Fitted { at, .. }) = stash.mount(part, id, catalogue) else {
                panic!("{kind} is not for {gun}")
            };
            let off = stash.in_the_way(id, at, &item, Some(part), catalogue);
            for off in off.into_iter().filter(|_| makes_way) {
                stash.lay_down(off, Grid::Stash, catalogue).unwrap();
            }
            stash.fit(part, id, catalogue)
        };
        for kind in before {
            fit(kind, true).unwrap();
        }
        let went = fit(part, false);
        (went, stash, id)
    }

    /// What needs something first is refused without it, and comes off with it.
    #[test]
    fn real_pairs_need_each_other_and_exclude_each_other() {
        let catalogue = catalogue().unwrap();
        for (gun, first, part) in [
            ("hyna", "second_cut_bolt", "dtt_hyna"),
            ("mk4", "shurfire_prong", "shurfire_hush"),
            ("mk4", "jaymack_brake", "sandbag_can"),
            ("mk7", "jaymack_brake_30", "sandbag_can"),
            ("huntx", "mk7_hider", "slacks_can"),
            ("xrc", "sherry_bomb_xrc", "pork_shop"),
            ("huntx", "spurr_mount", "nightfarce_attacker"),
            ("mk16", "mk4_barrel", "mk4_handguard"),
            ("novacain", "mk16_barrel", "mk16_handguard"),
            ("smg9", "rear_rail", "cheeky_stock"),
            ("saba", "hind_leg_rail", "eyeotek_holo"),
            ("bernard", "eww_rail", "red_dot"),
            ("g9", "zebra_slide", "red_dot"),
            ("mk4", "scalawag_leap", "maelstrom_rasor"),
            ("mk4", "eyeotek_holo", "eyeotek_g30"),
            ("smg9", "maelstrom_sparq", "apollo_micro_d3x"),
        ] {
            let needs = Err(Refusal::NothingToBeOn);
            assert_eq!(
                try_on(&catalogue, gun, &[], part).0,
                needs,
                "{part} on {gun}"
            );
            let (went, mut stash, id) = try_on(&catalogue, gun, &[first], part);
            assert_eq!(went, Ok(()), "{part} on {gun}");
            let on = |stash: &Stash, kind: &str| {
                let kind = format!("placeholder:{kind}");
                let mut on = stash.fitted(id);
                on.find(|(_, _, on)| on.item.kind == kind)
                    .map(|(_, id, _)| id)
            };
            let below = on(&stash, first).unwrap();
            let along = on(&stash, part).unwrap();
            assert!(stash.comes_off_with(below, &catalogue).contains(&along));
            let things = stash.things().count();
            stash.lay_down(below, Grid::Stash, &catalogue).unwrap();
            assert_eq!((on(&stash, first), on(&stash, part)), (None, None));
            assert_eq!(stash.things().count(), things, "nothing is lost");
        }
        for (gun, one, other) in [
            ("mk4", "dtt_ar15", "feather_bolt"),
            ("giselle", "feather_bolt", "dtt_ar15"),
            ("novacain", "", "faxxon_stub"),
            ("smg9", "long_shroud", "stub_pipe"),
            ("smg9", "stub_pipe", "long_shroud"),
            // A cover with a rail reaches to where a mount at the side does.
            ("k47", "fib_cover", "midwife_mount"),
            ("k47", "midwife_mount", "fib_cover"),
            ("k47", "hind_leg_cover", "kobold_dot"),
            ("k47", "kobold_dot", "hind_leg_cover"),
            ("k74", "hind_leg_cover", "peso_scope"),
            ("k74", "peso_scope", "hind_leg_cover"),
            ("k74", "fib_cover", "kobold_dot"),
            ("k74", "midwife_mount", "fib_cover"),
            ("k9", "fib_cover", "peso_scope"),
            ("k9", "peso_scope", "fib_cover"),
            ("k9", "hind_leg_cover", "peso_scope"),
            ("k9", "peso_scope", "hind_leg_cover"),
        ] {
            let before: Vec<_> = Some(one)
                .into_iter()
                .filter(|one| !one.is_empty())
                .collect();
            let went = try_on(&catalogue, gun, &before, other).0;
            assert_eq!(went, Err(Refusal::NotTogether), "{one} and {other}");
        }
    }

    /// The covers without a rail leave the side of the receiver free, and those with one do not.
    #[test]
    fn a_cover_with_a_rail_and_a_mount_at_the_side_are_never_together() {
        let catalogue = catalogue().unwrap();
        let mut pairs = 0;
        for gun in ["k47", "k74", "k74u", "k9"] {
            let mounts = mounts(&format!("placeholder:{gun}"), &catalogue);
            let takes = |name: &str| {
                let mount = mounts.iter().find(|mount| mount.name == name);
                mount.map(|m| m.takes.clone()).unwrap_or_default()
            };
            let has_rail = |cover: &str| {
                let folder = looks(cover).model.unwrap();
                let points = crate::content::models::points(folder).unwrap();
                points.iter().any(|point| point == "sight")
            };
            for cover in takes("cover") {
                for side in takes("rail") {
                    let short = |kind: &str| kind.replace("placeholder:", "");
                    let (cover, side) = (short(&cover), short(&side));
                    let refused = has_rail(&format!("placeholder:{cover}"));
                    let expected = if refused {
                        Err(Refusal::NotTogether)
                    } else {
                        Ok(())
                    };
                    // This one hangs on its guard, which has to be there first.
                    let guard: &[&str] = match cover.as_str() {
                        "senitco_cover" => &["senitco_long_guard"],
                        _ => &[],
                    };
                    let with = |part: &str| -> Vec<String> {
                        let parts = guard.iter().copied().chain([part]);
                        parts.map(str::to_owned).collect()
                    };
                    let (covered, mounted) = (with(&cover), with(&side));
                    let covered: Vec<&str> = covered.iter().map(String::as_str).collect();
                    let mounted: Vec<&str> = mounted.iter().map(String::as_str).collect();
                    let one = try_on(&catalogue, gun, &covered, &side).0;
                    let other = try_on(&catalogue, gun, &mounted, &cover).0;
                    assert_eq!(one, expected, "{side} beside {cover}, {gun}");
                    assert_eq!(other, expected, "{cover} over {side}, {gun}");
                    pairs += usize::from(refused);
                }
            }
        }
        assert_eq!(
            pairs, 32,
            "two covers on three guns and one on two, each with four things at the side"
        );
    }

    /// With no tile free, a sight stays on its cover or mount, and nothing is lost.
    #[test]
    fn a_full_stash_keeps_the_sight_where_it_is() {
        let catalogue = catalogue().unwrap();
        for (host, under, instead) in [
            ("k47", "hind_leg_cover", "k47_cover"),
            ("k47", "midwife_mount", ""),
            ("k9", "hind_leg_cover", "k9_cover"),
            ("k9", "fib_cover", "k9_cover"),
        ] {
            let new = |kind: &str| catalogue.new_item(&format!("placeholder:{kind}"));
            let mut stash = Stash::new(Size::new(10, 10));
            let gun = stash.add_anywhere(&new(host), Grid::Stash, &catalogue);
            let gun = gun.unwrap();
            fit_usual(&mut stash, gun, &catalogue).unwrap();
            let put = |stash: &mut Stash, kind: &str| {
                let id = stash.add_anywhere(&new(kind), Grid::Stash, &catalogue);
                id.unwrap()
            };
            let (under, dot) = (put(&mut stash, under), put(&mut stash, "red_dot"));
            stash.fit(under, gun, &catalogue).unwrap();
            stash.fit(dot, gun, &catalogue).unwrap();
            let other = (!instead.is_empty()).then(|| {
                let kind = format!("placeholder:{instead}");
                let mut lie = stash.things().filter(|(_, on)| on.item.kind == kind);
                lie.next().map(|(id, _)| id).unwrap()
            });
            while let Ok(id) = stash.add_anywhere(&new("red_dot"), Grid::Stash, &catalogue) {
                assert_ne!(id, dot);
            }
            let swap = |stash: &mut Stash| match other {
                Some(other) => stash.fit(other, gun, &catalogue),
                None => stash.lay_down(under, Grid::Stash, &catalogue).map(|_| ()),
            };
            let all = stash.things().count();
            assert_eq!(swap(&mut stash), Err(Refusal::NoRoom));
            let is_on = |stash: &Stash, id| {
                let place = stash.get(id).unwrap().place;
                matches!(place, Place::Fitted { to, .. } if to == gun)
            };
            assert!(is_on(&stash, under) && is_on(&stash, dot));
            assert_eq!(stash.things().count(), all);
            // With room enough both come off, and lie there.
            let lie = stash
                .things()
                .filter(|(_, on)| on.item.kind == "placeholder:red_dot");
            let lie: Vec<_> = lie.map(|(id, _)| id).filter(|id| *id != dot).collect();
            for id in &lie {
                stash.throw_away(*id, &catalogue).unwrap();
            }
            assert_eq!(swap(&mut stash), Ok(()));
            assert!(!is_on(&stash, under) && !is_on(&stash, dot));
            assert_eq!(stash.things().count(), all - lie.len());
            assert_eq!(stash.is_sound(gun, &catalogue), Ok(()));
        }
    }

    /// What stands beside or behind the first sight stays when that is changed for one that does as
    /// well, comes off with one that does not, and all of it stays if there is no room for that.
    #[test]
    fn what_needs_the_first_sight_stays_when_another_takes_its_place() {
        let catalogue = catalogue().unwrap();
        let item = |kind: &str| catalogue.new_item(&format!("placeholder:{kind}"));
        let build = |on: &[&str]| {
            // Small, to have it full soon.
            let mut stash = Stash::new(Size::new(30, 14));
            let id = (stash.add_anywhere(&item("mk4"), Grid::Stash, &catalogue)).unwrap();
            for kind in on {
                let part = beside(&mut stash, &item(kind), &catalogue);
                let fitted = stash.fit(part, id, &catalogue);
                assert_eq!(fitted, Ok(()), "{kind} of {on:?}");
            }
            (stash, id)
        };
        let on = |stash: &Stash, gun: Id, kind: &str| {
            let kind = format!("placeholder:{kind}");
            stash.fitted(gun).any(|(_, _, on)| on.item.kind == kind)
        };
        // Alone it goes on none, not even with a mount for a scope.
        for gun in ["mk4", "giselle", "mk7", "huntx", "smg9"] {
            for part in ["side_eye", "plan_b_irons"] {
                let (mut stash, gun) = bench(&format!("placeholder:{gun}"), &catalogue);
                let all = mounts(&stash.get(gun).unwrap().item.kind, &catalogue);
                let sight = all.iter().position(|mount| mount.name == "sight").unwrap();
                let own = stash
                    .fitted(gun)
                    .find(|(at, ..)| usize::from(*at) == sight)
                    .map(|(_, id, _)| id);
                if let Some(own) = own {
                    stash.lay_down(own, Grid::Stash, &catalogue).unwrap();
                }
                let part = beside(&mut stash, &item(part), &catalogue);
                let bare = stash.clone();
                assert_eq!(
                    stash.fit(part, gun, &catalogue),
                    Err(Refusal::NothingToBeOn)
                );
                assert_eq!(stash, bare);
                let mount = beside(&mut stash, &item("scalawag_leap"), &catalogue);
                stash.fit(mount, gun, &catalogue).unwrap();
                assert_eq!(
                    stash.fit(part, gun, &catalogue),
                    Err(Refusal::NothingToBeOn)
                );
                let dot = beside(&mut stash, &item("red_dot"), &catalogue);
                stash.fit(dot, gun, &catalogue).unwrap();
                assert_eq!(stash.fit(part, gun, &catalogue), Ok(()));
                assert_eq!(stash.comes_off_with(dot, &catalogue), [part]);
            }
        }
        for (first, second, other, stays) in [
            ("eyeotek_holo", "eyeotek_g30", "maelstrom_sparq", true),
            ("eyeotek_holo", "eyeotek_g30", "red_dot", false),
            ("eyeotek_holo", "side_eye", "mk4_irons", true),
            ("mk4_irons", "plan_b_irons", "red_dot", true),
            // Nothing to aim with until there is a scope on it.
            ("red_dot", "side_eye", "spurr_mount", false),
        ] {
            let (mut stash, gun) = build(&[first, second]);
            let new = beside(&mut stash, &item(other), &catalogue);
            let place = stash.mount(new, gun, &catalogue).unwrap();
            let goes = stash.comes_off(new, place, &catalogue).unwrap();
            assert_eq!(goes.is_empty(), stays, "{other} says what comes off");
            // With no room at all nothing changes, or nothing has to come off.
            let mut full = stash.clone();
            while (full.add_anywhere(&item("bandage"), Grid::Stash, &catalogue)).is_ok() {}
            let before = full.clone();
            if full.fit(new, gun, &catalogue).is_err() {
                assert_eq!(full, before);
            }
            assert_eq!(full.things().count(), before.things().count());
            let things = stash.things().count();
            stash.fit(new, gun, &catalogue).unwrap();
            assert!(on(&stash, gun, other) && !on(&stash, gun, first));
            assert_eq!(on(&stash, gun, second), stays, "{second} with {other}");
            assert_eq!(stash.things().count(), things, "nothing is lost");
        }
        // A scope does as well as a sight, and its mount takes both along.
        let (mut stash, gun) = build(&[
            "mk4_barrel",
            "mk4_handguard",
            "spurr_mount",
            "maelstrom_rasor",
            "side_eye",
        ]);
        let mount = stash
            .fitted(gun)
            .find(|(_, _, on)| on.item.kind.ends_with("spurr_mount"));
        let mount = mount.unwrap().1;
        assert_eq!(stash.comes_off_with(mount, &catalogue).len(), 2);
        let things = stash.things().count();
        stash.lay_down(mount, Grid::Stash, &catalogue).unwrap();
        assert!(!on(&stash, gun, "side_eye") && !on(&stash, gun, "maelstrom_rasor"));
        assert_eq!(stash.things().count(), things);
    }

    /// Parts for one gun are for no other, and what is for one says which.
    #[test]
    fn a_part_that_only_fits_one_gun_goes_on_no_other() {
        let catalogue = catalogue().unwrap();
        let guns = |part: &str| {
            let item: Item = catalogue.new_item(&format!("placeholder:{part}"));
            let hosts = catalogue.hosts(&item).map(|(gun, _)| gun);
            let mut hosts: Vec<_> = hosts.map(|gun| gun.replace("placeholder:", "")).collect();
            hosts.dedup();
            hosts.join(" ")
        };
        for (part, expected) in [
            ("dtt_g9", "g9"),
            ("dtt_smg9", "smg9"),
            ("dtt_hyna", "hyna"),
            ("dtt_mk7", "mk7"),
            ("huntx_can", "huntx"),
            ("silentco_hider", "canis giselle hyna mk16 mk4 novacain"),
            ("silentco_hider_30", "canis huntx hyna mk7 xrc"),
            ("sherry_bomb", "jukebox"),
            ("sherry_bomb_xrc", "xrc"),
            ("pork_shop", "jukebox xrc"),
            ("straight_answer", "xrc"),
            ("midwife_stock", "hyna mk7 xrc"),
            ("dtt_ar15", "giselle mk16 mk4 novacain"),
            ("giselle_trigger_smg9", "smg9"),
            ("timmy_trigger", "giselle hyna mk16 mk4 novacain"),
            ("dtt_k47", "k47"),
            ("kobold_dot", "k47 k74 k9"),
            ("peso_scope", "k47 k74 k9"),
            ("jaymack_brake_k74", "k74 k74u"),
            ("k47_trigger", "k47 k74 k74u"),
            ("k47_cover", "k47 k74 k9"),
            ("k74_cover", "k47 k74 k9"),
            ("k74u_cover", "k74u"),
            ("k9_cover", "k9"),
            ("fib_cover", "k47 k74 k9"),
            ("hind_leg_cover", "k47 k74 k9"),
            ("hind_leg_u_cover", "k74u"),
            ("senitco_stock", "k74u k9"),
            ("bee_four_stock", "k74u k9"),
            ("senitco_mount", "k47 k74 k9"),
            ("senitco_guard", "k47 k74 k9"),
            ("senitco_guard_u", "k74u"),
            ("senitco_long_guard", "k47 k74"),
            ("senitco_long_guard_k9", "k9"),
            ("senitco_cover", "k47 k74"),
            ("midwife_long_guard", "k47 k74"),
            ("crabs_hider", "k74 k74u"),
            ("midwife_guard", "k47 k74"),
            ("k47_grip", "k47 k9"),
            ("k74_grip", "k74 k74u k9"),
            ("k9_can", "k9"),
            ("mk16_trigger", "mk16 mk4"),
            ("mk16_stock", "mk16"),
            ("hoagie_grip_saba", "k47 k74 k9 saba"),
            ("skinny_grip_saba", "k47 k74 k9 saba"),
            (
                "hoagie_grip",
                "canis giselle huntx hyna jukebox mk16 mk4 mk7 novacain smg9 xrc",
            ),
            ("trombone_stock", "smg9"),
            ("cheeky_stock", "hyna smg9"),
            ("choke_artist", "bernard"),
            ("choke_artist_add", "add"),
            ("bernard_rubber_grip", "bernard"),
        ] {
            assert_eq!(guns(part), expected, "{part}");
        }
    }
}
