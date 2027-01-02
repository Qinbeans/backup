//! What there is for a place on a gun: what is there, what the player has, and what can be bought.

use std::collections::{BTreeMap, BTreeSet};

use anyhow::Result;
use backup_sim::stash::{Id, Item, Mount, Place, Refusal};
use backup_sim::utils::vec3::Vec3;

use super::super::inspect::voxel;
use super::Wish;
use crate::content::models;
use crate::content::placeholders::looks;
use crate::content::traders;
use crate::loot::Deed;
use crate::menus::fits;
use crate::menus::needs::{self, Needs};
use crate::menus::places;
use crate::menus::refill;
use crate::storage::stash::Locker;
use crate::trade::price_of;

/// Where a part would come from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum From {
    /// It is there now, and would come off.
    There(Id),
    /// The player has it, perhaps on another gun.
    Yours(Id, Option<&'static str>),
    /// This trader sells it for so much, by its kind.
    Trader(&'static str, u32, &'static str),
    /// So many that traders sell, which are not shown yet.
    Folded(usize),
}

/// A part that goes to a place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub kind: String,
    pub name: String,
    pub from: From,
    /// How many of these there are, all alike.
    pub many: usize,
    /// Why it cannot go there now, in a line.
    pub why: Option<String>,
    /// On the gunbench: what else goes on and comes off with it.
    pub also: Option<String>,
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
            From::Trader(..) | From::Folded(_) => Wish::Nothing,
        }
    }
}

/// A place on a gun.
#[derive(Clone, Debug, PartialEq)]
pub struct Spot {
    /// Its number.
    pub at: u8,
    pub name: String,
    /// The same as the pack calls it.
    pub place: String,
    /// Where it is, in metres from the middle of the gun.
    pub point: Vec3,
    /// What is there.
    pub part: Option<Id>,
    /// What has to go on first, if the place is not there yet.
    pub waits: Option<String>,
    /// The places that wait for something that goes here.
    pub brings_to: Vec<u8>,
}

/// Where a place is that the model does not tell of, from its middle: what is worn on the body looks
/// to the right, and has its plates in front and behind, and goggles are on the brow. Any other is in
/// the middle.
fn usual(name: &str, size: [i32; 3]) -> [f32; 3] {
    let [wide, high, long] = size.map(|n| n as f32);
    match name {
        "front" => [wide / 2.0, 0.0, 0.0],
        "back" => [-wide / 2.0, 0.0, 0.0],
        // Sleeves begin at a shoulder, and a skirt below the belt.
        "arms" => [0.0, high * 0.3, long / 2.0],
        "legs" => [0.0, -high / 2.0, 0.0],
        "goggles" => [0.0, high * 0.2, -long / 2.0],
        _ => [0.0; 3],
    }
}

/// Where a place is on the model, or else where that is seen which it waits for.
fn point_of(name: &str, mounts: &[Mount], points: &BTreeMap<String, [f32; 3]>) -> Option<[f32; 3]> {
    let mut name = name;
    // A place may wait for one that waits itself.
    for _ in mounts {
        if let Some(point) = points.get(name) {
            return Some(*point);
        }
        let first = mounts.iter().find(|mount| mount.name == name)?;
        let first = first.terms.needs.first()?;
        let brings = |mount: &&Mount| mount.takes.iter().any(|kind| first.contains(kind));
        name = &mounts.iter().find(brings)?.name;
    }
    None
}

/// The places on a gun or on what is worn, from its back to its front. Those that wait for
/// something else come after all that are there now.
pub fn places(locker: &Locker, gun: Id) -> Result<Vec<Spot>> {
    let Some(model) = locker.gun(gun) else {
        return Ok(Vec::new());
    };
    let (size, points) = models::marks(&model)?;
    let large = voxel(size);
    let kind = locker.stash.get(gun);
    let kind = kind.and_then(|packed| locker.catalogue.kind(&packed.item));
    let mounts = kind.map_or(&[][..], |kind| &kind.mounts);
    let spot = |(at, mount): (u8, &Mount)| {
        let name = places::title(&mount.name);
        let [x, y, z] =
            point_of(&mount.name, mounts, &points).unwrap_or_else(|| usual(&mount.name, size));
        let mut fitted = locker.stash.fitted(gun);
        Spot {
            at,
            name,
            place: mount.name.clone(),
            brings_to: Vec::new(),
            point: Vec3::new(x * large, y * large, z * large),
            part: fitted.find(|(place, ..)| *place == at).map(|(_, id, _)| id),
            waits: needs::waits_for(locker, gun, at),
        }
    };
    let mut spots: Vec<_> = (0..).zip(mounts).map(spot).collect();
    for (spot, mount) in spots.iter_mut().zip(mounts) {
        let brings = |needs: &Vec<String>| needs.iter().any(|kind| mount.takes.contains(kind));
        let others = (0..).zip(mounts);
        let others = others.filter(|(_, other)| other.terms.needs.iter().any(brings));
        spot.brings_to = others.map(|(at, _)| at).collect();
    }
    spots.sort_by(|a, b| {
        let there = a.waits.is_some().cmp(&b.waits.is_some());
        there.then(b.point.z.total_cmp(&a.point.z))
    });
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
        From::Trader(..) | From::Folded(_) => Vec::new(),
    }
}

/// Why a part cannot be at a place now.
fn why(locker: &Locker, gun: Id, at: u8, item: &Item, itself: Option<Id>) -> Option<String> {
    let (stash, all) = (&locker.stash, &locker.catalogue);
    let refused = stash.takes_at(gun, at, item, itself, all).err()?;
    let refill = refill::with(locker, item, gun).map(|calibre| refill::line(item, &calibre));
    let words = match refused {
        _ if refill.is_some() => refill,
        // The gun is known here.
        Refusal::NothingToBeOn | Refusal::NotTogether | Refusal::HoldsOther => {
            Needs::of(locker, gun, item, itself).and_then(|needs| needs.refusal())
        }
        Refusal::OtherCalibre => fits::refusal(locker, item, itself, gun, refused),
        Refusal::LoadedWithOther => Some("Other calibre: take the magazine out first".into()),
        _ => None,
    };
    Some(words.unwrap_or_else(|| "It does not go there now".into()))
}

/// The same with all that is only sold in one line.
pub fn folded(mut rows: Vec<Row>) -> Vec<Row> {
    let is_sold = |row: &Row| matches!(row.from, From::Trader(..));
    let own = rows.iter().take_while(|row| !is_sold(row)).count();
    let many = rows.len() - own;
    if many > 0 {
        rows.truncate(own);
        rows.push(Row {
            kind: String::new(),
            name: match own {
                0 => format!("{many} to buy"),
                _ => format!("{many} more to buy"),
            },
            from: From::Folded(many),
            many: 1,
            why: None,
            also: None,
        });
    }
    rows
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
            many: 1,
            why: None,
            also: None,
        });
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
            many: 1,
            why: why(locker, gun, at, &packed.item, Some(id)),
            also: None,
        });
    }
    // Magazines differ by what is in them. All that are alike are one row.
    let holds = |id: Id| {
        let item = &stash.get(id)?.item;
        all.most(item).map(|_| (item.count, all.layers(item)))
    };
    let mut each: Vec<Row> = Vec::new();
    for row in yours {
        let is_same = |other: &&mut Row| match (&other.from, &row.from) {
            (From::Yours(a, on), From::Yours(b, also)) => {
                other.kind == row.kind && on == also && holds(*a) == holds(*b)
            }
            _ => false,
        };
        match each.iter_mut().find(is_same) {
            Some(other) => other.many += 1,
            None => each.push(row),
        }
    }
    // The fullest are wanted first.
    let full = |row: &Row| match row.from {
        From::Yours(id, _) => holds(id).map_or(0, |(count, _)| count),
        _ => 0,
    };
    // What can go on at once comes first, and what is on nothing before what is on a gun.
    let is_on = |row: &Row| matches!(row.from, From::Yours(_, Some(_)));
    each.sort_by_cached_key(|row| {
        let empty = std::cmp::Reverse(full(row));
        (row.why.is_some(), is_on(row), row.name.clone(), empty)
    });
    rows.extend(each);
    if in_raid {
        return rows;
    }
    let mut sold: Vec<Row> = Vec::new();
    for trader in traders::all() {
        for kind in &trader.sells {
            let item = all.new_item(kind);
            let answer = stash.takes_at(gun, at, &item, None, all);
            let is_refilled = fits::refills_at(locker, gun, at, &item);
            if matches!(answer, Err(Refusal::DoesNotFit | Refusal::Unknown)) && !is_refilled {
                continue;
            }
            let Ok(price) = price_of(kind, trader, locker) else {
                continue;
            };
            let row = Row {
                kind: (*kind).into(),
                name: looks(kind).name.into(),
                from: From::Trader(trader.call_sign, price, kind),
                many: 1,
                why: why(locker, gun, at, &item, None),
                also: None,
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
