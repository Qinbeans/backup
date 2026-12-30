//! The market: players sell to each other. What is offered has left the stash, and lies with
//! whoever keeps everybody's things until somebody buys it or its owner takes it back.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::Why;
use crate::content::{placeholders, recipes};
use crate::online::things::{At, Thing};

/// So long an offer can be bought. After that it waits for its owner.
pub const DAYS: u8 = 2;
/// The most that somebody has on sale at once.
pub const OFFERS: usize = 5;
/// So much of each sale, in percent, nobody gets.
pub const KEEPS: u32 = 5;
pub const MOST_PRICE: u32 = 99_999;
/// No more than this are listed, the cheapest first.
pub const LISTED: usize = 300;

/// What a player would like.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Wish {
    /// Only see what there is.
    Look,
    /// Sell this, which lies in the stash, for so much.
    Offer { thing: Thing, price: u32 },
    /// Buy it for what the player was told that it costs.
    Buy { offer: Uuid, price: u32 },
    /// Have it back.
    TakeBack { offer: Uuid },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bid {
    /// Its own, so that it is done only once however often it is asked for.
    pub id: Uuid,
    pub wish: Wish,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stands {
    Open,
    /// Nobody bought it in time.
    Over,
    Sold,
}

/// Something on the market.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Listed {
    pub id: Uuid,
    pub thing: Thing,
    pub price: u32,
    pub stands: Stands,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Market {
    /// What the others sell, the cheapest first.
    pub offers: Vec<Listed>,
    /// The player's own, with what was sold a short while ago.
    pub own: Vec<Listed>,
}

/// Whether somebody who has made these at the workbench may do that. Buying and selling take a radio.
/// Without one they still see what is theirs, are paid for what was sold, and can have it back.
pub fn may(wish: &Wish, made: &BTreeSet<String>) -> Result<(), Why> {
    let takes_a_radio = matches!(wish, Wish::Offer { .. } | Wish::Buy { .. });
    match takes_a_radio && !recipes::has_radio(made) {
        true => Err(Why::Unmade),
        false => Ok(()),
    }
}

/// What the seller gets of a price.
pub fn gets(price: u32) -> u32 {
    price - (u64::from(price) * u64::from(KEEPS)).div_ceil(100) as u32
}

/// Whether this can be sold to others for so much.
pub fn may_offer(thing: &Thing, price: u32) -> Result<(), Why> {
    if !matches!(thing.at, At::Stash { .. }) || placeholders::is_given_away(&thing.kind) {
        return Err(Why::NotForSale);
    }
    if !thing.holds.is_empty() {
        return Err(Why::NotEmpty);
    }
    match (1..=MOST_PRICE).contains(&price) {
        true => Ok(()),
        false => Err(Why::Price),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::online::things::things;
    use crate::storage::stash::Locker;

    #[test]
    fn a_part_of_each_sale_is_kept() {
        assert_eq!([0, 1, 100, 110].map(gets), [0, 0, 95, 104]);
        assert!(gets(MOST_PRICE) < MOST_PRICE);
    }

    #[test]
    fn without_a_radio_nobody_deals_and_nothing_is_lost() {
        let locker = Locker::with_everything().unwrap();
        let thing = things(&locker, |_| true).remove(0);
        let offer = Uuid::new_v4();
        let deals = [
            Wish::Offer { thing, price: 10 },
            Wish::Buy { offer, price: 10 },
        ];
        let others = [Wish::Look, Wish::TakeBack { offer }];
        let without = BTreeSet::from(["core:range".into(), "core:gunbench".into()]);
        let with = BTreeSet::from(["core:radio".into()]);
        for deal in &deals {
            assert_eq!(may(deal, &without), Err(Why::Unmade));
            assert_eq!(may(deal, &with), Ok(()));
        }
        for wish in &others {
            assert_eq!(may(wish, &without), Ok(()));
        }
    }
}
