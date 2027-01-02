//! The party in the lounge. Whoever is in one goes with it from there, just as from the messages:
//! there is one way into a raid.

mod watch;

pub use watch::Watch;

use crate::content::maps;
use crate::online::people::State;

/// Whom the player goes with, and where to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Goes {
    /// Its number.
    pub map: usize,
    /// None if the player leads, and so chooses the map.
    pub leader: Option<String>,
    pub is_ready: bool,
    lines: Vec<String>,
}

impl Goes {
    /// None while nobody else has come: such a party goes nowhere.
    pub fn with(state: &State) -> Option<Self> {
        let party = state.party.as_ref()?;
        if party.members.len() < 2 {
            return None;
        }
        let map = maps::all().iter().position(|map| map.id == party.map)?;
        let others = party.members.iter();
        let others = others.filter(|one| Some(&one.name) != state.name.as_ref());
        let lines = others.map(|one| {
            let how = match (one.is_here, one.is_ready) {
                (false, _) => "away",
                (true, true) => "ready",
                (true, false) => "not ready",
            };
            format!("With you: {}, {how}", one.name)
        });
        let mut lines: Vec<_> = lines.collect();
        let is_ready = state.is_ready();
        if is_ready {
            lines.push("You are ready. It begins when all are".into());
        }
        let leader = party.members.first().map(|first| first.name.clone());
        Some(Self {
            map,
            leader: leader.filter(|_| !state.leads()),
            is_ready,
            lines,
        })
    }

    /// What the lounge says of it.
    pub fn lines(&self) -> impl Iterator<Item = String> {
        self.lines.iter().cloned()
    }

    /// What the row is called that the raid begins with.
    pub fn row(goes: Option<&Self>) -> &'static str {
        match goes {
            Some(goes) if goes.is_ready => "Not ready",
            _ => "Ready",
        }
    }
}

/// What is to be done so that the lounge and the party are about the same map.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Agree {
    /// Show the lounge of this one.
    Show(usize),
    /// Tell the party that it goes to this one.
    Tell(usize),
}

/// The last that was seen of both.
#[derive(Default)]
pub struct Maps {
    party: Option<usize>,
    lounge: Option<usize>,
}

impl Maps {
    /// Call every frame. `lounge` is the map of the lounge, while it is open.
    pub fn agree(&mut self, goes: Option<&Goes>, lounge: Option<usize>) -> Option<Agree> {
        let before = std::mem::replace(&mut self.party, goes.map(|goes| goes.map));
        let shown = std::mem::replace(&mut self.lounge, lounge);
        let (goes, lounge) = (goes?, lounge?);
        if goes.map == lounge {
            return None;
        }
        // The party may also be told in the messages where it goes.
        let was_told = before.is_some_and(|before| before != goes.map);
        if goes.leader.is_some() || was_told {
            self.lounge = Some(goes.map);
            return Some(Agree::Show(goes.map));
        }
        // Once, as it takes a moment until the party has heard of it.
        let is_new = before.is_none() || shown != Some(lounge);
        is_new.then_some(Agree::Tell(lounge))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::online::people::{Member, Party};

    fn state(me: &str, map: usize, ready: [bool; 2]) -> State {
        let member = |name: &str, is_ready| Member {
            name: name.into(),
            is_here: true,
            is_ready,
        };
        State {
            name: Some(me.into()),
            party: Some(Party {
                members: vec![member("kestrel", ready[0]), member("ryker", ready[1])],
                most: 4,
                map: maps::all()[map].id.into(),
                raid: None,
            }),
            ..State::default()
        }
    }

    #[test]
    fn a_party_of_one_goes_nowhere() {
        let mut alone = state("kestrel", 0, [false; 2]);
        assert!(Goes::with(&alone).is_some());
        alone.party.as_mut().unwrap().members.pop();
        assert_eq!(Goes::with(&alone), None);
        assert_eq!(Goes::with(&State::default()), None);
    }

    #[test]
    fn the_lounge_says_who_is_ready() {
        let goes = Goes::with(&state("kestrel", 0, [false, true])).unwrap();
        assert_eq!(goes.leader, None);
        assert_eq!(goes.lines().collect::<Vec<_>>(), ["With you: ryker, ready"]);
        assert_eq!(Goes::row(Some(&goes)), "Ready");
        let goes = Goes::with(&state("ryker", 0, [false, true])).unwrap();
        assert_eq!(goes.leader.as_deref(), Some("kestrel"));
        assert_eq!(goes.lines().count(), 2);
        assert_eq!(Goes::row(Some(&goes)), "Not ready");
        assert_eq!(Goes::row(None), "Ready");
    }

    #[test]
    fn whoever_leads_chooses_the_map_by_going_to_its_lounge() {
        let at = |map| Goes::with(&state("kestrel", map, [false; 2])).unwrap();
        let mut maps = Maps::default();
        assert_eq!(maps.agree(Some(&at(0)), None), None);
        assert_eq!(maps.agree(Some(&at(0)), Some(1)), Some(Agree::Tell(1)));
        // The party has not heard of it yet.
        assert_eq!(maps.agree(Some(&at(0)), Some(1)), None);
        assert_eq!(maps.agree(Some(&at(1)), Some(1)), None);
        // They choose another one in the messages.
        assert_eq!(maps.agree(Some(&at(2)), Some(1)), Some(Agree::Show(2)));
        assert_eq!(maps.agree(Some(&at(2)), Some(2)), None);
        // They go back to the maps, and to the same one as before.
        assert_eq!(maps.agree(Some(&at(2)), None), None);
        assert_eq!(maps.agree(Some(&at(2)), Some(1)), Some(Agree::Tell(1)));
    }

    #[test]
    fn a_party_that_is_made_in_the_lounge_goes_to_its_map() {
        let goes = Goes::with(&state("kestrel", 0, [false; 2])).unwrap();
        let mut maps = Maps::default();
        assert_eq!(maps.agree(None, Some(1)), None);
        assert_eq!(maps.agree(Some(&goes), Some(1)), Some(Agree::Tell(1)));
        assert_eq!(maps.agree(Some(&goes), Some(1)), None);
    }

    #[test]
    fn everybody_else_follows() {
        let at = |map| Goes::with(&state("ryker", map, [false; 2])).unwrap();
        let mut maps = Maps::default();
        assert_eq!(maps.agree(Some(&at(0)), Some(1)), Some(Agree::Show(0)));
        assert_eq!(maps.agree(Some(&at(0)), Some(0)), None);
        assert_eq!(maps.agree(Some(&at(2)), Some(0)), Some(Agree::Show(2)));
        assert_eq!(maps.agree(Some(&at(2)), Some(1)), Some(Agree::Show(2)));
    }
}
