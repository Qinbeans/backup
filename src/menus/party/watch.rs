//! What changed in the party without the player: that somebody else chose another map, or that the
//! raid does not begin after all. Whoever was ready for it is not any more, and has to hear of it.

use uuid::Uuid;

use crate::content::maps;
use crate::online::people::State;

/// The last that was seen of the party.
struct Seen {
    map: String,
    leads: bool,
    is_ready: bool,
    is_any_ready: bool,
    raid: Option<Uuid>,
}

/// Follows the party, wherever in the menu the player is.
#[derive(Default)]
pub struct Watch {
    last: Option<Seen>,
    /// Why the player has to say again that they are ready, until they do.
    asks: Option<String>,
}

impl Watch {
    /// Call every frame. Returns what the player is to be told now, or nothing in place of what they
    /// were told, once they are ready again.
    pub fn update(&mut self, state: Option<&State>) -> Option<Vec<String>> {
        let party = state.and_then(|state| Some((state, state.party.as_ref()?)));
        let Some((state, party)) = party.filter(|(_, party)| party.members.len() > 1) else {
            (self.last, self.asks) = (None, None);
            return None;
        };
        let now = Seen {
            map: party.map.clone(),
            leads: state.leads(),
            is_ready: state.is_ready(),
            is_any_ready: party.members.iter().any(|one| one.is_ready),
            raid: party.raid,
        };
        let is_done = now.is_ready && self.asks.take().is_some();
        let before = self.last.replace(now)?;
        if is_done {
            return Some(Vec::new());
        }
        let now = self.last.as_ref()?;
        let was_ready = before.is_ready && !now.is_ready;
        if before.map != now.map {
            let map = maps::all().iter().find(|map| map.id == now.map);
            let map = map.map_or("another map", |map| map.name);
            let leader = party.members.first().map_or("", |first| &first.name);
            let what = match now.leads {
                // They know what they chose, but maybe not what comes of it.
                true if !before.is_any_ready => return None,
                true => format!("You go to {map} now"),
                false => format!("{leader} chose another map: {map}"),
            };
            let then = match (now.leads, was_ready) {
                (true, _) => "Everybody has to be ready again",
                (false, true) => "You are no longer ready",
                (false, false) => return Some(vec![what]),
            };
            if was_ready {
                self.asks = Some("The map has changed: say again that you are ready".into());
            }
            return Some(vec![what, then.into()]);
        }
        // Once it begins, nobody is ready for the next one. Otherwise only those are not who did
        // not come.
        if before.raid.is_some() && now.raid.is_none() && now.is_any_ready {
            let late = party.members.iter().filter(|one| !one.is_ready);
            let late: Vec<_> = late.map(|one| &*one.name).collect();
            if was_ready {
                self.asks = Some("It did not begin: say again that you are ready".into());
                return Some(vec![
                    "The raid does not begin".into(),
                    "You are no longer ready".into(),
                ]);
            }
            let mut said = vec!["The raid does not begin".to_owned()];
            if let [who] = late[..] {
                said.push(format!("{who} is not ready"));
            }
            return Some(said);
        }
        None
    }

    /// What the lounge says until the player is ready again.
    pub fn asks(&self) -> Option<&str> {
        self.asks.as_deref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::online::people::{Member, Party};

    fn state(me: &str, map: usize, ready: [bool; 2], raid: Option<Uuid>) -> State {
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
                raid,
            }),
            ..State::default()
        }
    }

    #[test]
    fn whoever_was_ready_hears_of_another_map() {
        let mut watch = Watch::default();
        let name = maps::all()[1].name;
        assert_eq!(
            watch.update(Some(&state("ryker", 0, [false, true], None))),
            None
        );
        assert_eq!(watch.asks(), None);
        let told = watch.update(Some(&state("ryker", 1, [false; 2], None)));
        let expected = [
            format!("kestrel chose another map: {name}"),
            "You are no longer ready".into(),
        ];
        assert_eq!(told.unwrap(), expected);
        // Only once, but the lounge says so until they are ready again.
        let same = state("ryker", 1, [false; 2], None);
        assert_eq!(watch.update(Some(&same)), None);
        assert!(watch.asks().is_some());
        let ready = state("ryker", 1, [false, true], None);
        assert_eq!(watch.update(Some(&ready)), Some(Vec::new()));
        assert_eq!(watch.update(Some(&ready)), None);
        assert_eq!(watch.asks(), None);
    }

    #[test]
    fn whoever_was_not_ready_only_hears_where_it_goes() {
        let mut watch = Watch::default();
        watch.update(Some(&state("ryker", 0, [true, false], None)));
        let told = watch.update(Some(&state("ryker", 1, [false; 2], None)));
        assert_eq!(told.unwrap().len(), 1);
        assert_eq!(watch.asks(), None);
    }

    #[test]
    fn whoever_leads_hears_that_the_others_have_to_be_ready_again() {
        let mut watch = Watch::default();
        watch.update(Some(&state("kestrel", 0, [false; 2], None)));
        // Nobody was, so there is nothing to say.
        let changed = state("kestrel", 1, [false; 2], None);
        assert_eq!(watch.update(Some(&changed)), None);
        watch.update(Some(&state("kestrel", 1, [false, true], None)));
        let told = watch.update(Some(&state("kestrel", 0, [false; 2], None)));
        assert_eq!(told.unwrap()[1], "Everybody has to be ready again");
    }

    #[test]
    fn a_raid_that_is_called_off_is_not_one_that_begins() {
        let raid = Some(Uuid::from_u128(7));
        let mut watch = Watch::default();
        watch.update(Some(&state("ryker", 0, [true; 2], raid)));
        // It begins: nobody is ready any more.
        assert_eq!(
            watch.update(Some(&state("ryker", 0, [false; 2], None))),
            None
        );
        watch.update(Some(&state("ryker", 0, [true; 2], raid)));
        let told = watch.update(Some(&state("ryker", 0, [false, true], None)));
        assert_eq!(told.unwrap()[1], "kestrel is not ready");
        watch.update(Some(&state("ryker", 0, [true; 2], raid)));
        let told = watch.update(Some(&state("ryker", 0, [true, false], None)));
        assert_eq!(told.unwrap()[1], "You are no longer ready");
        assert!(watch.asks().is_some());
    }

    #[test]
    fn without_others_nothing_is_said() {
        let mut watch = Watch::default();
        watch.update(Some(&state("ryker", 0, [false, true], None)));
        assert_eq!(watch.update(Some(&State::default())), None);
        assert_eq!(watch.update(None), None);
        assert_eq!(watch.asks(), None);
    }
}
