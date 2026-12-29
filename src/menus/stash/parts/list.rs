//! What there is for a place on a gun: what is there, what the player has, and what can be bought.

use std::collections::BTreeSet;

use anyhow::Result;
use backup_sim::stash::{Id, Item, Mount, Place, Refusal};
use backup_sim::utils::vec3::Vec3;

use super::super::context::{Choice, Context};
use super::super::inspect::voxel;
use super::Wish;
use crate::content::models;
use crate::content::placeholders::looks;
use crate::content::traders;
use crate::loot::Deed;
use crate::menus::fits;
use crate::storage::stash::Locker;

/// Where a part would come from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum From {
    /// It is there now, and would come off.
    There(Id),
    /// The player has it, perhaps on another gun.
    Yours(Id, Option<&'static str>),
    /// This trader sells it for so much, by its kind.
    Trader(&'static str, u32, &'static str),
    /// Something that can be done with what is there, as in the list of that.
    Act(Choice, Id),
}

/// A part that goes to a place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub kind: String,
    pub name: String,
    pub from: From,
    /// Why it cannot go there now, in a line.
    pub why: Option<String>,
}

impl Row {
    /// What the row is for.
    pub fn wish(&self, gun: Id, at: u8) -> Wish {
        match &self.from {
            From::There(id) => Wish::Do(Deed::Across(*id)),
            From::Yours(id, _) => {
                let place = Place::Fitted { to: gun, at };
                Wish::Do(Deed::FitAt { id: *id, place })
            }
            From::Act(choice, id) => Wish::Choose(choice.clone(), *id),
            From::Trader(..) => Wish::Nothing,
        }
    }
}

/// A place on a gun.
#[derive(Clone, Debug, PartialEq)]
pub struct Spot {
    /// Its number.
    pub at: u8,
    pub name: String,
    /// Where it is, in metres from the middle of the gun.
    pub point: Vec3,
    /// What is there.
    pub part: Option<Id>,
}

/// Where a place is that the model does not tell of, from its middle: what is worn has its plates in
/// front and behind, and goggles on the brow. Any other is in the middle.
fn usual(name: &str, size: [i32; 3]) -> [f32; 3] {
    let [_, high, long] = size.map(|n| n as f32);
    match name {
        "front" => [0.0, 0.0, -long / 2.0],
        "back" => [0.0, 0.0, long / 2.0],
        "goggles" => [0.0, high * 0.2, -long / 2.0],
        _ => [0.0; 3],
    }
}

/// The places on a gun or on what is worn that are there now, from its back to its front.
pub fn places(locker: &Locker, gun: Id) -> Result<Vec<Spot>> {
    let Some(model) = locker.gun(gun) else {
        return Ok(Vec::new());
    };
    let (size, points) = models::marks(&model)?;
    let large = voxel(size);
    let kind = locker.stash.get(gun);
    let kind = kind.and_then(|packed| locker.catalogue.kind(&packed.item));
    let mounts = (0..).zip(kind.into_iter().flat_map(|kind| &kind.mounts));
    let is_there = |at| locker.stash.has_place(gun, at, &locker.catalogue);
    let spot = |(at, mount): (u8, &Mount)| {
        let mut name = mount.name.replace('_', " ");
        name[..1].make_ascii_uppercase();
        let [x, y, z] = points
            .get(&mount.name)
            .copied()
            .unwrap_or_else(|| usual(&mount.name, size));
        let mut fitted = locker.stash.fitted(gun);
        Spot {
            at,
            name,
            point: Vec3::new(x * large, y * large, z * large),
            part: fitted.find(|(place, ..)| *place == at).map(|(_, id, _)| id),
        }
    };
    let there = mounts.filter(|(at, _)| is_there(*at));
    let mut spots: Vec<_> = there.map(spot).collect();
    spots.sort_by(|a, b| b.point.z.total_cmp(&a.point.z));
    Ok(spots)
}

/// What comes off with what the row is about, once that is done.
pub fn comes_off(locker: &Locker, row: &Row, gun: Id, at: u8) -> Vec<Id> {
    let (stash, all) = (&locker.stash, &locker.catalogue);
    match row.from {
        From::There(id) => stash.comes_off_with(id, all),
        From::Yours(id, _) => {
            let place = Place::Fitted { to: gun, at };
            stash.comes_off(id, place, all).unwrap_or_default()
        }
        From::Trader(..) | From::Act(..) => Vec::new(),
    }
}

/// Why a part cannot be at a place now.
fn why(locker: &Locker, gun: Id, at: u8, item: &Item, itself: Option<Id>) -> Option<String> {
    let (stash, all) = (&locker.stash, &locker.catalogue);
    let refused = stash.takes_at(gun, at, item, itself, all).err()?;
    let words = match refused {
        Refusal::NothingToBeOn
        | Refusal::NotTogether
        | Refusal::HoldsOther
        | Refusal::OtherCalibre => fits::refusal(locker, item, itself, gun, refused),
        Refusal::LoadedWithOther => Some("Other calibre: take the magazine out first".into()),
        _ => None,
    };
    Some(words.unwrap_or_else(|| "It does not go there now".into()))
}

/// What is there comes first, then what the player has, and what is sold at home comes last.
pub fn rows(locker: &Locker, gun: Id, at: u8, fixed: &BTreeSet<Id>, in_raid: bool) -> Vec<Row> {
    let (stash, all) = (&locker.stash, &locker.catalogue);
    let mut rows = Vec::new();
    if let Some((_, id, packed)) = stash.fitted(gun).find(|(place, ..)| *place == at) {
        rows.push(Row {
            kind: packed.item.kind.clone(),
            name: looks(&packed.item.kind).name.into(),
            from: From::There(id),
            why: None,
        });
    }
    // Whatever is done with rounds belongs to where they are: in what is there, and in the chamber
    // and the tube, which are a part of the gun.
    let there = stash.fitted(gun).find(|(place, ..)| *place == at);
    let mounts = stash.get(gun).and_then(|packed| all.kind(&packed.item));
    let mount = mounts.and_then(|kind| kind.mounts.get(usize::from(at)));
    let is_of_gun = mount.is_some_and(|mount| ["barrel", "magazine"].contains(&&*mount.name));
    let about = there.map(|(_, id, _)| id).into_iter();
    for id in about.chain(is_of_gun.then_some(gun)) {
        let context = Context::new(id, (0.0, 0.0), 0.0, stash, all, fixed, in_raid);
        let choices = context.into_iter().flat_map(|context| context.choices);
        for (choice, name) in choices.filter(|(choice, _)| choice.is_about_rounds()) {
            rows.push(Row {
                kind: String::new(),
                name,
                from: From::Act(choice, id),
                why: None,
            });
        }
    }
    let (fits, others) = fits::owned(locker, gun, at);
    let mut yours = Vec::new();
    for id in fits.into_iter().chain(others) {
        let Some(packed) = stash.get(id).filter(|_| !fixed.contains(&id)) else {
            continue;
        };
        let on = match packed.place {
            Place::Fitted { to, .. } => stash.get(to).map(|on| looks(&on.item.kind).name),
            _ => None,
        };
        yours.push(Row {
            kind: packed.item.kind.clone(),
            name: looks(&packed.item.kind).name.into(),
            from: From::Yours(id, on),
            why: why(locker, gun, at, &packed.item, Some(id)),
        });
    }
    // What can go on at once comes first, and what is on nothing before what is on a gun.
    let is_on = |row: &Row| matches!(row.from, From::Yours(_, Some(_)));
    yours.sort_by_cached_key(|row| (row.why.is_some(), is_on(row), row.name.clone()));
    // Magazines differ by what is in them. Of all else one of a kind will do.
    let mut seen = BTreeSet::new();
    yours.retain(|row| {
        let From::Yours(id, on) = &row.from else {
            return true;
        };
        let counts = stash
            .get(*id)
            .is_some_and(|packed| all.most(&packed.item).is_some());
        counts || seen.insert((row.kind.clone(), *on))
    });
    rows.extend(yours);
    if in_raid {
        return rows;
    }
    let mut sold: Vec<Row> = Vec::new();
    for trader in traders::all() {
        for kind in &trader.sells {
            let item = all.new_item(kind);
            let answer = stash.takes_at(gun, at, &item, None, all);
            if matches!(answer, Err(Refusal::DoesNotFit | Refusal::Unknown)) {
                continue;
            }
            let price = fits::price(locker, kind, trader);
            let row = Row {
                kind: (*kind).into(),
                name: looks(kind).name.into(),
                from: From::Trader(trader.call_sign, price, kind),
                why: why(locker, gun, at, &item, None),
            };
            match sold.iter_mut().find(|other| other.kind == row.kind) {
                Some(other) if matches!(other.from, From::Trader(_, asks, _) if asks <= price) => {}
                Some(other) => *other = row,
                None => sold.push(row),
            }
        }
    }
    sold.sort_by_key(|row| match row.from {
        From::Trader(_, price, _) => (row.why.is_some(), price),
        _ => (true, 0),
    });
    rows.extend(sold);
    rows
}
