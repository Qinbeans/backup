//! What a player and whoever runs the raid say to each other about things. In a raid alone, that is
//! the same game.
//!
//! Whoever plays sees at once what they do: it is done to what they see, and asked for. What there
//! really is comes back whenever it is not the same.

use std::collections::BTreeSet;

use backup_sim::stash::{Id, Size, Stash};
use backup_sim::utils::angle::Turn;
use backup_sim::utils::vec3::Vec3;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use super::deed::Deed;
use super::pile::Where;
use super::written::{self, There};
use crate::content::appearance::Appearance;
use crate::content::kit::Gun;

/// Longer than anything that a player asks for, in bytes.
pub const MOST_ASKED: usize = 512;
/// Longer than anything that they are told.
pub const MOST_ANSWERED: usize = 1 << 17;

/// What a player asks for. Each has a number, one more than the one before, and is done once
/// however often it comes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Ask {
    /// To go through something, or with none, through their own things, where others can be put down.
    Open(Option<Where>),
    /// To do this with their things and with what is open.
    Do(Deed),
    /// To use this, to get better.
    Use(Id),
    /// They are done with it. What they wear counts from then on.
    Close,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Answer {
    /// This is open, and everything that there is. Whatever was asked for before is done or refused.
    Laid(Box<Laid>),
    /// Everything up to the one with this number is done, and nothing is different from what the
    /// player sees.
    Done(u32),
    /// Nothing is open, after everything up to this number.
    Closed(u32),
    /// This was found in what is open.
    Found(Id),
    /// The player has another gun in one of the two places from now on, or none.
    Carries {
        place: u8,
        #[serde(with = "written::gun")]
        gun: Option<Gun>,
    },
    /// All others see this player like that from now on.
    Looks { who: u8, looks: Box<Appearance> },
    /// For all: somebody has looked into this container.
    Opened(u16),
    /// For all: these parts of a body can be seen, or are gone. It is told by its number among the
    /// enemies and how many had that before it.
    Bare {
        who: u8,
        before: u16,
        parts: Vec<(String, bool)>,
    },
    /// For all: this lies on the floor at a place now, and nothing else.
    Floor(Floor),
}

/// What somebody goes through, with what they have.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Laid {
    /// The number of the last thing asked for that is in it.
    pub done: u32,
    pub at: Where,
    /// What is written over it.
    pub title: String,
    /// How many tiles there are in front of the player.
    size: (u8, u8),
    things: Vec<There>,
    /// The number of the next thing that is new.
    next: Id,
    /// What has not been found yet. Nothing is said of what that is in a bag that nobody has looked
    /// through, nor that there is anything.
    pub unknown: Vec<Id>,
    /// Those bags, whether anything is in them or not.
    closed: Vec<Id>,
}

impl Laid {
    pub(super) fn new(
        done: u32,
        (at, title): (Where, &str),
        all: &Stash,
        room: Size,
        (unknown, coming): (&BTreeSet<Id>, Option<Id>),
    ) -> Self {
        // One that is just being found is told, as it is found right after.
        let is_told = |id: Id| {
            let under = all.under(id).map_or(id, |(under, _)| under);
            !unknown.contains(&under) || coming == Some(under) || all.closed_around(id).is_none()
        };
        let things = all.things().filter(|(id, _)| is_told(*id));
        Self {
            done,
            at,
            title: title.into(),
            size: (room.wide, room.high),
            things: things.map(|(id, p)| There::new(id, p)).collect(),
            next: all.next(),
            unknown: unknown.iter().copied().filter(|id| is_told(*id)).collect(),
            closed: all.closed().collect(),
        }
    }

    pub fn stash(&self) -> Stash {
        let (wide, high) = self.size;
        let things = self.things.iter().map(There::packed);
        let mut stash = Stash::restored(Size::new(wide, high), things, self.next);
        self.closed.iter().for_each(|bag| stash.close(*bag));
        stash
    }
}

/// A place where things were put down.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Floor {
    pub number: u16,
    /// Where it is, and in metres.
    pub at: [f32; 3],
    /// Where whoever put something down last stood, and which way they looked.
    pub feet: [f32; 3],
    pub facing: u16,
    pub things: Vec<There>,
}

impl Floor {
    pub fn at(&self) -> Vec3 {
        let [x, y, z] = self.at;
        Vec3::new(x, y, z)
    }

    pub fn feet(&self) -> Vec3 {
        let [x, y, z] = self.feet;
        Vec3::new(x, y, z)
    }

    /// All that lies there, in front of whoever looks.
    pub fn stash(&self) -> Stash {
        Stash::restored(Size::default(), self.things.iter().map(There::packed), 0)
    }

    pub fn facing(&self) -> Turn {
        Turn(self.facing)
    }
}

/// As bytes, to be sent.
pub fn write<T: Serialize>(it: &T) -> Vec<u8> {
    // There is nothing in them that cannot be written.
    serde_json::to_vec(it).unwrap_or_default()
}

/// None if it is no [`Ask`], or longer than any.
pub fn read_ask(bytes: &[u8]) -> Option<Ask> {
    read(bytes, MOST_ASKED)
}

pub fn read_answer(bytes: &[u8]) -> Option<Answer> {
    read(bytes, MOST_ANSWERED)
}

fn read<T: DeserializeOwned>(bytes: &[u8], most: usize) -> Option<T> {
    let bytes = Some(bytes).filter(|bytes| bytes.len() <= most)?;
    serde_json::from_slice(bytes).ok()
}
