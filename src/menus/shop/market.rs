//! Dealing with other players, on lists like those of the traders. Whether it is done is up to the
//! server: until it has answered, nothing changes here.

use backup_sim::stash::Id;

use super::offers::{self, Offer};
use super::{Asked, Counter, Heard};
use crate::menus::input::Typed;
use crate::menus::screens::{Screen, Trade};
use crate::menus::workbench::Need;
use crate::online::desk::News;
use crate::online::things::things;
use crate::storage::stash::Locker;
use crate::trade::Why;
use crate::trade::market::{Market, Stands, Wish, gets, may, may_offer};

const WAITS: &str = "ONE MOMENT";
pub const NOBODY: &str = "NO CARRIER";
pub const NO_RADIO: &str = "NO RADIO YET";

/// What is known of the market.
#[derive(Debug, Default)]
pub struct Stall {
    is_on_the_line: bool,
    /// What a radio takes, as long as the player has none.
    lacks: Option<Vec<Need>>,
    /// None until the server has said what there is.
    pub market: Option<Market>,
    /// What the player wants there, until somebody asks.
    wish: Option<Wish>,
    /// What is said when that is done, until there is an answer.
    waits: Option<String>,
    /// The price that is being typed.
    typed: Option<u32>,
}

impl Stall {
    fn listed(&self) -> Option<&Market> {
        self.market.as_ref().filter(|_| self.is_on_the_line)
    }

    /// Another row is chosen: what is typed next is another price.
    pub(super) fn typed_enough(&mut self) {
        self.typed = None;
    }

    pub(super) fn offers(&self, trade: Trade, locker: &Locker) -> Vec<Offer> {
        let Some(market) = self.listed() else {
            return Vec::new();
        };
        match trade {
            Trade::Buy | Trade::Sell if self.lacks.is_some() => Vec::new(),
            Trade::Buy => offers::on_sale(&market.offers, false, locker),
            Trade::Own => offers::on_sale(&market.own, true, locker),
            Trade::Sell => offers::to_offer(locker),
        }
    }

    /// Why nothing is listed.
    pub(super) fn nothing(&self, trade: Trade) -> &'static str {
        match (self.is_on_the_line, &self.market, trade) {
            (.., Trade::Buy | Trade::Sell) if self.lacks.is_some() => NO_RADIO,
            (false, ..) => NOBODY,
            (true, None, _) => WAITS,
            (_, _, Trade::Buy) => "NOTHING FOR SALE NOW",
            (_, _, Trade::Sell) => "NOTHING TO SELL",
            (_, _, Trade::Own) => "NOTHING ON SALE",
        }
    }

    /// How much others sell and the player does. None without a connection.
    pub fn counts(&self) -> Option<[usize; 2]> {
        let market = self.listed()?;
        let own = market.own.iter().filter(|one| one.stands != Stands::Sold);
        Some([market.offers.len(), own.count()])
    }

    pub fn is_on_the_line(&self) -> bool {
        self.is_on_the_line
    }

    /// What the radio takes that has to be made before anything is bought or sold there. None once it
    /// is.
    pub fn lacks(&self) -> Option<&[Need]> {
        self.lacks.as_deref()
    }
}

/// The thing of this id, as it is sent.
fn wish_to_offer(id: Id, price: u32, locker: &Locker) -> Result<Wish, Why> {
    let packed = locker.stash.get(id).ok_or(Why::NotForSale)?;
    let place = packed.place;
    let thing = things(locker, |one| one == place).pop();
    let thing = thing.ok_or(Why::NotForSale)?;
    may_offer(&thing, price)?;
    Ok(Wish::Offer { thing, price })
}

impl Counter {
    pub fn stall(&self) -> &Stall {
        &self.stall
    }

    /// Whether there is anybody to deal with now, and what the radio for that takes if there is none.
    pub fn connect(&mut self, is_on_the_line: bool, lacks: Option<Vec<Need>>, locker: &Locker) {
        let before = (self.stall.is_on_the_line, self.stall.lacks.is_some());
        self.stall.lacks = lacks;
        if before != (is_on_the_line, self.stall.lacks.is_some()) {
            self.stall.is_on_the_line = is_on_the_line;
            if matches!(self.screen, Some(Screen::Market(_))) {
                self.list_anew(locker);
            }
        }
    }

    /// What the player wants on the market since the last time.
    pub fn wished(&mut self) -> Option<Wish> {
        self.stall.wish.take()
    }

    /// The server has said something of the market.
    pub fn hear(&mut self, news: News, locker: &Locker) -> Option<Heard> {
        self.stall.market = Some(news.market);
        let is_here = matches!(self.screen, Some(Screen::Market(_)));
        let said = std::mem::take(&mut self.said);
        if is_here {
            self.list_anew(locker);
        }
        let Some(came) = news.came else {
            self.said = said;
            return None;
        };
        let done = self.stall.waits.take().unwrap_or_default();
        if !is_here {
            return None;
        }
        self.said = match came {
            Ok(()) => done,
            Err(why) => why.says(),
        };
        Some(match came {
            Ok(()) => Heard::Deal,
            Err(_) => Heard::Refusal,
        })
    }

    /// Digits are the price of what is about to be offered.
    pub fn type_price(&mut self, typed: &Typed) {
        let is_selling = self.screen == Some(Screen::Market(Trade::Sell));
        let Some(offer) = self.offers.get_mut(self.at).filter(|_| is_selling) else {
            return;
        };
        let mut price = self.stall.typed;
        for digit in typed.letters.iter().filter_map(|one| one.to_digit(10)) {
            let longer = price.unwrap_or(0) * 10 + digit;
            if longer <= crate::trade::market::MOST_PRICE {
                price = Some(longer);
            }
        }
        if typed.erase {
            price = Some(price.unwrap_or(offer.price) / 10);
        }
        if price != self.stall.typed {
            self.stall.typed = price;
            offer.set_price(price.unwrap_or(0));
            self.quiet();
        }
    }

    /// More is asked for what is about to be offered, or less, by a step that goes with the price.
    pub fn ask_more(&mut self, steps: i8) {
        let is_selling = self.screen == Some(Screen::Market(Trade::Sell));
        let Some(offer) = self.offers.get_mut(self.at).filter(|_| is_selling) else {
            return;
        };
        let step = match offer.price {
            0..20 => 1,
            20..100 => 5,
            100..500 => 10,
            500..2000 => 50,
            _ => 100,
        };
        // To the next that is a whole number of steps.
        let price = match steps.signum() {
            1 => (offer.price / step + 1) * step,
            -1 => offer.price.saturating_sub(1) / step * step,
            _ => return,
        };
        offer.set_price(price.clamp(1, crate::trade::market::MOST_PRICE));
        // What is typed after that is another price.
        self.stall.typed_enough();
        self.quiet();
    }

    /// Ask for what is on a row.
    pub(super) fn bid(&mut self, trade: Trade, row: usize, locker: &Locker) -> Option<Heard> {
        let offer = self.offers.get(row)?.clone();
        self.at = row;
        if self.stall.waits.is_some() {
            return Some(self.refuse(WAITS));
        }
        let asked = Asked { row, all: false };
        if trade == Trade::Sell && offer.asks_twice && self.asked != Some(asked) {
            self.asked = Some(asked);
            self.said = format!("AGAIN TO OFFER IT FOR {}", offer.price);
            return None;
        }
        self.asked = None;
        let (Offer { price, name, .. }, on) = (&offer, offer.on_market);
        let wish = match (trade, offer.id, on) {
            (Trade::Sell, Some(id), _) => wish_to_offer(id, *price, locker),
            (_, _, Some((_, Stands::Sold))) => Err(Why::Gone),
            (Trade::Buy, _, _) if *price > locker.money => Err(Why::NotEnough),
            (Trade::Buy, _, Some((offer, _))) => Ok(Wish::Buy {
                offer,
                price: *price,
            }),
            (Trade::Own, _, Some((offer, _))) => Ok(Wish::TakeBack { offer }),
            _ => Err(Why::NotForSale),
        };
        let may = |wish: Wish| may(&wish, &locker.made).map(|()| wish);
        match wish.and_then(may) {
            Ok(wish) => {
                self.stall.waits = Some(match trade {
                    Trade::Buy => format!("BOUGHT: {name}"),
                    Trade::Sell => format!("ON SALE: {name}"),
                    Trade::Own => format!("BACK: {name}"),
                });
                self.stall.wish = Some(wish);
                self.said = WAITS.into();
                None
            }
            Err(why) => Some(self.refuse(&why.says())),
        }
    }
}

/// What a seller gets, to be written beside the thing.
pub(super) fn you_get(price: u32) -> (&'static str, String) {
    ("You get", gets(price).to_string())
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;
    use crate::trade::market::Listed;

    #[test]
    fn a_price_goes_up_and_down_by_steps() {
        let locker = Locker::with_everything().unwrap();
        let mut counter = Counter::default();
        counter.look(Screen::Market(Trade::Sell), &locker);
        counter.connect(true, None, &locker);
        let market = Market::default();
        counter.hear(News { came: None, market }, &locker);
        counter.offers[0].set_price(19);
        let mut goes = |steps| {
            counter.ask_more(steps);
            counter.offers()[0].price
        };
        let up = [1, 1, 1].map(&mut goes);
        assert_eq!(up, [20, 25, 30]);
        let down = [-1, -1, -1, -1].map(&mut goes);
        assert_eq!(down, [25, 20, 15, 14]);
        counter.offers[0].set_price(1);
        counter.ask_more(-1);
        assert_eq!(counter.offers()[0].price, 1);
        counter.offers[0].set_price(99_999);
        counter.ask_more(1);
        assert_eq!(counter.offers()[0].price, 99_999);
    }

    #[test]
    fn without_a_radio_there_is_only_what_is_ones_own() {
        let mut locker = Locker::with_everything().unwrap();
        let mut counter = Counter::default();
        let radio = || Some(Vec::new());
        counter.connect(true, radio(), &locker);
        let listed = Listed {
            id: Uuid::new_v4(),
            thing: things(&locker, |_| true).remove(0),
            price: 5,
            stands: Stands::Open,
        };
        let market = Market {
            offers: vec![listed.clone()],
            own: vec![listed.clone()],
        };
        counter.hear(News { came: None, market }, &locker);
        for trade in [Trade::Buy, Trade::Sell] {
            counter.look(Screen::Market(trade), &locker);
            assert_eq!(counter.nothing(), Some(NO_RADIO));
        }
        counter.look(Screen::Market(Trade::Own), &locker);
        assert_eq!(counter.choose(0, false, &mut locker), None);
        let offer = listed.id;
        assert_eq!(counter.wished(), Some(Wish::TakeBack { offer }));

        // Once it is made all of it is there.
        counter.look(Screen::Market(Trade::Buy), &locker);
        counter.connect(true, None, &locker);
        assert_eq!(counter.offers().len(), 1);
    }

    #[test]
    fn a_thing_is_offered_for_the_price_that_is_typed() {
        let mut locker = Locker::with_everything().unwrap();
        locker.made.insert("core:radio".into());
        let mut counter = Counter::default();
        counter.look(Screen::Market(Trade::Sell), &locker);
        assert_eq!(counter.nothing(), Some(NOBODY));
        counter.connect(true, None, &locker);
        assert_eq!(counter.nothing(), Some(WAITS));
        let news = |came, market| News { came, market };
        counter.hear(news(None, Market::default()), &locker);
        let mut offers = counter.offers().iter();
        let row = offers.position(|offer| !offer.asks_twice).unwrap();
        counter.at(row);
        counter.type_price(&Typed {
            letters: "a12x0".chars().collect(),
            ..Typed::default()
        });
        counter.type_price(&Typed {
            erase: true,
            ..Typed::default()
        });
        assert_eq!(counter.choose(row, false, &mut locker), None);
        let Some(Wish::Offer { thing, price }) = counter.wished() else {
            panic!("nothing is offered: {}", counter.said());
        };
        assert_eq!(price, 12);
        assert_eq!(
            counter.choose(row, false, &mut locker),
            Some(Heard::Refusal),
            "one after the other"
        );

        let listed = Listed {
            id: Uuid::new_v4(),
            thing,
            price,
            stands: Stands::Open,
        };
        let market = Market {
            offers: vec![listed.clone()],
            own: vec![listed.clone()],
        };
        let heard = counter.hear(news(Some(Ok(())), market), &locker);
        assert_eq!(heard, Some(Heard::Deal));
        assert!(counter.said().starts_with("ON SALE"));
        assert_eq!(counter.stall().counts(), Some([1, 1]));

        let offer = listed.id;
        for (trade, wish) in [
            (Trade::Own, Wish::TakeBack { offer }),
            (Trade::Buy, Wish::Buy { offer, price }),
        ] {
            locker.money = price;
            counter.look(Screen::Market(trade), &locker);
            assert_eq!(counter.choose(0, false, &mut locker), None);
            assert_eq!(counter.wished(), Some(wish));
            let market = counter.stall().market.clone().unwrap();
            counter.hear(news(Some(Err(Why::Gone)), market), &locker);
            assert_eq!(counter.said(), Why::Gone.says());
        }
        locker.money = 0;
        assert_eq!(
            counter.choose(0, false, &mut locker),
            Some(Heard::Refusal),
            "without money"
        );
        counter.connect(false, None, &locker);
        assert_eq!(counter.nothing(), Some(NOBODY));
    }
}
