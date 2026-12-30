use backup_sim::stash::Denied;
use serde::{Deserialize, Serialize};

use super::market::OFFERS;
use crate::content::traders::MONEY;

/// Why something is not done.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Why {
    /// It costs more than there is.
    NotEnough,
    NoRoom,
    /// Nobody sells it, or nobody takes it, or it does not lie there.
    NotForSale,
    /// There are still things in it.
    NotEmpty,
    /// It costs something else, or that is paid for it.
    Price,
    /// It cannot be made now.
    Unmade,
    /// There is no point to spend.
    NoPoint,
    /// There is no free kit for whoever has a gun or money.
    NoHelp,
    /// Things cannot have come to lie like that.
    Impossible,
    /// What it begins with is not what there is: somebody else has changed that.
    Elsewhere,
    /// The trader only does that with somebody who has as much charisma as this.
    Charisma(u8),
    /// They are in a raid.
    InRaid,
    /// Somebody else was quicker, or it is not on the market any more.
    Gone,
    /// They have as much on sale as one can have.
    TooMany,
}

impl From<Denied> for Why {
    fn from(why: Denied) -> Self {
        match why {
            Denied::NotEnough => Self::NotEnough,
            Denied::NoRoom => Self::NoRoom,
            Denied::Unknown => Self::NotForSale,
            Denied::NotEmpty => Self::NotEmpty,
        }
    }
}

impl Why {
    /// What a trader says of it.
    pub fn says(self) -> String {
        match self {
            Self::NotEnough => format!("NOT ENOUGH {MONEY}"),
            Self::NoRoom => "NO ROOM IN THE STASH".into(),
            Self::NotForSale => "NOT FOR SALE".into(),
            Self::NotEmpty => "EMPTY IT FIRST".into(),
            Self::Price => "THE PRICE HAS CHANGED".into(),
            Self::Gone => "NOT THERE ANY MORE".into(),
            Self::TooMany => format!("NOT MORE THAN {OFFERS} OFFERS"),
            Self::Charisma(takes) => format!("TAKES CHARISMA {takes}"),
            Self::InRaid => "NOT IN A RAID".into(),
            _ => "NOT NOW".into(),
        }
    }

    /// What is said where something had been done already, and had to be taken back.
    pub fn taken_back(self) -> &'static str {
        match self {
            Self::Elsewhere => "Your things were changed in another game. This is what you have",
            Self::InRaid => "You are in a raid in another game, so nothing was changed",
            Self::NotEnough => "Taken back: there was not enough money",
            Self::NoRoom => "Taken back: there was no room for it",
            Self::NotEmpty => "Taken back: there were still things in it",
            Self::Price => "Taken back: the price is another one. Is the game up to date?",
            Self::Charisma(_) => "Taken back: it takes more charisma",
            _ => "Taken back: the server says that this cannot be done",
        }
    }
}
