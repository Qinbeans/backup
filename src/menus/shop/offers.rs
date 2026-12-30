//! What is on a trader's list: each thing with its name, its price, and what it goes on.

use anyhow::Result;
use backup_sim::stash::{Grid, Id, Item, Place, Rounds, paid};
use uuid::Uuid;

use super::market::you_get;
use super::types::{self, Type};
use crate::content::placeholders::{self, looks};
use crate::content::traders::{self, Trader};
use crate::menus::fits::{self, Fits};
use crate::menus::letters::{cut, width};
use crate::menus::stash::{Details, Shown};
use crate::online::things::Thing;
use crate::storage::stash::Locker;
use crate::trade::market::{Listed, MOST_PRICE, Stands};
use crate::trade::{Wants, Why, may};

/// One row of the list.
#[derive(Clone, Debug, PartialEq)]
pub struct Offer {
    pub kind: String,
    pub(super) type_: Type,
    /// Which one is sold.
    pub id: Option<Id>,
    pub name: String,
    /// How many there are of it to sell.
    pub many: u16,
    pub price: u32,
    /// The charisma that it takes to deal in it, if they have less.
    pub closed: Option<u8>,
    /// What it holds, or what is on it.
    pub holds: String,
    /// In a few letters, what it goes on. Nothing if that is nothing at all.
    pub fits: Option<String>,
    /// Everything that the player has and that takes it.
    pub takers: Vec<Id>,
    /// The guns that take it with other rounds in it, and the calibre of those.
    pub refills: Vec<(Id, String)>,
    /// Whether one of those is worn.
    pub on_worn: bool,
    /// How many of its kind the player has.
    pub owned: usize,
    /// If it has been modelled.
    pub picture: Option<Shown>,
    /// Guns, and what has something on it, are not sold by mistake.
    pub(super) asks_twice: bool,
    /// Which offer of the market it is.
    pub(super) on_market: Option<(Uuid, Stands)>,
    /// What else is to be known about its price.
    pub notes: Vec<(&'static str, String)>,
}

impl Offer {
    /// The name with how many there are. Where there is no room for all of it, that still ends it.
    pub fn label(&self, room: f32) -> String {
        let many = match self.many {
            1 => String::new(),
            many => format!(" x{many}"),
        };
        let (name, tail) = match self.name.rfind([' ', ',']) {
            // How full it is, or how much is on it.
            Some(at)
                if self
                    .name
                    .ends_with(|c: char| c.is_ascii_digit() || c == ')') =>
            {
                self.name.split_at(at)
            }
            _ => (self.name.as_str(), ""),
        };
        let whole = format!("{}{many}", self.name);
        // Its picture says that it is a magazine.
        let short = whole.replace(" mag, ", " ");
        if let Some(whole) = [whole, short].into_iter().find(|w| width(w) <= room) {
            return whole;
        }
        let end = format!("{tail}{many}");
        format!("{}{end}", cut(name, room - width(&end) - 1.0))
    }

    /// What is beside its name on the list: the price, or the charisma that it takes, which has a lock
    /// before it.
    pub fn cost(&self) -> String {
        self.closed.map_or(self.price, u32::from).to_string()
    }

    /// Whether somebody has bought it from the player.
    pub fn is_sold(&self) -> bool {
        matches!(self.on_market, Some((_, Stands::Sold)))
    }

    /// The player wants so much for it.
    pub(super) fn set_price(&mut self, price: u32) {
        self.price = price;
        self.notes.pop();
        self.notes.push(you_get(price));
    }

    /// Whether it goes on nothing that the player has, though it belongs on something.
    pub fn is_useless(&self) -> bool {
        self.fits.is_some() && self.takers.is_empty()
    }

    /// Whether it is listed for this gun: it goes on it, or does with other rounds in it.
    pub fn is_for(&self, gun: Id) -> bool {
        self.takers.contains(&gun) || self.refills.iter().any(|(id, _)| *id == gun)
    }

    /// All that there is to know about it.
    pub fn details(&self, locker: &Locker) -> Result<Option<Details>> {
        match self.id {
            Some(id) => Details::of(locker, id),
            None => Details::of_new(locker, &self.kind),
        }
    }
}

/// A name as it is on the list, where there is not much room.
pub fn short(name: &str) -> String {
    if let Some((magazine, round)) = name.split_once(" magazine, ") {
        let round = match round {
            "armour piercing" => "AP",
            "hollow point" => "HP",
            "subsonic" => "sub",
            "8.6 BLK subsonic" => "8.6 sub",
            "8.6 BLK copper" => "8.6 cppr",
            "00 buck" => "00",
            "No. 4 buck" => "#4",
            "flechette" => "flch",
            "green tip" => "green",
            "open tip" => "open",
            // Nothing else for it is called that.
            "300 BLK ball" => "300",
            "300 BLK copper" => "copper",
            "300 BLK subsonic" => "sub",
            "hybrid" | "6.8 Spicy hybrid" => "hyb",
            "6.8 Spicy ball" => "6.8",
            "match" | "7.62 NATO match" => "mtch",
            "7.62 NATO ball" => "7.62",
            "7.62 NATO armour piercing" => "AP",
            "7.62 NATO subsonic" => "sub",
            "ball and tracer" | "7.62 NATO ball and tracer" => "ball+trcr",
            "tracer" | "7.62 NATO tracer" => "trcr",
            round => round,
        };
        // How full it is comes after that, and tells what it is too.
        let magazine = magazine.replace("-round", "");
        let is_long = magazine.len() > 5 || magazine.contains(' ');
        let mag = if is_long { "" } else { " mag" };
        // One of another size than usual: "Shaft 30, ball".
        let magazine = magazine.replace("-round", "");
        return format!("{magazine}{mag}, {round}");
    }
    let name = name.replace("armour piercing", "AP");
    let name = name.replace("hollow point", "HP");
    let name = name.replace("choke barrel", "choke brl");
    let name = name.replace("hybrid", "hyb");
    let name = name.replace("attacker", "atkr");
    let name = name.replace("7.62 NATO long", "7.62 long");
    let name = name.replace("NATO barrel", "NATO brl");
    let name = name.replace("long barrel", "long brl");
    let name = name.replace("Mk7 7.62 NATO", "Mk7 NATO");
    let name = name.replace("backward handle", "back handle");
    let name = name.replace("trigger SMG9", "trig SMG9");
    name.replace("subsonic", "sub")
}

/// How many of the things on a gun are worth telling of: every gun has a magazine and the parts
/// that it comes with.
fn more<'a>(gun: &str, on: impl Iterator<Item = &'a str>) -> usize {
    let own = placeholders::comes_with(gun).unwrap_or_default();
    let is_more = |part: &&str| {
        let is_own = own.values().any(|own| own == part);
        placeholders::loads(part).is_none() && !is_own
    };
    on.filter(is_more).count()
}

/// So many rounds.
fn rounds(count: u16) -> String {
    let s = if count == 1 { "" } else { "s" };
    format!("{count} round{s}")
}

/// What is on a gun with a magazine in it.
fn loaded(count: u16, parts: usize) -> String {
    match parts {
        0 => rounds(count),
        parts if count == 1 => format!("1 rd +{parts}"),
        parts => format!("{count} rds +{parts}"),
    }
}

/// An offer of a thing, with so many parts on it.
fn offer(item: &Item, parts: usize, price: u32, locker: &Locker) -> Offer {
    let catalogue = &locker.catalogue;
    let kind = catalogue.kind(item);
    let holds = kind.and_then(|kind| kind.rounds.as_ref());
    let most = holds.map_or(0, Rounds::most);
    let count = item.count;
    let mut name = short(looks(&item.kind).name);
    let holds = match holds {
        Some(Rounds::Magazine { .. }) => {
            if count == 0 {
                let magazine = name.split(", ").next().unwrap_or_default();
                name = format!("{magazine}, empty");
            } else if count < most {
                name = format!("{name} {count}/{most}");
            }
            format!("{count} of {most}")
        }
        Some(Rounds::Loose { .. }) => {
            if count < most {
                name = format!("{name} ({count})");
            }
            rounds(count)
        }
        None => match parts {
            0 => String::new(),
            1 => "1 part".into(),
            parts => format!("{parts} parts"),
        },
    };
    let is_gun = kind.is_some_and(|kind| !kind.fed_by.is_empty());
    let fits = Fits::of(locker, item);
    let things = locker.stash.things();
    let is_worn = |id: &Id| {
        let packed = locker.stash.get(*id);
        packed.is_some_and(|packed| matches!(packed.place, Place::Worn(_)))
    };
    let takers = fits.as_ref().map_or(&[][..], Fits::takers);
    Offer {
        kind: item.kind.clone(),
        type_: types::of(&item.kind, catalogue),
        id: None,
        name,
        many: 1,
        price,
        closed: None,
        holds,
        fits: fits.as_ref().map(Fits::short),
        takers: takers.to_vec(),
        refills: fits
            .as_ref()
            .map_or_else(Vec::new, |fits| fits.refills().to_vec()),
        on_worn: takers.iter().any(is_worn),
        owned: things
            .filter(|(_, other)| other.item.kind == item.kind)
            .count(),
        picture: None,
        asks_twice: is_gun || parts > 0,
        on_market: None,
        notes: Vec::new(),
    }
}

/// The charisma that a trader asks for before they deal in one of these, if the player has less.
fn closed(wants: Wants, kind: &str, trader: &Trader, locker: &Locker) -> Option<u8> {
    match may(wants, kind, trader, locker) {
        Err(Why::Charisma(takes)) => Some(takes),
        _ => None,
    }
}

/// What a trader has for sale, by type and then in their own order. What is still closed is there too.
pub(super) fn buying(trader: &Trader, locker: &Locker) -> Vec<Offer> {
    let catalogue = &locker.catalogue;
    let offers = trader.sells.iter().map(|&kind| {
        let with = placeholders::comes_with(kind).unwrap_or_default();
        let item = catalogue.new_item(kind);
        let price = fits::price(locker, kind, trader);
        let magazine = with.get(placeholders::MAGAZINE).copied();
        let mut offer = offer(&item, 0, price, locker);
        if let Some(magazine) = magazine {
            offer.holds = loaded(catalogue.new_item(magazine).count, 0);
        }
        offer.closed = closed(Wants::Buy, kind, trader, locker);
        if offer.closed.is_some() {
            offer.notes.push(("Price", price.to_string()));
        }
        Offer {
            picture: Shown::new_of(kind),
            ..offer
        }
    });
    let mut offers: Vec<_> = offers.collect();
    offers.sort_by_key(|offer| offer.type_);
    offers
}

/// What is on the market. A kind that this game does not know is left out. `tells` if it matters what
/// has become of each.
pub(super) fn on_sale(listed: &[Listed], tells: bool, locker: &Locker) -> Vec<Offer> {
    let catalogue = &locker.catalogue;
    let known = listed.iter().filter_map(|one| {
        let Thing {
            kind,
            count,
            dials,
            on,
            ..
        } = &one.thing;
        let item = Item {
            count: *count,
            dials: *dials,
            ..catalogue.new_item(kind)
        };
        catalogue.kind(&item)?;
        let parts = more(kind, on.values().map(|part| part.kind.as_str()));
        let mut new = offer(&item, parts, one.price, locker);
        if let Some(magazine) = on.get(placeholders::MAGAZINE) {
            new.holds = loaded(magazine.count, parts);
        }
        if parts > 0 {
            new.name = format!("{} +{parts}", new.name);
        }
        new.picture = Shown::new_of(kind);
        new.on_market = Some((one.id, one.stands));
        let says = match one.stands {
            Stands::Open => "on sale",
            Stands::Over => "too old",
            Stands::Sold => "SOLD",
        };
        if tells {
            new.notes = vec![("It is", says.into())];
        }
        Some(new)
    });
    known.collect()
}

/// What the player can offer there, each for itself, for what it is worth until they say
/// something else.
pub(super) fn to_offer(locker: &Locker) -> Vec<Offer> {
    let worth = |id, item: &Item| {
        let is_own = !placeholders::is_given_away(&item.kind);
        is_own.then(|| {
            locker
                .stash
                .value(id, &locker.catalogue)
                .clamp(1, MOST_PRICE)
        })
    };
    let mut offers = lying(locker, worth);
    for offer in &mut offers {
        offer.many = 1;
        let pays = |trader: &&Trader| trader.takes.contains(offer.kind.as_str());
        let pays = traders::all().iter().filter(pays).map(|one| one.pays).max();
        if let Some(pays) = pays {
            let pays = paid(offer.price, pays).to_string();
            offer.notes = vec![("Traders", pays)];
        }
        offer.notes.push(you_get(offer.price));
    }
    offers
}

/// What a trader takes of what lies in the stash. Things that are the same are one row.
pub(super) fn selling(trader: &Trader, locker: &Locker) -> Vec<Offer> {
    let mut offers = lying(locker, |id, item| {
        let price = paid(locker.stash.value(id, &locker.catalogue), trader.pays);
        // Nothing is given away.
        let takes = price > 0 && trader.takes.contains(item.kind.as_str());
        takes.then_some(price)
    });
    for offer in &mut offers {
        offer.closed = closed(Wants::Sell, &offer.kind, trader, locker);
    }
    offers
}

/// What lies in the stash and has a price.
fn lying(locker: &Locker, price: impl Fn(Id, &Item) -> Option<u32>) -> Vec<Offer> {
    let (stash, catalogue) = (&locker.stash, &locker.catalogue);
    let mut offers = Vec::new();
    for (id, many) in stash.alike(catalogue) {
        let Some(packed) = stash.get(id) else {
            continue;
        };
        let Some(price) = price(id, &packed.item) else {
            continue;
        };
        let parts = stash.fitted(id);
        let parts = more(
            &packed.item.kind,
            parts.map(|(_, _, on)| on.item.kind.as_str()),
        );
        let magazine = stash.magazine_in(id, catalogue);
        let mut new = offer(&packed.item, parts, price, locker);
        if let Some((_, inside)) = magazine {
            new.holds = loaded(inside.count, parts);
        }
        if parts > 0 {
            new.name = format!("{} +{parts}", new.name);
        }
        new.many = many;
        new.id = Some(id);
        new.picture = Shown::of(id, locker);
        offers.push(new);
    }
    // By name, and of one name the fullest first.
    offers.sort_by_key(|o| {
        let count = o.id.and_then(|id| stash.get(id)).map(|p| p.item.count);
        (looks(&o.kind).name, std::cmp::Reverse(count))
    });
    offers
}

/// All that lies in the stash and is the same as this one, which comes first.
pub(super) fn alike(id: Id, locker: &Locker) -> Vec<Id> {
    let (stash, catalogue) = (&locker.stash, &locker.catalogue);
    let looks = |id: Id| {
        let Item {
            kind,
            count,
            layers,
            chamber,
            ..
        } = &stash.get(id)?.item;
        let rounds = catalogue.kind(&stash.get(id)?.item)?.rounds.as_ref();
        let kind = match rounds {
            // Empty, it is the same magazine whatever was in it.
            Some(Rounds::Magazine { family, .. }) if *count == 0 => family,
            _ => kind,
        };
        let on = stash.fitted(id);
        let mut on: Vec<_> = on
            .map(|(at, _, on)| {
                let Item {
                    kind,
                    count,
                    layers,
                    ..
                } = &on.item;
                (at, kind.as_str(), *count, layers)
            })
            .collect();
        on.sort_unstable();
        // One with things in it is like no other.
        let full = stash.holds_any(id).then_some(id);
        Some((kind.as_str(), *count, layers, chamber, on, full))
    };
    let lies = |place| matches!(place, Place::Tiles { grid, .. } if grid == Grid::Stash);
    let this = looks(id);
    let others = stash
        .things()
        .filter(|(other, packed)| *other != id && lies(packed.place) && looks(*other) == this);
    [id].into_iter()
        .chain(others.map(|(other, _)| other))
        .collect()
}

#[cfg(test)]
mod tests {
    use backup_sim::character::{Stat, Stats};

    use super::*;
    use crate::menus::terminal::desk;

    #[test]
    fn only_parts_that_a_gun_does_not_come_with_are_told() {
        for gun in [
            "g9",
            "smg9",
            "mk4",
            "mk16",
            "novacain",
            "giselle",
            "hyna",
            "canis",
            "mk7",
            "huntx",
            "k47",
            "k74",
            "k74u",
            "k9",
            "shaft",
            "threadcutter",
            "thunderstorm",
            "jukebox",
            "xrc",
        ] {
            let gun = format!("placeholder:{gun}");
            let with = placeholders::comes_with(&gun).unwrap();
            assert_eq!(more(&gun, with.values().copied()), 0, "{gun}");
        }
        let on = ["placeholder:mk16_barrel", "placeholder:red_dot"];
        assert_eq!(more("placeholder:mk4", on.into_iter()), 2);
        assert_eq!(loaded(30, 0), "30 rounds");
        assert_eq!(loaded(1, 0), "1 round");
        assert_eq!(loaded(1, 2), "1 rd +2");
        assert!(loaded(100, 11).len() <= 11);
    }

    /// Everything there can be, however much there is of it. What is for sale has its whole name.
    #[test]
    fn every_name_fits_beside_its_price() {
        let locker = Locker::with_everything().unwrap();
        // Also beside what it takes while it is closed.
        let mut beginner = locker.clone();
        beginner.charisma = Stat::Charisma.first();
        let mut cut = Vec::new();
        for trader in crate::content::traders::all() {
            let closed = buying(trader, &beginner);
            for offer in buying(trader, &locker).into_iter().chain(closed) {
                let label = offer.label(desk::room(&offer));
                if label != offer.name {
                    cut.push((offer.name, label));
                }
            }
            for mut offer in selling(trader, &locker) {
                (offer.many, offer.price) = (12, 9_999);
                let (label, room) = (offer.label(desk::room(&offer)), desk::room(&offer));
                assert!(width(&label) <= room && label.ends_with(" x12"), "{label}");
            }
        }
        assert!(cut.is_empty(), "{cut:#?}");
        let item = locker.catalogue.new_item("placeholder:smg9_magazine");
        let mut offer = offer(&item, 0, 146, &locker);
        (offer.name, offer.many) = ("SMG9 mag, hollow point 28/30".into(), 3);
        let label = offer.label(desk::room(&offer));
        assert!(
            label.starts_with("SMG9 mag") && label.ends_with(" 28/30 x3"),
            "{label}"
        );
        offer.name = "SMG9 mag, ball 28/30".into();
        assert_eq!(offer.label(desk::room(&offer)), "SMG9 ball 28/30 x3");
    }
}
