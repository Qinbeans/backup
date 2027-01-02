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
/// The same for joining a raid that all the others wait for.
const SOON: f32 = 1.0;
/// Seconds that a raid may take to begin once all have come to it. The server makes the map first.
const MADE_WITHIN: f32 = 60.0;

const REFUSED: &str = "The server knows of other things than you have here";
const NOT_MADE: &str = "The raid did not begin. Say again that you are ready";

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

/// A raid with others that has not begun yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Gathers<'a> {
    pub raid: Uuid,
    pub map: &'a str,
    pub says: &'static str,
}

#[derive(Default)]
pub struct Together {
    /// Where it is written that they were in a raid.
    path: Option<PathBuf>,
    /// They were in one, and have not heard yet what they have after it.
    is_away: bool,
    /// The raid that they are to come to.
    joins: Option<Uuid>,
    went: Option<Went>,
    /// Where that one goes.
    map: String,
    /// All have come to this one, and it is being made. For how long that may go on yet.
    begins: Option<(Uuid, f32)>,
    /// One that they did not want to come to after all.
    left: Option<Uuid>,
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
        self.is_away || self.went.is_some() || self.joins.is_some() || self.begins.is_some()
    }

    /// What the lounge says of it.
    pub fn says(&self) -> Option<&'static str> {
        self.is_away.then_some("Waiting to hear what came home")
    }

    /// The raid that is about to begin, where it goes, and what is waited for. From when everybody
    /// is ready until it is there, nothing else is to be seen, or it looks as if nothing happened.
    pub fn gathers(&self) -> Option<Gathers<'_>> {
        let (raid, says) = match (self.joins, self.went, self.begins) {
            (.., Some((raid, _))) => (raid, "The map is being made"),
            (_, Some(Went::Refused | Went::Over), _) => return None,
            (Some(raid), Some(Went::Later), _) => (raid, "Your last raid is still being checked"),
            (Some(raid), ..) => (raid, "Everybody is ready"),
            (None, ..) => return None,
        };
        let map = &self.map;
        Some(Gathers { raid, map, says })
    }

    /// They stay here, whatever becomes of that raid.
    pub fn stays(&mut self, raid: Uuid) {
        (self.joins, self.went, self.begins) = (None, None, None);
        self.left = Some(raid);
        self.again = 0.0;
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
                (self.joins, self.went, self.begins) = (None, None, None);
                self.sets_out(begins.raid);
                Next::Go(Arc::clone(begins))
            }
            Raids::Nowhere => self.at_home(people, &known, join, delta),
        }
    }

    fn at_home(
        &mut self,
        people: &People,
        known: &Known,
        join: impl FnOnce() -> Join,
        delta: f32,
    ) -> Next {
        let party = known.state.as_ref().and_then(|state| state.party.as_ref());
        let called = party.and_then(|party| party.raid);
        if self.left.is_some() && self.left != called {
            self.left = None;
        }
        let called = called.filter(|raid| Some(*raid) != self.left);
        if let Some(raid) = self.joins.filter(|raid| Some(*raid) != called) {
            // All have come, or it was called off. Either way the server knows what they have.
            let is_made = called.is_none() && self.has_begun(known, raid);
            self.begins = is_made.then_some((raid, MADE_WITHIN));
            (self.joins, self.went) = (None, None);
            self.again = AGAIN;
        }
        if let Some((_, left)) = &mut self.begins {
            *left -= delta;
            if *left > 0.0 && called.is_none() {
                return Next::Nothing;
            }
            self.begins = None;
            if called.is_none() {
                return Next::Stay(NOT_MADE);
            }
        }
        if self.is_away && self.joins.is_none() {
            return self.come_home(people, known);
        }
        let Some(raid) = called else {
            return Next::Nothing;
        };
        if self.joins != Some(raid) {
            (self.joins, self.went) = (Some(raid), None);
            self.map = party.map(|party| party.map.clone()).unwrap_or_default();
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
                self.again = SOON;
                self.went = Some(went);
                people.join(raid, join());
            }
            Went::Later => {}
        }
        Next::Nothing
    }

    /// Whether a raid that is not called any more is being made, and not called off. Once it is,
    /// nobody counts as ready for the next one. Otherwise only those do not who did not come, or
    /// it goes somewhere else.
    fn has_begun(&self, known: &Known, raid: Uuid) -> bool {
        let last = known.went.filter(|(which, _)| *which == raid);
        let went = self.went.or(last.map(|(_, went)| went));
        // Whoever comes last hears nothing until it is there.
        if !matches!(went, None | Some(Went::In)) {
            return false;
        }
        let party = known.state.as_ref().and_then(|state| state.party.as_ref());
        party.is_some_and(|party| {
            party.map == self.map
                && party.members.len() > 1
                && party.members.iter().all(|member| !member.is_ready)
        })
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::online::people::{Member, Party, State};

    const RAID: Uuid = Uuid::from_u128(7);

    fn known(map: &str, ready: [bool; 2], went: Option<Went>) -> Known {
        let member = |is_ready| Member {
            name: "somebody".into(),
            is_here: true,
            is_ready,
        };
        let party = Party {
            members: ready.map(member).into(),
            most: 4,
            map: map.into(),
            raid: None,
        };
        Known {
            state: Some(Arc::new(State {
                party: Some(party),
                ..State::default()
            })),
            went: went.map(|went| (RAID, went)),
            ..Known::default()
        }
    }

    fn joining() -> Together {
        Together {
            joins: Some(RAID),
            map: "moor".into(),
            ..Together::default()
        }
    }

    #[test]
    fn a_raid_that_all_have_come_to_is_not_one_that_was_called_off() {
        let nobody = [false; 2];
        let is_made = |known| joining().has_begun(&known, RAID);
        assert!(is_made(known("moor", nobody, Some(Went::In))));
        // Whoever comes last has no answer yet.
        assert!(is_made(known("moor", nobody, None)));
        // It goes somewhere else, one is not ready after all, or they were not let in.
        assert!(!is_made(known("dam", nobody, Some(Went::In))));
        assert!(!is_made(known("moor", [true, false], Some(Went::In))));
        assert!(!is_made(known("moor", nobody, Some(Went::Later))));
        assert!(!is_made(Known::default()));
    }

    #[test]
    fn it_is_seen_from_the_call_until_they_stay_here() {
        let mut together = joining();
        let gathers = together.gathers().unwrap();
        assert_eq!((gathers.raid, gathers.map), (RAID, "moor"));
        assert!(together.is_busy());
        together.went = Some(Went::Refused);
        assert_eq!(together.gathers(), None);
        together = joining();
        together.stays(RAID);
        assert_eq!(together.gathers(), None);
        assert!(!together.is_busy());
        together.begins = Some((RAID, MADE_WITHIN));
        assert!(together.gathers().is_some());
    }
}
