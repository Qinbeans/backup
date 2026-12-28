//! Friends, notifications and parties: what is wished for, and what the server tells of them.
//!
//! Somebody is known by their name, and nothing else of them is told. The server tells everything
//! at once whenever something of it changes, so nothing is wrong for long if a word is lost.

#[cfg(feature = "online")]
mod known;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::live::Begins;

#[cfg(feature = "online")]
pub use known::{Known, People, Raids, Reply, Went};

/// How long a name can be, in letters.
pub const SHORTEST: usize = 3;
pub const LONGEST: usize = 16;
/// The most of those who are online that are told at once. Others are found by their name.
pub const LISTED: usize = 200;

/// What can stand in a name.
pub fn goes_in_a_name(letter: char) -> bool {
    letter.is_ascii_alphanumeric() || matches!(letter, '_' | '-')
}

/// Whether somebody can be called this. No two names differ only in small and large letters,
/// which only the server can tell.
pub fn is_name(name: &str) -> bool {
    (SHORTEST..=LONGEST).contains(&name.len()) && name.chars().all(goes_in_a_name)
}

/// Where somebody is who is online.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum At {
    /// There or in another menu.
    #[default]
    Lounge,
    Raid,
}

/// What a player would like. People are given by their names.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Wish {
    /// To have this name. It is chosen once.
    BeCalled(String),
    /// To look offline to everybody but the own party, or not any more.
    Hide(bool),
    /// To be friends. The other one is asked, or has asked already.
    Befriend(String),
    Unfriend(String),
    /// That neither finds the other from now on.
    Block(String),
    Unblock(String),
    /// To say yes or no to a notification. One that asks nothing is put away.
    Answer {
        notice: Uuid,
        yes: bool,
    },
    /// That no notification is new any more.
    Seen,
    /// To have a friend in the party.
    Invite(String),
    /// That the party goes to this map. Only its leader says so.
    GoTo(String),
    Ready(bool),
    LeaveParty,
}

/// What came of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Answer {
    Done,
    /// One has to have a name first.
    Nameless,
    /// Nobody can be called that.
    NoName,
    /// Somebody else is.
    Taken,
    /// There is nobody of that name whom one could ask now. Why is not told.
    Nobody,
    /// It is over, or was taken back.
    Gone,
    /// There is no room in the party.
    Full,
    /// One has too many of them.
    TooMany,
    /// That is up to somebody else.
    NotYours,
}

/// Somebody who is online.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Found {
    pub name: String,
    pub at: At,
    pub is: Relation,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Relation {
    Stranger,
    /// Was asked to be a friend, and has not answered.
    Asked,
    Friend,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Friend {
    pub name: String,
    /// None if they are offline, or would like to look so.
    pub at: Option<At>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Matter {
    /// Would like to be a friend.
    Friend,
    /// Asks one into their party.
    Party,
    /// Is a friend now, which was asked for.
    Accepted,
}

impl Matter {
    /// Whether it waits for a yes or a no.
    pub fn asks(self) -> bool {
        self != Self::Accepted
    }
}

/// A notification.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Notice {
    pub id: Uuid,
    pub from: String,
    pub matter: Matter,
    /// Whether it has been looked at.
    pub seen: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Member {
    pub name: String,
    pub is_ready: bool,
    /// Whether they are connected. Whoever stays away for long is no longer in it.
    pub is_here: bool,
}

/// Those who go together.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Party {
    /// In the order in which they came. The first one leads.
    pub members: Vec<Member>,
    /// How many there can be.
    pub most: u8,
    pub map: String,
    /// The raid that begins, as everybody is ready. It is told for as long as they are.
    pub raid: Option<Uuid>,
}

/// Everything that a player is told about others and about how they appear to them.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct State {
    /// None until they have chosen one.
    pub name: Option<String>,
    pub hides: bool,
    pub friends: Vec<Friend>,
    pub blocked: Vec<String>,
    pub notices: Vec<Notice>,
    pub party: Option<Party>,
}

impl State {
    /// How many notifications wait for an answer.
    pub fn asks(&self) -> usize {
        self.notices.iter().filter(|one| one.matter.asks()).count()
    }

    pub fn has_news(&self) -> bool {
        self.notices.iter().any(|notice| !notice.seen)
    }

    pub fn online(&self) -> usize {
        let is_there = |friend: &&Friend| friend.at.is_some();
        self.friends.iter().filter(is_there).count()
    }

    /// Whether this one leads the party that they are in.
    pub fn leads(&self) -> bool {
        let first = self.party.as_ref().and_then(|party| party.members.first());
        first.is_some_and(|first| Some(&first.name) == self.name.as_ref())
    }

    /// Whether they have said that they are ready.
    pub fn is_ready(&self) -> bool {
        let members = self.party.iter().flat_map(|party| &party.members);
        let mut own = members.filter(|member| Some(&member.name) == self.name.as_ref());
        own.any(|own| own.is_ready)
    }
}

/// Two numbers, for whoever only shows those.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Counts {
    /// Friends who are online.
    pub friends: usize,
    /// Notifications that wait for an answer.
    pub notifications: usize,
}

/// What the server says over the connection.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Told {
    State(State),
    /// The raid that this player is in, or none. It is told after each connection, and when one
    /// begins or is over.
    Raid(Option<Box<Begins>>),
}

/// And what the game says.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Said {
    At(At),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_plain() {
        for name in ["abc", "Nina_2", "a-b-c", "sixteen_letters_"] {
            assert!(is_name(name), "{name}");
        }
        for name in [
            "",
            "ab",
            "seventeen_letters",
            "with space",
            "Zoë",
            "a\nb",
            "a/b",
        ] {
            assert!(!is_name(name), "{name}");
        }
    }

    /// Both sides have to be of the same version, and this is what it is about.
    #[test]
    fn messages_look_like_this() {
        let json = |wish| serde_json::to_string(&wish).unwrap();
        assert_eq!(
            json(Wish::Befriend("nina".into())),
            r#"{"befriend":"nina"}"#
        );
        assert_eq!(json(Wish::Seen), r#""seen""#);
        assert_eq!(
            serde_json::to_string(&Said::At(At::Raid)).unwrap(),
            r#"{"at":"raid"}"#
        );
        let told = Told::State(State::default());
        let text = serde_json::to_string(&told).unwrap();
        assert!(
            text.starts_with(r#"{"state":{"name":null,"hides":false"#),
            "{text}"
        );
        assert_eq!(serde_json::from_str::<Told>(&text).unwrap(), told);
    }

    #[test]
    fn only_what_waits_for_an_answer_is_counted() {
        let notice = |matter, seen| Notice {
            id: Uuid::nil(),
            from: "nina".into(),
            matter,
            seen,
        };
        let mut state = State {
            notices: vec![notice(Matter::Friend, true), notice(Matter::Accepted, true)],
            ..State::default()
        };
        assert_eq!((state.asks(), state.has_news()), (1, false));
        state.notices.push(notice(Matter::Party, false));
        assert_eq!((state.asks(), state.has_news()), (2, true));
    }
}
