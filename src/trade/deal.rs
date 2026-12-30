use backup_sim::character::{Character, Stat};
use backup_sim::stash::{Id, Size, Stash, asked, paid};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{Moved, Wants, Why, may, moved};
use crate::content::placeholders::STASH_SIZE;
use crate::content::traders::{self, Trader};
use crate::content::{placeholders, recipes};
use crate::online::things::{At, Thing, of_stash, stash, things};
use crate::storage::stash::Locker;

/// Something that is done at home.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Deal {
    /// A new one, for what the player was told that it costs.
    Buy {
        trader: String,
        kind: String,
        price: u32,
    },
    /// What lies in these places, for so much in all.
    Sell {
        trader: String,
        at: Vec<At>,
        price: u32,
    },
    Make {
        recipe: String,
    },
    /// A point, by the number of the attribute in `Stat::ALL`.
    Spend {
        stat: u8,
    },
    /// The free kit.
    Help,
    /// New things that go right onto a gun, for what the player was told that each costs: all of them
    /// or none. How the gun is then is in the things after it.
    Build {
        buys: Vec<Bought>,
    },
    /// Move things, fit them, and load and unload them.
    Arrange,
    /// The same, and get rid of some.
    ThrowAway,
}

/// Something that is bought together with others.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bought {
    pub trader: String,
    pub kind: String,
    pub price: u32,
}

/// No gun takes as many as this at once.
pub const MOST_BOUGHT: usize = 32;

/// It is asked for that this is done.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ask {
    /// Its own, so that it is done only once however often it is asked for.
    pub id: Uuid,
    /// The mark of everything that there was before, see `Data::mark`.
    pub on: u64,
    pub deal: Deal,
    /// How all things lie after it.
    pub things: Vec<Thing>,
}

fn named(trader: &str) -> Result<&'static Trader, Why> {
    let mut all = traders::all().iter();
    all.find(|one| one.id == trader).ok_or(Why::NotForSale)
}

/// What a trader asks for a new thing with what it comes with, if it can be bought from them now.
pub fn price_of(kind: &str, trader: &Trader, locker: &Locker) -> Result<u32, Why> {
    may(Wants::Buy, kind, trader, locker)?;
    let with = placeholders::comes_with(kind).map_err(|_| Why::NotForSale)?;
    let value = locker.catalogue.value_new(kind, with.into_values());
    Ok(asked(value, trader.asks))
}

/// Where it can be bought now for the least, if anywhere.
pub fn cheapest(kind: &str, locker: &Locker) -> Option<Bought> {
    let all = traders::all().iter();
    let all = all.filter_map(|trader| Some((price_of(kind, trader, locker).ok()?, trader)));
    let (price, trader) = all.min_by_key(|(price, _)| *price)?;
    Some(Bought {
        trader: trader.id.into(),
        kind: kind.into(),
        price,
    })
}

/// What the cheapest gun costs that they can buy now, with what it comes with.
pub fn cheapest_gun(locker: &Locker) -> Option<u32> {
    let sold = traders::all().iter().flat_map(|trader| {
        let guns = trader
            .sells
            .iter()
            .filter(|kind| placeholders::is_gun(kind));
        guns.filter_map(|kind| price_of(kind, trader, locker).ok())
    });
    sold.min()
}

/// Pay for all of these. Returns them as they are when they are new, or nothing is paid.
fn pay(locker: &mut Locker, buys: &[Bought]) -> Result<Vec<Thing>, Why> {
    if buys.is_empty() || buys.len() > MOST_BOUGHT {
        return Err(Why::Impossible);
    }
    // They need no room at home, as they go right onto a gun.
    let mut new = Stash::new(Size::new(STASH_SIZE.wide, u8::MAX));
    let mut money = locker.money;
    for bought in buys {
        let trader = named(&bought.trader)?;
        if price_of(&bought.kind, trader, locker)? != bought.price {
            return Err(Why::Price);
        }
        let with = placeholders::comes_with(&bought.kind).map_err(|_| Why::NotForSale)?;
        let with: Vec<_> = with.iter().map(|(at, kind)| (at.as_str(), *kind)).collect();
        let catalogue = &locker.catalogue;
        new.buy(&mut money, &bought.kind, &with, trader.asks, catalogue)?;
    }
    locker.money = money;
    Ok(of_stash(&new, &locker.catalogue, |_| true))
}

/// Buy a thing from a trader for this price, or nothing at all.
pub fn buy(locker: &mut Locker, trader: &str, kind: &str, price: u32) -> Result<(), Why> {
    let trader = named(trader)?;
    if price_of(kind, trader, locker)? != price {
        return Err(Why::Price);
    }
    locker.buy(kind, trader.asks)?;
    Ok(())
}

/// Sell all of these to a trader for this price, or none.
pub fn sell(locker: &mut Locker, trader: &str, ids: &[Id], price: u32) -> Result<(), Why> {
    let trader = named(trader)?;
    let (stash, catalogue) = (&locker.stash, &locker.catalogue);
    if ids.is_empty() {
        return Err(Why::NotForSale);
    }
    for id in ids {
        let kind = &stash.get(*id).ok_or(Why::NotForSale)?.item.kind;
        may(Wants::Sell, kind, trader, locker)?;
    }
    let all = ids
        .iter()
        .map(|id| paid(stash.value(*id, catalogue), trader.pays));
    if all.fold(0, u32::saturating_add) != price {
        return Err(Why::Price);
    }
    locker.sell(ids, trader.pays)?;
    Ok(())
}

impl Deal {
    /// What was done if things lie like this `now`, and lay like that `before`.
    pub fn of_moving(before: &[Thing], now: &[Thing]) -> Self {
        match moved(before, now) {
            Moved::Fewer => Self::ThrowAway,
            // More is refused as whatever it is called.
            Moved::Same | Moved::More => Self::Arrange,
        }
    }

    /// Everything about it but where things lie then.
    /// Returns what is new and has no place yet.
    fn carry_out(&self, locker: &mut Locker, character: &mut Character) -> Result<Vec<Thing>, Why> {
        let done = match self {
            Self::Build { buys } => {
                if !recipes::has_gunbench(&locker.made) {
                    return Err(Why::Unmade);
                }
                return pay(locker, buys);
            }
            Self::Buy {
                trader,
                kind,
                price,
            } => buy(locker, trader, kind, *price),
            Self::Sell { trader, at, price } => {
                let there = |at: &At| {
                    let place = at.place()?;
                    let mut things = locker.stash.things();
                    let found = things.find(|(_, packed)| packed.place == place);
                    found.map(|(id, _)| id)
                };
                let ids: Option<Vec<Id>> = at.iter().map(there).collect();
                sell(locker, trader, &ids.ok_or(Why::NotForSale)?, *price)
            }
            Self::Make { recipe } => {
                let entry = recipes::named(recipe).ok_or(Why::Unmade)?;
                let level = character.stats().crafts();
                let made = locker.make(&entry.recipe, level);
                made.map_err(|_| Why::Unmade)
            }
            Self::Spend { stat } => {
                let stat = Stat::ALL.get(usize::from(*stat)).ok_or(Why::NoPoint)?;
                character.spend(*stat).then_some(()).ok_or(Why::NoPoint)
            }
            Self::Help => match locker.help_out() {
                Ok(true) => Ok(()),
                _ => Err(Why::NoHelp),
            },
            Self::Arrange | Self::ThrowAway => Ok(()),
        };
        done.map(|()| Vec::new())
    }

    /// Do it with what somebody has, and have things lie like this `after` it. If it is refused,
    /// `locker` and `character` are of no use any more.
    pub fn settle(
        &self,
        after: &[Thing],
        locker: &mut Locker,
        character: &mut Character,
    ) -> Result<(), Why> {
        locker.charisma = character.stats().charms();
        let new = self.carry_out(locker, character)?;
        let mut had = things(locker, |_| true);
        had.extend(new);
        let is_fine = match moved(&had, after) {
            Moved::Same => true,
            Moved::Fewer => *self == Self::ThrowAway,
            Moved::More => false,
        };
        let stash = stash(after, &locker.made, &locker.catalogue);
        locker.stash = stash.ok().filter(|_| is_fine).ok_or(Why::Impossible)?;
        Ok(())
    }
}
