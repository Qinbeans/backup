//! Dealing with a trader: what is on the list to buy or to sell, what happens when one of it
//! is chosen, and what is said then. Nothing here draws or plays anything.

use backup_sim::stash::{Id, Item, Place, Slot};

mod market;
mod offers;
mod types;

use super::fits;
use super::input::Input;
use super::screens::Screen;
use crate::content::placeholders::looks;
use crate::content::traders::{self, Trader};
use crate::logging::events;
use crate::online::things::At;
use crate::storage::stash::Locker;
use crate::trade::{self, Deal, Wants, Why, may};
use market::Stall;
pub use market::{NO_RADIO, NOBODY};
pub use offers::{Offer, short};
use types::Type;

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

/// The first of two choices, which waits for the other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Asked {
    row: usize,
    /// Of the thing there, and not only one of them.
    all: bool,
}

/// The list that is open, and what was last said at it.
#[derive(Debug, Default)]
pub struct Counter {
    screen: Option<Screen>,
    /// Everything on the list.
    all: Vec<Offer>,
    /// Those of the chosen type that go on the chosen gun.
    offers: Vec<Offer>,
    /// The types on the list.
    types: Vec<Type>,
    /// Without one, every type is listed.
    type_: Option<Type>,
    /// The type that each list was left at.
    left: Vec<(Screen, Option<Type>)>,
    /// The gun that the player looks for things for, with every trader. Without one, everything
    /// is listed.
    gun: Option<Id>,
    /// The guns that are worn and that this trader sells something for.
    guns: Vec<(Id, &'static str)>,
    said: String,
    /// The row that is chosen.
    at: usize,
    asked: Option<Asked>,
    /// The row onto which something else came because all of what was sold there is gone. It is not
    /// sold by whoever goes on choosing.
    slid: Option<usize>,
    /// What was done last, until somebody asks.
    dealt: Option<Deal>,
    /// What each trader has for the player's guns, once that has been counted.
    help: Vec<(usize, Vec<String>)>,
    /// The market of the players.
    stall: Stall,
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

/// The guns that are worn, the first weapon first. Of two that are the same one is enough.
fn worn(locker: &Locker) -> Vec<(Id, &'static str)> {
    let mut guns = Vec::new();
    for slot in [Slot::FirstWeapon, Slot::SecondWeapon] {
        let mut things = locker.stash.things();
        let gun = things.find(|(_, packed)| packed.place == Place::Worn(slot));
        let gun = gun.map(|(id, packed)| (id, looks(&packed.item.kind).name));
        guns.extend(gun.filter(|(_, name)| guns.iter().all(|(_, other)| other != name)));
    }
    guns
}

impl Counter {
    /// Call with the screen that is open. Only a deal changes what is owned while a list is
    /// open, so the list is made anew when another is opened and after a deal. Each shows the type
    /// that it was left at.
    ///
    /// Returns whether nothing of that is for the chosen gun, so that everything for it is listed.
    pub fn look(&mut self, screen: Screen, locker: &Locker) -> bool {
        if self.screen == Some(screen) {
            return false;
        }
        if let Some(before) = self.screen.filter(|before| before.is_list()) {
            self.left.retain(|(list, _)| *list != before);
            self.left.push((before, self.type_));
        }
        self.screen = Some(screen);
        self.quiet();
        self.help.clear();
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

    /// What was bought or sold since the last time.
    pub fn dealt(&mut self) -> Option<Deal> {
        self.dealt.take()
    }

    /// Nothing can be dealt with now, and this is why.
    pub fn refuse(&mut self, why: &str) -> Heard {
        self.quiet();
        self.said = why.to_uppercase();
        Heard::Refusal
    }

    /// What is owned is not what it was: everything is listed anew.
    pub fn list_anew(&mut self, locker: &Locker) {
        self.help.clear();
        self.quiet();
        if let Some(screen) = self.screen {
            self.list(screen, locker);
        }
    }

    /// Everything that is on this list now.
    fn list(&mut self, screen: Screen, locker: &Locker) {
        self.stall.typed_enough();
        self.all = match dealing(screen) {
            Some((trader, true)) => offers::buying(trader, locker),
            Some((trader, false)) => offers::selling(trader, locker),
            None => match screen {
                Screen::Market(trade) => self.stall.offers(trade, locker),
                _ => Vec::new(),
            },
        };
        self.guns.clear();
        if matches!(screen, Screen::Buy(_)) {
            let takes = |gun| self.all.iter().any(|offer| offer.is_for(gun));
            self.guns = worn(locker);
            self.guns.retain(|(gun, _)| takes(*gun));
        }
        let gun = self.gun();
        let has = |type_, for_gun: bool| {
            let mut all = self.all.iter().filter(|offer| offer.type_ == type_);
            all.any(|offer| !for_gun || gun.is_none_or(|gun| offer.is_for(gun.0)))
        };
        // Sold out it stays, but whoever looks for things for a gun gets those that there are.
        self.type_ = self
            .type_
            .filter(|&type_| has(type_, true) || !has(type_, false));
        self.sift();
    }

    /// Those of the chosen type that go on the chosen gun.
    fn sift(&mut self) {
        let gun = self.gun().map(|(id, _)| id);
        let goes = |offer: &&Offer| gun.is_none_or(|gun| offer.is_for(gun));
        let for_gun = self.all.iter().filter(goes);
        let types = for_gun.clone().map(|offer| offer.type_).chain(self.type_);
        self.types = types.collect();
        self.types.sort_unstable();
        self.types.dedup();
        let of_type = for_gun.filter(|offer| self.type_.is_none_or(|type_| offer.type_ == type_));
        self.offers = of_type.cloned().collect();
    }

    /// The names of the types to choose from, and which is chosen. The first one is everything.
    pub fn types(&self) -> (Vec<&'static str>, usize) {
        let names = self.types.iter().map(|type_| type_.name());
        let chosen = self.types.iter().position(|&one| Some(one) == self.type_);
        let names = [types::ALL].into_iter().chain(names).collect();
        (names, chosen.map_or(0, |chosen| chosen + 1))
    }

    /// The gun that things are listed for, if this trader has any for it, with its name.
    pub fn gun(&self) -> Option<(Id, &'static str)> {
        let mut guns = self.guns.iter();
        guns.find(|(id, _)| Some(*id) == self.gun).copied()
    }

    /// Whether there is a gun to list things for.
    pub fn has_guns(&self) -> bool {
        !self.guns.is_empty()
    }

    /// Go to the type that a key asks for or that was clicked, or to what goes on a gun. Returns
    /// the row to choose if the list is another now.
    pub fn turn(&mut self, input: &Input, clicked: Option<usize>) -> Option<usize> {
        self.screen.filter(|screen| screen.is_list())?;
        if input.own && self.has_guns() {
            return Some(self.turn_to_gun());
        }
        let (names, now) = self.types();
        let next = match (input.left, input.right) {
            // Around, since there can be many.
            (true, false) => now.checked_sub(1).or(names.len().checked_sub(1)),
            (false, true) if now + 1 < names.len() => Some(now + 1),
            (false, true) => Some(0),
            _ => clicked,
        };
        let next = next.filter(|&next| next != now && next < names.len())?;
        self.type_ = next.checked_sub(1).map(|at| self.types[at]);
        self.quiet();
        self.sift();
        Some(0)
    }

    /// From everything to the first gun, the second, and back. What was chosen stays so if it is
    /// still there.
    fn turn_to_gun(&mut self) -> usize {
        let now = self.gun().map(|(id, _)| id);
        let at = self.guns.iter().position(|(id, _)| Some(*id) == now);
        let next = self.guns.get(at.map_or(0, |at| at + 1));
        self.gun = next.map(|(id, _)| *id);
        let kind = self.offers.get(self.at).map(|offer| offer.kind.clone());
        self.quiet();
        self.sift();
        if self.offers.is_empty() {
            self.type_ = None;
            self.sift();
        }
        let same = |offer: &Offer| Some(&offer.kind) == kind.as_ref();
        self.offers.iter().position(same).unwrap_or(0)
    }

    pub fn offers(&self) -> &[Offer] {
        &self.offers
    }

    /// What was last said, if anything.
    pub fn said(&self) -> &str {
        &self.said
    }

    /// Why there is nothing on the list, if that is so.
    pub fn nothing(&self) -> Option<&'static str> {
        let screen = self.screen.filter(|_| self.offers.is_empty())?;
        Some(match screen {
            Screen::Buy(_) => "WIP: NOTHING FOR SALE YET",
            Screen::Market(trade) if self.type_.is_none() => self.stall.nothing(trade),
            _ if self.type_.is_some() => "NOTHING LEFT OF THAT",
            _ => "NOTHING HERE THAT I TAKE",
        })
    }

    /// Which row is chosen now. Going elsewhere takes back the first of two choices.
    pub fn at(&mut self, row: usize) {
        if self.at != row {
            self.at = row;
            self.stall.typed_enough();
            self.quiet();
        }
    }

    /// What it takes until a trader deals with the player, or else how many things they have for the guns
    /// that the player wears.
    pub fn help(&mut self, trader: usize, locker: &Locker) -> &[String] {
        if !self.help.iter().any(|(one, _)| *one == trader) {
            let who = traders::all().get(trader);
            let closed = who.filter(|who| who.charisma > locker.charisma);
            let closed = closed.map(|who| format!("Deals with you at charisma {}", who.charisma));
            let sold: Vec<Item> = who.map_or_else(Vec::new, |who| {
                let sells = who.sells.iter();
                let sold = sells.filter(|kind| may(Wants::Buy, kind, who, locker).is_ok());
                sold.map(|kind| locker.catalogue.new_item(kind)).collect()
            });
            let lines = worn(locker).into_iter().filter_map(|(gun, name)| {
                let goes = |item: &&Item| fits::goes_on(locker, item, gun);
                let count = sold.iter().filter(goes).count();
                (count > 0).then(|| format!("{count} of these things go on your {name}"))
            });
            self.help
                .push((trader, closed.into_iter().chain(lines).collect()));
        }
        let found = self.help.iter().find(|(one, _)| *one == trader);
        found.map_or(&[], |(_, lines)| lines)
    }

    /// Buy or sell what is on a row, or sell all that is the same.
    pub fn choose(&mut self, row: usize, all: bool, locker: &mut Locker) -> Option<Heard> {
        let screen = self.screen?;
        if let Screen::Market(trade) = screen {
            return self.bid(trade, row, locker);
        }
        let (trader, buys) = dealing(screen)?;
        let offer = self.offers.get(row)?.clone();
        let all = all && !buys && offer.many > 1;
        self.at = row;
        if let Some(takes) = offer.closed {
            return Some(self.refuse(&Why::Charisma(takes).says()));
        }
        let has_slid = self.slid.take() == Some(row);
        let asked = Asked { row, all };
        let asks = has_slid || (offer.asks_twice && self.asked != Some(asked));
        if !buys && asks {
            self.asked = Some(asked);
            self.said = match all {
                true => format!("AGAIN TO SELL ALL {}", offer.many),
                false => "AGAIN TO SELL IT".into(),
            };
            return None;
        }
        self.asked = None;
        let mut sold = 0;
        let done = match offer.id {
            None => {
                let deal = Deal::Buy {
                    trader: trader.id.into(),
                    kind: offer.kind.clone(),
                    price: offer.price,
                };
                let done = trade::buy(locker, trader.id, &offer.kind, offer.price);
                done.map(|()| (offer.price, deal))
            }
            Some(id) => {
                let ids = match all {
                    true => offers::alike(id, locker),
                    false => vec![id],
                };
                sold = ids.len();
                let places = ids
                    .iter()
                    .filter_map(|id| At::of(locker.stash.get(*id)?.place));
                let price = offer.price.saturating_mul(sold as u32);
                let deal = Deal::Sell {
                    trader: trader.id.into(),
                    at: places.collect(),
                    price,
                };
                trade::sell(locker, trader.id, &ids, price).map(|()| (price, deal))
            }
        };
        let heard = match done {
            Ok((price, deal)) => {
                self.dealt = Some(deal);
                let kind = offer.kind.as_str();
                let money = locker.money;
                if buys {
                    tracing::info!(event = events::THING_BOUGHT, kind, price, money);
                    self.said = format!("BOUGHT: {}", offer.name);
                } else {
                    tracing::info!(event = events::THING_SOLD, kind, sold, price, money);
                    self.said = match sold {
                        1 => format!("SOLD: {}", offer.name),
                        many => format!("SOLD {many}: {}", offer.name),
                    };
                }
                Heard::Deal
            }
            Err(why) => {
                self.said = why.says();
                Heard::Refusal
            }
        };
        self.list(screen, locker);
        let is_sold = !buys && heard == Heard::Deal;
        // The same row stays chosen, or else the last there is.
        self.at = row.min(self.offers.len().saturating_sub(1));
        let is_same =
            |o: &Offer| (&o.kind, &o.name, o.price) == (&offer.kind, &offer.name, offer.price);
        let has_more = self.offers.get(self.at).is_some_and(is_same);
        self.slid = (is_sold && !has_more).then_some(self.at);
        Some(heard)
    }
}

#[cfg(test)]
mod tests;
