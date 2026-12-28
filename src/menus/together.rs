//! How a party goes into a raid from the menu, and what the player has after it. All of it happens by
//! itself: the server says when, and this answers.

use std::path::PathBuf;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::logging::events;
use crate::online::live::{Begins, Join};
use crate::online::messages::Data;
use crate::online::people::{Known, People, Raids, Went, Wish};
use crate::storage::file;
use crate::storage::stash::Locker;

/// The file that says that somebody was in such a raid. What they have after it, only the server knows.
const FILE: &str = "away.json";
/// Seconds until something is asked again.
const AGAIN: f32 = 3.0;

const REFUSED: &str = "The server knows of other things than you have here";

#[derive(Serialize, Deserialize)]
struct Away {
    raid: Uuid,
}

/// What the menu is to do now.
pub enum Next {
    Nothing,
    /// A raid begins, or goes on without the player.
    Go(Arc<Begins>),
    /// This is what they have now.
    Home(Arc<Data>),
    /// They cannot go, and are told why.
    Stay(&'static str),
}

#[derive(Default)]
pub struct Together {
    /// Where it is written that they were in a raid.
    path: Option<PathBuf>,
    /// They were in one, and have not heard yet what they have after it.
    is_away: bool,
    /// The raid that they were to come to, and since when.
    joins: Option<Uuid>,
    went: Option<Went>,
    /// How often the server had said what they have before it was asked.
    asked: Option<u32>,
    again: f32,
}

impl Together {
    pub fn new(locker: &Locker) -> Self {
        let path = locker.beside(FILE);
        let is_away = path.as_ref().is_some_and(|path| path.exists());
        Self {
            path,
            is_away,
            ..Self::default()
        }
    }

    /// From now on, what is here counts for nothing.
    pub fn sets_out(&mut self, raid: Uuid) {
        self.asked = None;
        if std::mem::replace(&mut self.is_away, true) {
            return;
        }
        if let Some(path) = &self.path {
            if let Err(error) = file::write(path, &Away { raid }) {
                file::failed(&error);
            }
        }
    }

    /// What the server said has been taken over.
    pub fn is_home(&mut self) {
        self.is_away = false;
        if let Some(path) = &self.path {
            if let Err(error) = std::fs::remove_file(path) {
                file::failed(&error.into());
            }
        }
    }

    /// Whether they are about to go, or have come back and wait for their things. Nothing is to be
    /// done with those meanwhile.
    pub fn is_busy(&self) -> bool {
        self.is_away || self.went.is_some() || self.joins.is_some()
    }

    /// What the lounge says of it.
    pub fn says(&self) -> Option<&'static str> {
        if self.joins.is_some() {
            return Some("Everybody is ready: here we go");
        }
        self.is_away.then_some("Waiting to hear what came home")
    }

    /// Call every frame. `join` is what the player goes with.
    pub fn update(&mut self, people: &People, join: impl FnOnce() -> Join, delta: f32) -> Next {
        self.again -= delta;
        let known = people.known();
        if !known.is_up {
            return Next::Nothing;
        }
        if let (Some(raid), true) = (known.leaves, self.again <= 0.0) {
            // It has not come of it yet.
            self.again = AGAIN;
            people.leave(raid);
        }
        match &known.raid {
            Raids::Unknown => Next::Nothing,
            Raids::In(begins) => {
                (self.joins, self.went) = (None, None);
                self.sets_out(begins.raid);
                Next::Go(Arc::clone(begins))
            }
            Raids::Nowhere => self.at_home(people, &known, join),
        }
    }

    fn at_home(&mut self, people: &People, known: &Known, join: impl FnOnce() -> Join) -> Next {
        let party = known.state.as_ref().and_then(|state| state.party.as_ref());
        let called = party.and_then(|party| party.raid);
        if self.joins.is_some() && self.joins != called {
            // It begins in a moment, or was called off. Either way the server knows what they have.
            self.joins = None;
            self.went = None;
            self.again = AGAIN;
        }
        if self.is_away && self.joins.is_none() {
            return self.come_home(people, known);
        }
        let Some(raid) = called else {
            return Next::Nothing;
        };
        if self.joins != Some(raid) {
            (self.joins, self.went) = (Some(raid), None);
            people.join(raid, join());
            return Next::Nothing;
        }
        if self.went.is_some_and(|went| went != Went::Later) {
            return Next::Nothing;
        }
        let went = known.went.filter(|(which, _)| *which == raid);
        let Some((_, went)) = went else {
            return Next::Nothing;
        };
        match went {
            Went::In => {
                self.sets_out(raid);
                self.went = Some(went);
            }
            Went::Over => self.went = Some(went),
            Went::Refused => {
                self.went = Some(went);
                people.wish(Wish::Ready(false));
                return Next::Stay(REFUSED);
            }
            Went::Later if self.again <= 0.0 => {
                self.again = AGAIN;
                self.went = Some(went);
                people.join(raid, join());
            }
            Went::Later => {}
        }
        Next::Nothing
    }

    fn come_home(&mut self, people: &People, known: &Known) -> Next {
        let count = known.home.as_ref().map_or(0, |(count, _)| *count);
        if let (Some(before), Some((_, home))) = (self.asked, &known.home) {
            if count > before {
                self.asked = None;
                tracing::info!(event = events::CAME_HOME);
                return Next::Home(Arc::clone(home));
            }
        }
        if self.again <= 0.0 {
            self.again = AGAIN;
            self.asked = Some(count);
            people.ask_home();
        }
        Next::Nothing
    }
}
