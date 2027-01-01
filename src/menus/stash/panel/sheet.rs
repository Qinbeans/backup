//! What the panel says of a thing: first what changes with it, against what is there now, and then
//! the rest.

use anyhow::Result;
use backup_sim::stash::{Id, Item, Place, Stash};

use super::small;
use crate::content::placeholders::looks;
use crate::menus::fits::{self, Fits, goes_now};
use crate::menus::needs::Needs;
use crate::menus::stash::details::{Details, Number, Shape, Tone};
use crate::menus::stash::drag::Subject;
use crate::menus::stash::parts::{Change, between, changes, tone, with};
use crate::menus::stash::pictures::Shown;
use crate::storage::stash::Locker;

/// So many numbers stand before everything else.
pub const FIRST: usize = 6;
/// So many lines all that something goes on may take, and in a narrow column.
const HOSTS: (usize, usize) = (2, 4);
const NARROW: f32 = 90.0;

/// They come last, and are left out first.
const LEAST: [&str; 2] = ["Dot", "Chamber"];

#[derive(Clone, Debug, PartialEq)]
pub enum Row {
    /// What it is, and how much.
    Number(&'static str, String, Tone),
    Words(String, Tone),
    /// A gun that needs something else first, and what.
    Waits(String),
    /// Over the numbers: what they are held against.
    Over(String),
}

/// All of it, in the order in which it matters.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sheet {
    pub name: String,
    pub first: Vec<Row>,
    /// What it goes on, and what that needs first.
    pub fits: Vec<Row>,
    pub rest: Vec<Row>,
    pub shape: Option<Shape>,
    /// The shape of what it is held against.
    pub other: Option<Vec<f32>>,
    /// The shape of the gun as it would be with this on it.
    pub then: Option<Vec<f32>>,
    pub about: String,
    /// Whether it can be looked at closely.
    pub has_picture: bool,
}

fn number(number: &Number) -> Row {
    Row::Number(number.what, number.value.clone(), number.tone)
}

/// What is better or worse matters more than what is only different.
fn changed(mut all: Vec<Change>) -> Vec<Row> {
    all.sort_by_key(|change| change.tone == Tone::Plain);
    let row = |change: Change| Row::Number(change.what, change.values(), change.tone);
    all.into_iter().map(row).collect()
}

/// A gun, and the number of the place on it that is chosen.
pub type Against = Option<(Id, Option<u8>)>;

/// The gun that a part is looked at for, and its place there: the one that it is held against if it
/// has one for it, or else one that takes it now, best one that is worn.
fn host(
    locker: &Locker,
    item: &Item,
    itself: Option<Id>,
    against: Against,
    takers: &[Id],
) -> Option<(Id, u8, bool)> {
    let (stash, all) = (&locker.stash, &locker.catalogue);
    let takes = |gun: Id, at: Option<u8>| {
        let chosen = at.filter(|at| {
            goes_now(stash.takes_at(gun, *at, item, itself, all).map(|()| *at)).is_some()
        });
        let is_ready = match chosen {
            Some(at) => stash.takes_at(gun, at, item, itself, all).is_ok(),
            None => stash.takes(gun, item, itself, all).is_ok(),
        };
        let at = chosen.or_else(|| {
            let mounts = &all.kind(&stash.get(gun)?.item)?.mounts;
            let at = mounts.iter().position(|mount| mount.takes(&item.kind))?;
            stash
                .takes(gun, item, itself, all)
                .ok()
                .or(u8::try_from(at).ok())
        })?;
        Some((gun, at, is_ready))
    };
    if let Some((gun, at)) = against.filter(|(gun, _)| takers.contains(gun)) {
        return takes(gun, at);
    }
    let is_worn = |gun: Id| {
        let place = stash.get(gun).map(|packed| packed.place);
        matches!(place, Some(Place::Worn(_)))
    };
    let mut guns: Vec<_> = takers.iter().filter_map(|gun| takes(*gun, None)).collect();
    guns.sort_by_key(|(gun, _, is_ready)| (!is_ready, !is_worn(*gun)));
    guns.first().copied()
}

/// As many names as there is room for.
fn listed(words: String, names: &[&str], room: f32) -> String {
    let most = if room < NARROW { HOSTS.1 } else { HOSTS.0 };
    let all = format!("{words} {}", names.join(", "));
    if small::lines(&all, room).len() <= most {
        return all;
    }
    let some = (1..names.len()).rev().map(|many| {
        let left = names.len() - many;
        format!("{words} {} and {left} more", names[..many].join(", "))
    });
    let mut some = some.filter(|some| small::lines(some, room).len() <= most);
    some.next().unwrap_or(words)
}

/// What each of the player's guns says to a part: together those that take it, and those that need the
/// same first. The one that is meant comes first.
fn answers(locker: &Locker, item: &Item, itself: Option<Id>, takers: &[Id], meant: Id) -> Vec<Row> {
    let (stash, all) = (&locker.stash, &locker.catalogue);
    let mut groups: Vec<(Option<String>, Vec<&str>)> = Vec::new();
    let others = takers.iter().filter(|gun| **gun != meant);
    for gun in std::iter::once(&meant).chain(others) {
        let Some(packed) = stash.get(*gun) else {
            continue;
        };
        let why = match stash.takes(*gun, item, itself, all) {
            Ok(_) => None,
            Err(_) => {
                let needs = Needs::of(locker, *gun, item, itself);
                let first = needs.and_then(|needs| needs.refusal());
                Some(first.unwrap_or_else(|| "Something else comes first".into()))
            }
        };
        let name = looks(&packed.item.kind).name;
        match groups.iter_mut().find(|(other, _)| *other == why) {
            Some((_, names)) if names.contains(&name) => {}
            Some((_, names)) => names.push(name),
            None => groups.push((why, vec![name])),
        }
    }
    let rows = groups.into_iter().map(|(why, names)| match why {
        None => Row::Words(format!("Goes on your {}", names.join(", ")), Tone::Better),
        Some(why) => {
            let why = why.replacen("First", "first", 1);
            Row::Waits(format!("{}: {why}", names.join(", ")))
        }
    });
    rows.collect()
}

/// What matters least comes last.
fn sorted(mut rows: Vec<Row>) -> Vec<Row> {
    rows.sort_by_key(|row| match row {
        Row::Number(_, value, _) if value.is_empty() => 2,
        Row::Number(what, ..) => i32::from(LEAST.contains(what)),
        _ => 0,
    });
    rows
}

impl Sheet {
    /// Of a gun in its window, by itself and as it is now.
    pub fn of_gun(locker: &Locker, gun: Id) -> Result<Option<Self>> {
        let Some(details) = Details::of(locker, gun)? else {
            return Ok(None);
        };
        let numbers = &details.numbers;
        let rest = numbers.iter().skip(FIRST).map(number).collect();
        Ok(Some(Self {
            name: details.name,
            first: numbers.iter().take(FIRST).map(number).collect(),
            rest: sorted(rest),
            shape: details.shape,
            about: details.about,
            ..Self::default()
        }))
    }

    /// `then` is how everything is once this is on the gun with all that it needs, if whoever asks sees
    /// to that. `room` is how wide the lines are.
    pub fn of(
        locker: &Locker,
        subject: Subject,
        (against, then): (Against, Option<&Stash>),
        in_raid: bool,
        room: f32,
    ) -> Result<Option<Self>> {
        let (details, item, itself) = match subject {
            Subject::Place(gun, at) => {
                let Some((name, lines)) = fits::for_place(locker, gun, at, in_raid) else {
                    return Ok(None);
                };
                let words = lines
                    .into_iter()
                    .map(|(words, tone)| Row::Words(words, tone));
                return Ok(Some(Self {
                    name,
                    fits: words.collect(),
                    ..Self::default()
                }));
            }
            Subject::Thing(id) => {
                let item = locker.stash.get(id).map(|packed| packed.item.clone());
                (Details::of(locker, id)?, item, Some(id))
            }
            Subject::New(kind) => {
                let item = locker.catalogue.new_item(kind);
                (Details::of_new(locker, kind)?, Some(item), None)
            }
        };
        let (Some(details), Some(item)) = (details, item) else {
            return Ok(None);
        };
        let mut sheet = Self {
            has_picture: itself.is_some() && Shown::is_there(&item.kind),
            ..Self::default()
        };
        let place = itself.and_then(|id| Some(locker.stash.get(id)?.place));
        let fits = Fits::of(locker, &item);
        let takers = fits.as_ref().map_or(&[][..], |fits| fits.takers());
        let there = against.and_then(|(gun, at)| Some((gun, at?, then?)));
        let host = match there {
            Some((gun, at, _)) => Some((gun, at, true)),
            None => host(locker, &item, itself, against, takers),
        };
        let numbers = &details.numbers;
        if let Some(Place::Fitted { to, .. }) = place {
            let on = locker.stash.get(to);
            let on = on.map_or("", |on| looks(&on.item.kind).name);
            sheet.first.push(Row::Over(format!("On your {on} now")));
            sheet.first.extend(numbers.iter().take(FIRST).map(number));
            sheet.rest = numbers.iter().skip(FIRST).map(number).collect();
        } else if let Some((gun, at, is_ready)) = host {
            // In its window one knows which gun is meant, and others only take room.
            let is_known = against.is_some_and(|(on, _)| on == gun);
            let asked = if is_known { &[][..] } else { takers };
            if then.is_none() {
                sheet.fits = answers(locker, &item, itself, asked, gun);
            }
            if is_ready && locker.catalogue.is_fitted(&item) {
                let name = |id: Id| locker.stash.get(id).map(|p| looks(&p.item.kind).name);
                let there = locker.stash.fitted(gun).find(|(place, ..)| *place == at);
                let there = there.and_then(|(_, id, _)| name(id));
                let gun_name = name(gun).unwrap_or_default();
                let both = match then {
                    Some(then) => between(locker, gun, then)?,
                    None => with(locker, gun, at, Some(&item))?,
                };
                let mut rows = both
                    .as_ref()
                    .map_or_else(Vec::new, |(now, then)| changed(changes(now, then)));
                rows.truncate(FIRST);
                let shape = both.and_then(|(_, then)| then.shape);
                sheet.then = shape.map(|shape| shape.shares);
                let over = match there {
                    _ if rows.is_empty() && is_known => "Changes no number".into(),
                    Some(there) if is_known => format!("Instead of {there}:"),
                    None if is_known => "With it on:".into(),
                    _ if rows.is_empty() => format!("Changes no number of your {gun_name}"),
                    Some(there) => format!("Your {gun_name}, if it replaces {there}:"),
                    None => format!("Your {gun_name}, with it on:"),
                };
                sheet.first.push(Row::Over(over));
                sheet.first.extend(rows);
                sheet.rest = numbers.iter().map(number).collect();
            } else {
                sheet.first = numbers.iter().take(FIRST).map(number).collect();
                sheet.rest = numbers.iter().skip(FIRST).map(number).collect();
            }
        } else {
            let rival = match itself {
                Some(id) => Details::rival(locker, id),
                None => Details::worn_like(locker, &item.kind),
            };
            let worn = rival
                .map(|id| Details::of(locker, id))
                .transpose()?
                .flatten();
            sheet.other = match rival {
                Some(_) => details.beside(locker, rival)?.map(|(_, shares)| shares),
                None => None,
            };
            let mut rows: Vec<_> = numbers.iter().map(number).collect();
            if let Some(worn) = &worn {
                for row in &mut rows {
                    beside(row, worn);
                }
                sheet
                    .first
                    .push(Row::Over(format!("Your {}, worn, and this:", worn.name)));
            }
            sheet.rest = rows.split_off(FIRST.min(rows.len()));
            sheet.first.extend(rows);
        }
        if let Some(fits) = &fits {
            if takers.is_empty() && then.is_none() {
                // Why none of the player's takes it.
                let why = details.fits.iter().skip(1);
                let why = why.map(|(words, tone)| Row::Words(words.clone(), *tone));
                sheet.fits.extend(why);
            }
            for (place, hosts) in fits.places() {
                let words = match place.as_str() {
                    "" => "Fired by".into(),
                    place if place.ends_with(" rail") => format!("Fits on {place}:"),
                    place => format!("Fits as {place}:"),
                };
                let words = listed(words, hosts, room);
                sheet.fits.push(Row::Words(words, Tone::Plain));
            }
        }
        let said = |row: &Row, first: &Row| match (row, first) {
            (Row::Number(a, one, _), Row::Number(b, other, _)) => (a, one) == (b, other),
            _ => false,
        };
        let first = &sheet.first;
        sheet
            .rest
            .retain(|row| !first.iter().any(|first| said(row, first)));
        sheet.rest = sorted(sheet.rest);
        (sheet.name, sheet.about, sheet.shape) = (details.name, details.about, details.shape);
        Ok(Some(sheet))
    }
}

/// Put the number of what is worn before the same one of this.
fn beside(row: &mut Row, worn: &Details) {
    let Row::Number(what, value, color) = row else {
        return;
    };
    let Some(other) = worn.numbers.iter().find(|other| other.what == *what) else {
        return;
    };
    if other.value == *value {
        return;
    }
    let change = Change {
        what,
        now: other.value.clone(),
        then: value.clone(),
        tone: tone(what, &other.value, value),
    };
    (*value, *color) = (change.values(), change.tone);
}
