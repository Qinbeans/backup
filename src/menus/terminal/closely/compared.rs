//! What a thing is held against: what is worn in its place, or what is where it would go.

use anyhow::Result;
use backup_sim::stash::Id;

use crate::content::placeholders::{self, looks};
use crate::menus::fits::{self, Fits, There};
use crate::menus::refill;
use crate::menus::shop::{Offer, short};
use crate::menus::stash::{Details, Number, Shown, Tone};
use crate::menus::terminal::known::taker;
use crate::storage::stash::Locker;

/// The other thing.
pub struct Rival {
    /// Where it is.
    pub at: String,
    pub name: String,
    pub kind: String,
    /// How far along each axis it is, if the two have the same ones.
    pub shares: Option<Vec<f32>>,
    /// If it has been modelled.
    pub picture: Option<Shown>,
}

pub enum Beside {
    Rival(Rival),
    /// Why there is no other one.
    Words(String, Tone),
    Nothing,
}

/// A number of the thing and of the other one.
#[derive(Debug, PartialEq)]
pub struct Row {
    pub what: &'static str,
    pub value: String,
    pub tone: Tone,
    pub other: Option<String>,
}

/// How something that it goes on is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Host {
    /// The one that it is compared on.
    Chosen,
    Yours,
    NotYours,
}

pub struct Compared {
    pub beside: Beside,
    pub rows: Vec<Row>,
    /// What it goes on.
    pub hosts: Vec<(&'static str, Host)>,
}

impl Compared {
    pub fn new(offer: &Offer, details: &Details, gun: Option<Id>, locker: &Locker) -> Result<Self> {
        let item = match offer.id.and_then(|id| locker.stash.get(id)) {
            Some(packed) => packed.item.clone(),
            None => locker.catalogue.new_item(&offer.kind),
        };
        let taker = taker(offer, gun, locker);
        let named = |id: Id| locker.stash.get(id).map(|on| looks(&on.item.kind).name);
        let on = taker.and_then(named).unwrap_or_default();
        let is_loaded = placeholders::loads(&offer.kind).is_some();
        let within = if is_loaded { "in" } else { "on" };
        let now = format!("Now {within} your {on}:");
        let worn = match offer.id {
            Some(id) => Details::rival(locker, id),
            None => Details::worn_like(locker, &offer.kind),
        };
        let words = |words: String, tone| (None, Beside::Words(words, tone));
        let there = taker.and_then(|on| fits::there(locker, &item, on));
        // Rounds have no place of their own.
        let fired = taker.filter(|_| is_loaded && there.is_none());
        let fired = fired.and_then(|gun| locker.stash.magazine_in(gun, &locker.catalogue));
        let (rival, beside) = match (worn, there, fired) {
            (Some(id), ..) => (Some((id, "You wear:".into())), Beside::Nothing),
            (_, Some(There::Other(id)), _) | (_, _, Some((id, _))) => {
                (Some((id, now)), Beside::Nothing)
            }
            (_, Some(There::Same(_)), _) => {
                words(format!("It is {within} your {on} already"), Tone::Worse)
            }
            (_, Some(There::Rival(id)), _) => {
                let rival = named(id).unwrap_or_default();
                words(
                    format!("On your {on} it cannot be with: {rival}"),
                    Tone::Worse,
                )
            }
            (_, Some(There::Needs(first, others)), _) => {
                let more = match others {
                    0 => String::new(),
                    1 => " or another".into(),
                    more => format!(" or {more} others"),
                };
                let first = format!("On your {on} this needs first: {first}{more}");
                words(first, Tone::Worse)
            }
            _ if taker.is_some() => words(format!("Your {on} has none"), Tone::Plain),
            _ if !offer.refills.is_empty() => {
                let chosen = offer.refills.iter().find(|(id, _)| Some(*id) == gun);
                let (_, calibre) = chosen.unwrap_or(&offer.refills[0]);
                words(refill::line(&item, calibre), Tone::Worse)
            }
            _ => match details.fits.last() {
                // What it goes on is further down here.
                Some((why, tone)) if why == fits::NONE_YOURS => {
                    words("You have nothing that takes it".into(), *tone)
                }
                Some((why, tone)) => words(why.clone(), *tone),
                None => (None, Beside::Nothing),
            },
        };
        let mut compared = Self {
            beside,
            rows: Vec::new(),
            hosts: hosts(locker, &item, on),
        };
        let other = match &rival {
            Some((id, _)) => Details::of(locker, *id)?,
            None => None,
        };
        compared.rows = rows(&details.numbers, other.as_ref().map(|o| &o.numbers[..]));
        if let (Some((id, at)), Some(other)) = (rival, other) {
            let axes = details.shape.as_ref().map(|shape| shape.axes);
            let shape = other.shape.filter(|shape| Some(shape.axes) == axes);
            let kind = locker.stash.get(id).map(|packed| packed.item.kind.clone());
            let kind = kind.unwrap_or_default();
            compared.beside = Beside::Rival(Rival {
                at,
                name: short(looks(&kind).name),
                kind,
                shares: shape.map(|shape| shape.shares),
                picture: Shown::of(id, locker),
            });
        }
        if placeholders::is_gun(&offer.kind) {
            // There is only room for what a gun does by itself.
            let of_sight = ["Dot", "Zooms", "Wheel sets", "Goggles"];
            compared.rows.retain(|row| !of_sight.contains(&row.what));
        }
        Ok(compared)
    }
}

fn hosts(locker: &Locker, item: &backup_sim::stash::Item, on: &str) -> Vec<(&'static str, Host)> {
    let named = Fits::of(locker, item).map(|fits| fits.named());
    let mut hosts: Vec<_> = named
        .into_iter()
        .flatten()
        .map(|(name, is_yours)| {
            let host = match is_yours {
                true if name == on => Host::Chosen,
                true => Host::Yours,
                false => Host::NotYours,
            };
            (name, host)
        })
        .collect();
    // The player's own come first.
    hosts.sort_by_key(|(_, host)| *host as u8);
    hosts
}

/// The same number of two things has to be called the same.
fn plainly(number: &Number) -> (&'static str, String) {
    match number.what {
        "Does not zoom, but dims" => ("Wheel sets", "brightness".into()),
        "Does not zoom, ring on/off" => ("Wheel sets", "ring".into()),
        "Does not zoom" => ("Zooms", "no".into()),
        // As beside the list.
        "Penetration" => ("Pierces", number.value.clone()),
        "Base speed" => ("Speed", number.value.clone()),
        "Reload" => ("Reload", number.value.replace(" a shell", " each")),
        what => (what, number.value.clone()),
    }
}

/// What is in a gun just now says nothing about how good it is.
fn is_of_the_gun(number: &&Number) -> bool {
    !["Chamber", "Next", "Then"].contains(&number.what)
}

/// Every number that one of the two has.
fn rows(mine: &[Number], others: Option<&[Number]>) -> Vec<Row> {
    const NONE: &str = "-";
    const LAST: &str = "Weight";
    let others = others.map(|others| others.iter().filter(is_of_the_gun).map(plainly));
    let is_beside = others.is_some();
    let mut left: Vec<_> = others.into_iter().flatten().collect();
    let mut rows: Vec<Row> = Vec::new();
    for number in mine.iter().filter(is_of_the_gun) {
        let (what, value) = plainly(number);
        let at = left.iter().position(|(other, _)| *other == what);
        let other = at.map_or_else(|| NONE.into(), |at| left.remove(at).1);
        rows.push(Row {
            what,
            value,
            tone: number.tone,
            other: is_beside.then_some(other),
        });
    }
    rows.extend(left.into_iter().map(|(what, other)| Row {
        what,
        value: NONE.into(),
        tone: Tone::Plain,
        other: Some(other),
    }));
    rows.sort_by_key(|row| row.what == LAST);
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_only_one_of_two_has_is_a_row_too() {
        let number = |what, value: &str| Number {
            what,
            value: value.into(),
            tone: Tone::Plain,
        };
        let mine = [
            number("Dot", "2 MOA"),
            number("Does not zoom, but dims", ""),
            number("Weight", "170 g"),
        ];
        let others = [
            number("Dot", "1 MOA"),
            number("Zooms", "1x to 4x"),
            number("Weight", "300 g"),
        ];
        let rows = rows(&mine, Some(&others));
        let words = rows
            .iter()
            .map(|row| (row.what, row.value.as_str(), row.other.as_deref().unwrap()));
        let words: Vec<_> = words.collect();
        assert_eq!(
            words,
            [
                ("Dot", "2 MOA", "1 MOA"),
                ("Wheel sets", "brightness", "-"),
                ("Zooms", "-", "1x to 4x"),
                ("Weight", "170 g", "300 g"),
            ]
        );
    }
}
