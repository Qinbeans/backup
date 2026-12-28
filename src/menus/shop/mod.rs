//! Dealing with a trader: what is on the list to buy or to sell, what happens when one of it
//! is chosen, and what is said then. Nothing here draws or plays anything.

use anyhow::Result;
use backup_sim::stash::{Denied, Id, Item, Rounds, paid};

mod types;

use super::fits::{self, Fits};
use super::input::Input;
use super::screens::Screen;
use super::stash::{Details, Other, Shown};
use super::terminal::layout;
use crate::content::pack;
use crate::content::placeholders::{self, looks};
use crate::content::traders::{self, MONEY, Trader};
use crate::logging::events;
use crate::storage::stash::Locker;
use types::Type;

/// Names on the list that are longer than this would run into the large picture.
#[cfg(test)]
const LIST_LONGEST: usize = 24;

/// One row of the list.
#[derive(Clone, Debug, PartialEq)]
pub struct Offer {
    pub kind: String,
    type_: Type,
    /// Which one is sold.
    id: Option<Id>,
    name: String,
    /// The name, with how many there are.
    pub label: String,
    pub price: u32,
    /// What is said below the large picture.
    pub about: [String; 4],
    /// Whether it goes on anything that the player has, if it belongs on something.
    pub fits: Option<bool>,
    /// If it has been modelled.
    pub picture: Option<Shown>,
    /// Guns, and what has something on it, are not sold by mistake.
    asks_twice: bool,
}

impl Offer {
    /// All that there is to know about it, and what is worn in its place.
    pub fn details(&self, locker: &Locker) -> Result<Option<(Details, Option<Other>)>> {
        let Some(id) = self.id else {
            return Details::of_new(locker, &self.kind);
        };
        let Some(details) = Details::of(locker, id)? else {
            return Ok(None);
        };
        let other = details.beside(locker, Details::rival(locker, id))?;
        Ok(Some((details, other)))
    }
}

/// How a deal ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Heard {
    Deal,
    Refusal,
}

impl Heard {
    /// The name of its sound.
    pub fn sound(self) -> &'static str {
        match self {
            Self::Deal => "deal",
            Self::Refusal => "refusal",
        }
    }
}

/// The list that is open, and what was last said at it.
#[derive(Debug, Default)]
pub struct Counter {
    screen: Option<Screen>,
    /// Those of the chosen type.
    offers: Vec<Offer>,
    /// The types on the whole list, if there are several.
    types: Vec<Type>,
    /// Without one, everything is listed.
    type_: Option<Type>,
    /// The type that each list was left at.
    left: Vec<(Screen, Option<Type>)>,
    said: String,
    /// The row that has been chosen once and waits to be chosen again.
    asked: Option<usize>,
    /// The row onto which something else came because all of what was sold there is gone. It is not
    /// sold by whoever goes on choosing.
    slid: Option<usize>,
}

/// The trader of a list, and whether it is what is bought from them.
fn dealing(screen: Screen) -> Option<(&'static Trader, bool)> {
    let (index, buying) = match screen {
        Screen::Buy(index) => (index, true),
        Screen::Sell(index) => (index, false),
        _ => return None,
    };
    Some((traders::all().get(index)?, buying))
}

/// A name as it is on the list, where there is not much room.
fn short(name: &str) -> String {
    if let Some((magazine, round)) = name.split_once(" magazine, ") {
        let round = match round {
            "armour piercing" => "AP",
            "hollow point" => "HP",
            "subsonic" => "sub",
            "00 buck" => "00",
            "No. 4 buck" => "#4",
            "flechette" => "flch",
            "green tip" => "green",
            "open tip" => "open",
            // Nothing else for it is called that.
            "300 BLK ball" => "300",
            "300 BLK copper" => "copper",
            "300 BLK subsonic" => "sub",
            round => round,
        };
        // How full it is comes after that, and tells what it is too.
        let is_long = magazine.len() > 5;
        let mag = if is_long { "" } else { " mag" };
        return format!("{magazine}{mag}, {round}");
    }
    let name = name.replace("armour piercing", "AP");
    let name = name.replace("hollow point", "HP");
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

/// How large the dot of a sight is, to choose by it without opening each.
fn dot(kind: &str) -> Option<String> {
    let folder = looks(kind).model.filter(|m| m.starts_with("items/"))?;
    let dot = pack::Item::load(folder).ok()?.dot?;
    let first = dot.sets.first()?;
    let ring = if first.ring.is_some() { " + ring" } else { "" };
    Some(format!("{} MOA{ring}", first.moa))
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
            0 => dot(&item.kind).unwrap_or_default(),
            1 => "1 part".into(),
            parts => format!("{parts} parts"),
        },
    };
    let size = placeholders::size(&item.kind);
    let is_gun = kind.is_some_and(|kind| !kind.fed_by.is_empty());
    let fits = Fits::of(locker, item);
    Offer {
        kind: item.kind.clone(),
        type_: types::of(&item.kind, catalogue),
        id: None,
        label: name.clone(),
        name,
        price,
        about: [
            format!("{} x {} tiles", size.wide, size.high),
            format!("{price} {MONEY}"),
            holds,
            fits.as_ref().map(Fits::short).unwrap_or_default(),
        ],
        fits: fits.as_ref().map(Fits::goes_on_yours),
        picture: None,
        asks_twice: is_gun || parts > 0,
    }
}

/// What a trader has for sale.
fn buying(trader: &Trader, locker: &Locker) -> Vec<Offer> {
    let catalogue = &locker.catalogue;
    let offers = trader.sells.iter().map(|&kind| {
        let with = placeholders::comes_with(kind).unwrap_or_default();
        let item = catalogue.new_item(kind);
        let price = fits::price(locker, kind, trader);
        let magazine = with.get(placeholders::MAGAZINE).copied();
        let mut offer = offer(&item, 0, price, locker);
        if let Some(magazine) = magazine {
            offer.about[2] = loaded(catalogue.new_item(magazine).count, 0);
        }
        Offer {
            picture: Shown::new_of(kind),
            ..offer
        }
    });
    offers.collect()
}

/// What a trader takes of what lies in the stash. Things that are the same are one row.
fn selling(trader: &Trader, locker: &Locker) -> Vec<Offer> {
    let (stash, catalogue) = (&locker.stash, &locker.catalogue);
    let mut offers = Vec::new();
    for (id, many) in stash.alike(catalogue) {
        let Some(packed) = stash.get(id) else {
            continue;
        };
        let price = paid(stash.value(id, catalogue), trader.pays);
        // Nothing is given away.
        if price == 0 || !trader.takes.contains(packed.item.kind.as_str()) {
            continue;
        }
        let parts = stash.fitted(id);
        let parts = more(
            &packed.item.kind,
            parts.map(|(_, _, on)| on.item.kind.as_str()),
        );
        let magazine = stash.magazine_in(id, catalogue);
        let mut new = offer(&packed.item, parts, price, locker);
        if let Some((_, inside)) = magazine {
            new.about[2] = loaded(inside.count, parts);
        }
        if parts > 0 {
            new.name = format!("{} +{parts}", new.name);
        }
        new.label = match many {
            1 => new.name.clone(),
            many => format!("{} x{many}", new.name),
        };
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

impl Counter {
    /// Call with the screen that is open. Only a deal changes what is owned while a list is
    /// open, so the list is made anew when another is opened and after a deal. Each shows the type
    /// that it was left at.
    ///
    /// Returns whether there is nothing of that type any more, so that it is another list.
    pub fn look(&mut self, screen: Screen, locker: &Locker) -> bool {
        if self.screen == Some(screen) {
            return false;
        }
        if let Some(before) = self.screen.filter(|&before| dealing(before).is_some()) {
            self.left.retain(|(list, _)| *list != before);
            self.left.push((before, self.type_));
        }
        self.screen = Some(screen);
        self.quiet();
        let left = self.left.iter().find(|(list, _)| *list == screen);
        self.type_ = left.and_then(|(_, type_)| *type_);
        let wanted = self.type_;
        self.list(screen, locker);
        self.type_ != wanted
    }

    /// Nothing was said, and nothing waits to be chosen again.
    fn quiet(&mut self) {
        self.said.clear();
        (self.asked, self.slid) = (None, None);
    }

    fn list(&mut self, screen: Screen, locker: &Locker) {
        let mut offers = match dealing(screen) {
            Some((trader, true)) => buying(trader, locker),
            Some((trader, false)) => selling(trader, locker),
            None => Vec::new(),
        };
        self.types = offers.iter().map(|offer| offer.type_).collect();
        self.types.sort_unstable();
        self.types.dedup();
        if self.types.len() < 2 {
            self.types.clear();
        }
        // The last of its type may have been sold.
        self.type_ = self.type_.filter(|type_| self.types.contains(type_));
        if let Some(type_) = self.type_ {
            offers.retain(|offer| offer.type_ == type_);
        }
        self.offers = offers;
    }

    /// The names of the types to choose from, and which is chosen. There are none if all is of
    /// one type.
    pub fn types(&self) -> (Vec<&'static str>, usize) {
        if self.types.is_empty() {
            return (Vec::new(), 0);
        }
        let names = self.types.iter().map(|type_| type_.name());
        let chosen = self.types.iter().position(|&one| Some(one) == self.type_);
        let names = [types::ALL].into_iter().chain(names).collect();
        (names, chosen.map_or(0, |chosen| chosen + 1))
    }

    /// Go to the type that a key or a click asks for. Returns whether the list is another now.
    pub fn turn(&mut self, input: &Input, locker: &Locker) -> bool {
        let Some(screen) = self.screen else {
            return false;
        };
        let (names, now) = self.types();
        let (x, y) = input.pointer;
        let at = (x - layout::shift(input.width), y);
        let under = || layout::type_at(&names, now, at).filter(|_| input.click);
        let next = match (input.left, input.right) {
            // Around, since there can be many.
            (true, false) => now.checked_sub(1).or(names.len().checked_sub(1)),
            (false, true) if now + 1 < names.len() => Some(now + 1),
            (false, true) => Some(0),
            _ => under(),
        };
        let Some(next) = next.filter(|&next| next != now) else {
            return false;
        };
        self.type_ = next.checked_sub(1).map(|at| self.types[at]);
        self.quiet();
        self.list(screen, locker);
        true
    }

    pub fn offers(&self) -> &[Offer] {
        &self.offers
    }

    /// What was last said, if anything.
    pub fn said(&self) -> &str {
        &self.said
    }

    /// Which row is chosen now. Going elsewhere takes back the first of two choices.
    pub fn at(&mut self, row: usize) {
        self.slid = self.slid.filter(|slid| *slid == row);
        if self.asked.is_some_and(|asked| asked != row) {
            self.asked = None;
            self.said.clear();
        }
    }

    /// Buy or sell what is on a row.
    pub fn choose(&mut self, row: usize, locker: &mut Locker) -> Option<Heard> {
        let screen = self.screen?;
        let (trader, buys) = dealing(screen)?;
        let offer = self.offers.get(row)?.clone();
        let has_slid = self.slid.take() == Some(row);
        let asks = has_slid || (offer.asks_twice && self.asked != Some(row));
        if !buys && asks {
            self.asked = Some(row);
            self.said = "AGAIN TO SELL IT".into();
            return None;
        }
        self.asked = None;
        let done = match offer.id {
            None => locker.buy(&offer.kind, trader.asks),
            Some(id) => locker.sell(id, trader.pays),
        };
        let heard = match done {
            Ok(price) => {
                let kind = offer.kind.as_str();
                let money = locker.money;
                if buys {
                    tracing::info!(event = events::THING_BOUGHT, kind, price, money);
                    self.said = format!("BOUGHT: {}", offer.name);
                } else {
                    tracing::info!(event = events::THING_SOLD, kind, price, money);
                    self.said = format!("SOLD: {}", offer.name);
                }
                Heard::Deal
            }
            Err(why) => {
                self.said = match why {
                    Denied::NotEnough => format!("NOT ENOUGH {MONEY}"),
                    Denied::NoRoom => "NO ROOM IN THE STASH".into(),
                    Denied::Unknown => "NOT FOR SALE".into(),
                };
                Heard::Refusal
            }
        };
        self.list(screen, locker);
        let is_sold = !buys && heard == Heard::Deal;
        // The same row stays chosen, or else the last there is.
        let now = row.min(self.offers.len().saturating_sub(1));
        let is_same =
            |o: &Offer| (&o.kind, &o.name, o.price) == (&offer.kind, &offer.name, offer.price);
        let has_more = self.offers.get(now).is_some_and(is_same);
        self.slid = (is_sold && !has_more).then_some(now);
        Some(heard)
    }
}

#[cfg(test)]
mod tests {
    use backup_sim::stash::{Grid, Place, Stash};

    use super::*;
    use crate::menus::screens::terminal::LONGEST;

    fn index(id: &str) -> usize {
        traders::all().iter().position(|t| t.id == id).unwrap()
    }

    fn open(screen: Screen, locker: &Locker) -> Counter {
        let mut counter = Counter::default();
        counter.look(screen, locker);
        counter
    }

    fn row(counter: &Counter, label: &str) -> usize {
        let found = counter.offers().iter().position(|o| o.label == label);
        let all: Vec<_> = counter.offers().iter().map(|o| &o.label).collect();
        found.unwrap_or_else(|| panic!("no {label} in {all:?}"))
    }

    /// Lay new things of these kinds on the tiles.
    fn stash(locker: &mut Locker, kinds: &[&str]) {
        locker.stash = Stash::new(placeholders::STASH_SIZE);
        for kind in kinds {
            let item = locker.catalogue.new_item(&format!("placeholder:{kind}"));
            let added = locker
                .stash
                .add_anywhere(&item, Grid::Stash, &locker.catalogue);
            added.unwrap();
        }
    }

    /// Whoever looks for a sight sees how large the dot is before buying it.
    #[test]
    fn sights_say_how_large_their_dot_is() {
        let size = |kind: &str| dot(&format!("placeholder:{kind}"));
        assert_eq!(size("maelstrom_sparq").as_deref(), Some("2 MOA"));
        assert_eq!(size("eyeotek_holo").as_deref(), Some("1 MOA + ring"));
        assert_eq!(size("bandage"), None);
        assert_eq!(size("smg9"), None);
    }

    #[test]
    fn buying_to_the_last_credit_and_then_no_more() {
        let mut locker = Locker::unsaved().unwrap();
        stash(&mut locker, &[]);
        locker.money = 80;
        let mut counter = open(Screen::Buy(index("night_nurse")), &locker);
        let bandage = row(&counter, "Bandage");
        for left in [40, 0] {
            assert_eq!(counter.choose(bandage, &mut locker), Some(Heard::Deal));
            assert_eq!((locker.money, counter.said()), (left, "BOUGHT: Bandage"));
        }
        let before = locker.stash.clone();
        assert_eq!(counter.choose(bandage, &mut locker), Some(Heard::Refusal));
        assert_eq!(counter.said(), "NOT ENOUGH CR");
        assert_eq!((locker.money, &locker.stash), (0, &before));
    }

    #[test]
    fn what_has_no_room_is_not_paid_for() {
        let mut locker = Locker::with_everything().unwrap();
        locker.money = 1_000_000;
        let mut counter = open(Screen::Buy(index("foreman")), &locker);
        let smg9 = row(&counter, "SMG9");
        let refused = (0..20).find_map(|_| {
            let before = (locker.money, locker.stash.clone());
            let heard = counter.choose(smg9, &mut locker);
            (heard == Some(Heard::Refusal)).then_some(before)
        });
        let (money, stash) = refused.expect("it fills up");
        assert_eq!((locker.money, &locker.stash), (money, &stash));
        assert_eq!(counter.said(), "NO ROOM IN THE STASH");
    }

    #[test]
    fn the_same_things_are_one_row_and_worn_ones_are_none() {
        let mut locker = Locker::unsaved().unwrap();
        stash(&mut locker, &["g9_magazine"; 4]);
        let item = locker.catalogue.new_item("placeholder:g9_magazine");
        let added = locker
            .stash
            .add_anywhere(&item, Grid::Stash, &locker.catalogue);
        let id = added.unwrap();
        locker.stash.set_rounds(id, "placeholder:g9_magazine", 7);
        let gun = locker.catalogue.new_item("placeholder:g9");
        let worn = Place::Worn(backup_sim::stash::Slot::FirstWeapon);
        locker.stash.add(gun, worn, &locker.catalogue).unwrap();

        let mut counter = open(Screen::Sell(index("foreman")), &locker);
        let labels: Vec<_> = counter.offers().iter().map(|o| o.label.as_str()).collect();
        assert_eq!(labels, ["G9 mag, ball x4", "G9 mag, ball 7/15"]);
        let prices: Vec<_> = counter.offers().iter().map(|o| o.price).collect();
        assert_eq!(prices, [31, 27], "of 78 and 68");
        locker.money = 0;
        assert_eq!(counter.choose(0, &mut locker), Some(Heard::Deal));
        assert_eq!(counter.offers()[0].label, "G9 mag, ball x3");
        assert_eq!((locker.money, counter.said()), (31, "SOLD: G9 mag, ball"));
        // The nurse has no use for them.
        let nurse = open(Screen::Sell(index("night_nurse")), &locker);
        assert!(nurse.offers().is_empty());
    }

    #[test]
    fn one_type_at_a_time() {
        let mut locker = Locker::unsaved().unwrap();
        stash(&mut locker, &["red_dot", "bandage", "eyeotek_holo", "g9"]);
        let key = |right: bool| Input {
            left: !right,
            right,
            ..Input::default()
        };
        let (left, right) = (key(false), key(true));
        let mut counter = open(Screen::Sell(index("magpie")), &locker);
        assert_eq!(counter.types(), (vec!["ALL", "GUNS", "SIGHTS", "MEDS"], 0));
        assert_eq!(counter.offers().len(), 4);
        assert!(counter.turn(&right, &locker) && counter.turn(&right, &locker));
        let labels: Vec<_> = counter.offers().iter().map(|o| o.label.as_str()).collect();
        assert_eq!(labels, ["Eyeotek holo", "Red dot"]);
        // It stays while there is something left of it.
        counter.choose(1, &mut locker);
        assert_eq!((counter.types().1, counter.offers().len()), (2, 1));
        assert_eq!(counter.choose(0, &mut locker), None, "another thing");
        assert_eq!(counter.choose(0, &mut locker), Some(Heard::Deal));
        assert_eq!(counter.types(), (vec!["ALL", "GUNS", "MEDS"], 0));
        assert_eq!(counter.offers().len(), 2);
        // That is a whole other list, of which nothing is sold by going on.
        assert_eq!(counter.offers()[0].label, "Bandage");
        assert_eq!(counter.choose(0, &mut locker), None);
        assert_eq!(counter.offers().len(), 2);
        // Around both ends.
        assert!(counter.turn(&left, &locker));
        assert_eq!(counter.types().1, 2);
        assert!(counter.turn(&right, &locker));
        assert_eq!(counter.types().1, 0);
        // A gun that waits to be chosen again does so no longer.
        let g9 = row(&counter, "G9");
        assert_eq!(counter.choose(g9, &mut locker), None);
        counter.turn(&right, &locker);
        assert_eq!(counter.said(), "");
        assert_eq!(counter.choose(0, &mut locker), None);

        // Every new list starts with everything, and one of a single type has no others.
        counter.look(Screen::Buy(index("night_nurse")), &locker);
        assert_eq!(counter.types(), (vec![], 0));
        assert!(!counter.turn(&right, &locker) && !counter.turn(&left, &locker));
        assert_eq!(counter.offers().len(), 2);
    }

    #[test]
    fn every_type_can_be_clicked_and_fits_on_the_glass() {
        let locker = Locker::unsaved().unwrap();
        for trader in 0..traders::all().len() {
            let mut counter = open(Screen::Buy(trader), &locker);
            let (names, _) = counter.types();
            let mut offered = 0;
            for wanted in 1..names.len() {
                let before = counter.types().1;
                // Those that are out of sight come with the arrow.
                let line = layout::types(&names, before);
                let seen = line.names.iter().find(|(name, _)| *name == wanted);
                let area = seen.map(|(_, area)| *area).or(line.next).unwrap();
                assert!(area.x >= layout::LEFT - 4.0);
                assert!(area.x + area.wide <= layout::LEFT + layout::WIDE);
                let pointer = (area.x + 50.0 + 4.0, area.y + 4.0);
                let click = Input {
                    pointer,
                    click: true,
                    width: layout::NARROWEST + 100.0,
                    ..Input::default()
                };
                assert!(counter.turn(&click, &locker), "{}", names[wanted]);
                assert_eq!(counter.types().1, wanted);
                assert!(!counter.offers().is_empty());
                offered += counter.offers().len();
            }
            if !names.is_empty() {
                assert_eq!(offered, traders::all()[trader].sells.len());
            }
        }
    }

    #[test]
    fn a_gun_is_asked_about_once_more() {
        let mut locker = Locker::unsaved().unwrap();
        stash(&mut locker, &["g9", "bandage"]);
        let mut counter = open(Screen::Sell(index("magpie")), &locker);
        let (g9, bandage) = (row(&counter, "G9"), row(&counter, "Bandage"));
        assert_eq!(counter.choose(g9, &mut locker), None);
        assert_eq!(counter.said(), "AGAIN TO SELL IT");
        // Looking elsewhere takes it back.
        counter.at(bandage);
        counter.at(g9);
        assert_eq!(counter.choose(g9, &mut locker), None);
        assert_eq!(counter.choose(g9, &mut locker), Some(Heard::Deal));
        assert_eq!(locker.money, 500 + 63, "it has no parts on it");
        // Anything else goes at once, if it was chosen and did not just come there.
        counter.at(1);
        counter.at(0);
        assert_eq!(counter.choose(0, &mut locker), Some(Heard::Deal));
        assert!(counter.offers().is_empty());
        assert_eq!(counter.choose(0, &mut locker), None);
    }

    #[test]
    fn whoever_goes_on_choosing_sells_only_more_of_the_same() {
        let mut locker = Locker::unsaved().unwrap();
        stash(
            &mut locker,
            &["bandage", "bandage", "medkit", "scrap", "wrench"],
        );
        let mut counter = open(Screen::Sell(index("magpie")), &locker);
        let mut choose = |counter: &mut Counter, row| {
            let heard = counter.choose(row, &mut locker);
            // As every frame does, with the row that stays chosen.
            counter.at(row.min(counter.offers().len().saturating_sub(1)));
            heard
        };
        for _ in 0..2 {
            assert_eq!(choose(&mut counter, 0), Some(Heard::Deal), "a bandage");
        }
        assert_eq!(counter.said(), "SOLD: Bandage");
        assert_eq!(choose(&mut counter, 0), None);
        assert_eq!(counter.said(), "AGAIN TO SELL IT");
        assert_eq!(choose(&mut counter, 0), Some(Heard::Deal), "the medkit");
        // A row that was gone to, or clicked, is meant.
        assert_eq!(counter.offers().len(), 2);
        assert_eq!(choose(&mut counter, 1), Some(Heard::Deal));
        assert_eq!(choose(&mut counter, 0), None, "it is the last row now");
        assert_eq!(choose(&mut counter, 0), Some(Heard::Deal));
        assert!(counter.offers().is_empty());
    }

    #[test]
    fn every_list_keeps_its_type() {
        let mut locker = Locker::unsaved().unwrap();
        stash(&mut locker, &["red_dot", "bandage", "g9"]);
        let (sell, buy) = (index("magpie"), index("foreman"));
        let (sell, buy) = (Screen::Sell(sell), Screen::Buy(buy));
        let right = Input {
            right: true,
            ..Input::default()
        };
        let mut counter = open(sell, &locker);
        counter.turn(&right, &locker);
        counter.turn(&right, &locker);
        assert!(!counter.look(buy, &locker));
        assert_eq!(counter.types().1, 0);
        counter.turn(&right, &locker);
        // By way of anything else.
        for _ in 0..2 {
            assert!(!counter.look(Screen::Main, &locker));
            assert!(!counter.look(sell, &locker));
            let (names, at) = counter.types();
            assert_eq!((names[at], counter.offers().len()), ("SIGHTS", 1));
            assert!(!counter.look(buy, &locker));
            assert_eq!(counter.types().1, 1);
        }
        stash(&mut locker, &["bandage", "g9"]);
        assert!(counter.look(sell, &locker), "there is no sight any more");
        assert_eq!((counter.types().1, counter.offers().len()), (0, 2));
    }

    #[test]
    fn only_parts_that_a_gun_does_not_come_with_are_told() {
        for gun in [
            "g9", "smg9", "mk4", "mk16", "novacain", "giselle", "hyna", "canis",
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

    /// Everything there can be, in every state that names it differently.
    #[test]
    fn every_line_fits_on_the_glass() {
        let locker = Locker::unsaved().unwrap();
        let catalogue = &locker.catalogue;
        for (kind, _) in placeholders::tagged().unwrap() {
            let mut item = catalogue.new_item(kind);
            let most = item.count;
            for count in [most, most.saturating_sub(1), 0] {
                item.count = count;
                let offer = offer(&item, 11, 99_999, &locker);
                // Only on some is there room for others.
                let kind = catalogue.kind(&item).unwrap();
                let longest = if kind.mounts.is_empty() {
                    format!("{} x99", offer.name)
                } else {
                    format!("{} +11 x99", offer.name)
                };
                assert!(longest.len() <= LIST_LONGEST, "{longest}");
                for said in [format!("BOUGHT: {}", offer.name), offer.label.clone()] {
                    assert!(said.len() <= LONGEST, "{said}");
                }
                assert!(offer.about.iter().all(|line| line.len() <= 11), "{offer:?}");
            }
        }
    }
}
