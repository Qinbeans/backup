//! What stands in the dialogue, line by line, and what each of them does. Nothing here draws.

use crate::content::maps;
use crate::online::people::{
    At, Found, Friend, LISTED, Matter, Member, Notice, Party, Relation, State, Wish,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Folder {
    Friends,
    Notifications,
    Blocked,
}

/// What is in the lower part.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Place {
    #[default]
    Folders,
    /// Looking for somebody whose name has this in it.
    Adding(String),
}

/// What a click does.
#[derive(Clone, Debug, PartialEq)]
pub enum Does {
    /// Open or close a folder.
    Fold(Folder),
    /// Look for somebody to add.
    Add,
    /// Back from there to the folders.
    Back,
    /// Have the name that was typed.
    BeCalled,
    Wish(Wish),
    /// Ask what is to be done with somebody.
    Ask(Person),
}

/// Somebody with whom something can be done.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Person {
    pub name: String,
    pub is: Known,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Known {
    Stranger,
    Asked,
    /// And whether they are online.
    Friend(bool),
    Blocked,
}

impl Person {
    /// What can be done.
    pub fn choices(&self) -> Vec<(&'static str, Wish)> {
        let name = || self.name.clone();
        match self.is {
            Known::Stranger => vec![
                ("Add friend", Wish::Befriend(name())),
                ("Block", Wish::Block(name())),
            ],
            Known::Asked => vec![("Block", Wish::Block(name()))],
            Known::Friend(true) => vec![
                ("Invite to party", Wish::Invite(name())),
                ("Remove", Wish::Unfriend(name())),
            ],
            Known::Friend(false) => vec![("Remove", Wish::Unfriend(name()))],
            Known::Blocked => vec![("Unblock", Wish::Unblock(name()))],
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tone {
    /// The name of a part of it.
    Title,
    #[default]
    Plain,
    /// Of less weight.
    Faint,
    /// It is as it should be.
    Good,
    /// Something is to be done or known.
    Asks,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Button {
    pub words: String,
    pub does: Does,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Line {
    pub words: String,
    pub tone: Tone,
    /// How far it stands in from the edge.
    pub inward: f32,
    /// What stands at its end, before the buttons.
    pub end: String,
    pub end_tone: Tone,
    pub does: Option<Does>,
    /// From the left to the right, at its end.
    pub buttons: Vec<Button>,
    /// Whether there is something new in it.
    pub is_news: bool,
}

/// All of it: the party at the top stays where it is, and the rest is rolled if it is long.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Lines {
    pub party: Vec<Line>,
    pub rest: Vec<Line>,
    pub foot: Option<Line>,
}

const IN: f32 = 10.0;

fn line(words: impl Into<String>, tone: Tone) -> Line {
    Line {
        words: words.into(),
        tone,
        ..Line::default()
    }
}

fn button(words: impl Into<String>, does: Does) -> Button {
    let words = words.into();
    Button { words, does }
}

/// Everything for whoever has a name.
pub fn lines(state: &State, open: &[Folder], place: &Place, found: Option<&[Found]>) -> Lines {
    let rest = match place {
        Place::Folders => folders(state, open),
        Place::Adding(name) => adding(name, found),
    };
    let own = state.name.as_deref().unwrap_or_default();
    let (words, does) = match state.hides {
        true => ("Hidden: yes", Does::Wish(Wish::Hide(false))),
        false => ("Hidden: no", Does::Wish(Wish::Hide(true))),
    };
    let foot = Line {
        buttons: vec![button(words, does)],
        ..line(own, Tone::Faint)
    };
    Lines {
        party: party(state),
        rest,
        foot: Some(foot),
    }
}

/// For whoever has none yet.
pub fn nameless(typed: &str) -> Lines {
    let field = Line {
        buttons: vec![button("OK", Does::BeCalled)],
        ..line(format!("Name: {typed}_"), Tone::Asks)
    };
    Lines {
        rest: vec![
            line("WHAT DO OTHERS CALL YOU?", Tone::Title),
            field,
            line("3 to 16 letters, digits, _ or -", Tone::Faint),
            line("It cannot be changed later", Tone::Faint),
        ],
        ..Lines::default()
    }
}

/// While nothing is known.
pub fn alone(why: &str) -> Lines {
    Lines {
        rest: vec![line(why, Tone::Asks)],
        ..Lines::default()
    }
}

/// The next map that one can go to.
fn after(map: &str) -> Option<&'static str> {
    let open: Vec<_> = maps::all().iter().filter(|map| map.is_open()).collect();
    let at = open.iter().position(|one| one.id == map);
    let next = at.map_or(0, |at| (at + 1) % open.len());
    open.get(next).map(|map| map.id)
}

fn party(state: &State) -> Vec<Line> {
    let Some(party) = &state.party else {
        let how = match state.online() {
            0 => "Friends who are online can be invited",
            _ => "Right click a friend to invite them",
        };
        return vec![line("PARTY", Tone::Title), line(how, Tone::Faint)];
    };
    let Party { members, most, .. } = party;
    let map = maps::all().iter().find(|map| map.id == party.map);
    let mut head = line(format!("PARTY ({} of {most})", members.len()), Tone::Title);
    let map = format!("Map: {}", map.map_or("?", |map| map.name));
    match after(&party.map).filter(|_| state.leads()) {
        Some(next) => {
            let does = Does::Wish(Wish::GoTo(next.into()));
            head.buttons.push(button(map, does));
        }
        None => head.end = map,
    }
    let member = |(at, one): (usize, &Member)| {
        let (end, end_tone) = match (one.is_here, one.is_ready) {
            (false, _) => ("away", Tone::Asks),
            (_, true) => ("ready", Tone::Good),
            // The first one, who chooses the map.
            _ if at == 0 => ("leads", Tone::Faint),
            _ => ("not ready", Tone::Faint),
        };
        Line {
            inward: IN,
            end: end.into(),
            end_tone,
            ..line(one.name.clone(), Tone::Plain)
        }
    };
    let ready = match state.is_ready() {
        true => button("Not ready", Does::Wish(Wish::Ready(false))),
        false => button("Ready", Does::Wish(Wish::Ready(true))),
    };
    let (words, tone) = match (party.raid, members.len()) {
        (Some(_), _) => ("Raid begins", Tone::Good),
        (None, 1) => ("Nobody came yet", Tone::Faint),
        (None, _) => ("", Tone::Faint),
    };
    let last = Line {
        inward: IN,
        buttons: vec![ready, button("Leave", Does::Wish(Wish::LeaveParty))],
        ..line(words, tone)
    };
    let members = members.iter().enumerate().map(member);
    [head].into_iter().chain(members).chain([last]).collect()
}

fn place(at: Option<At>) -> (&'static str, Tone) {
    match at {
        Some(At::Lounge) => ("in the lounge", Tone::Good),
        Some(At::Raid) => ("in a raid", Tone::Asks),
        None => ("offline", Tone::Faint),
    }
}

fn person(name: &str, is: Known, (end, end_tone): (&str, Tone)) -> Line {
    let tone = match end_tone {
        Tone::Faint => Tone::Faint,
        _ => Tone::Plain,
    };
    let name = name.to_owned();
    Line {
        inward: IN,
        end: end.into(),
        end_tone,
        does: Some(Does::Ask(Person {
            name: name.clone(),
            is,
        })),
        ..line(name, tone)
    }
}

fn folder(folder: Folder, open: &[Folder], words: String) -> Line {
    let mark = if open.contains(&folder) { "-" } else { "+" };
    Line {
        does: Some(Does::Fold(folder)),
        ..line(format!("{mark} {words}"), Tone::Title)
    }
}

fn folders(state: &State, open: &[Folder]) -> Vec<Line> {
    let mut lines = Vec::new();
    let nothing = |words: &str| Line {
        inward: IN,
        ..line(words, Tone::Faint)
    };
    let friends = folder(Folder::Friends, open, "FRIENDS".into());
    lines.push(Line {
        end: format!("{} online", state.online()),
        end_tone: Tone::Faint,
        buttons: vec![button("Add", Does::Add)],
        ..friends
    });
    if open.contains(&Folder::Friends) {
        let friend = |Friend { name, at }: &Friend| {
            let is = Known::Friend(at.is_some());
            person(name, is, place(*at))
        };
        lines.extend(state.friends.iter().map(friend));
        if state.friends.is_empty() {
            lines.push(nothing("Nobody yet. Add shows who is online"));
        }
    }
    let waiting = match state.asks() {
        0 => "NOTIFICATIONS".into(),
        count => format!("NOTIFICATIONS ({count})"),
    };
    lines.push(Line {
        is_news: state.has_news(),
        ..folder(Folder::Notifications, open, waiting)
    });
    if open.contains(&Folder::Notifications) {
        lines.extend(state.notices.iter().flat_map(notice));
        if state.notices.is_empty() {
            lines.push(nothing("Nothing new"));
        }
    }
    if !state.blocked.is_empty() {
        let count = format!("BLOCKED ({})", state.blocked.len());
        lines.push(folder(Folder::Blocked, open, count));
        if open.contains(&Folder::Blocked) {
            let blocked = |name: &String| person(name, Known::Blocked, ("", Tone::Faint));
            lines.extend(state.blocked.iter().map(blocked));
        }
    }
    lines
}

/// Who it is from, and below that what it is about, with the answers to it.
fn notice(notice: &Notice) -> [Line; 2] {
    let Notice {
        id, from, matter, ..
    } = notice;
    let answer = |words, yes| {
        let wish = Wish::Answer { notice: *id, yes };
        button(words, Does::Wish(wish))
    };
    let (about, buttons) = match matter {
        Matter::Friend => (
            "asks to be friends",
            vec![answer("Accept", true), answer("Deny", false)],
        ),
        Matter::Party => (
            "asks you to a party",
            vec![answer("Accept", true), answer("Deny", false)],
        ),
        Matter::Accepted => ("is your friend now", vec![answer("OK", true)]),
    };
    let from = Line {
        inward: IN,
        // Whoever asks can be blocked, too.
        does: (*matter == Matter::Friend).then(|| {
            Does::Ask(Person {
                name: from.clone(),
                is: Known::Asked,
            })
        }),
        ..line(from.clone(), Tone::Plain)
    };
    let about = Line {
        inward: IN,
        buttons,
        ..line(about, Tone::Faint)
    };
    [from, about]
}

fn adding(name: &str, found: Option<&[Found]>) -> Vec<Line> {
    let mut lines = vec![
        Line {
            buttons: vec![button("Back", Does::Back)],
            ..line("ADD A FRIEND", Tone::Title)
        },
        line(format!("Search: {name}_"), Tone::Asks),
    ];
    // What was found before is still good for a longer name.
    let lower = name.to_lowercase();
    let fits = |one: &&Found| one.name.to_lowercase().contains(&lower);
    let of = |one: &Found| {
        let (is, says) = match one.is {
            Relation::Stranger => (Known::Stranger, place(Some(one.at))),
            Relation::Asked => (Known::Asked, ("asked", Tone::Asks)),
            Relation::Friend => (Known::Friend(true), ("friend", Tone::Good)),
        };
        person(&one.name, is, says)
    };
    let all = found.unwrap_or_default();
    lines.extend(all.iter().filter(fits).map(of));
    let words = match (found, lines.len()) {
        (None, _) => "Looking...",
        (_, 2) if name.is_empty() => "Nobody else is online",
        (_, 2) => "Nobody online is called that",
        (Some(all), _) if all.len() >= LISTED => "Search for the others by name",
        _ => return lines,
    };
    lines.push(Line {
        inward: IN,
        ..line(words, Tone::Faint)
    });
    lines
}

#[cfg(test)]
pub mod tests {
    use uuid::Uuid;

    use super::*;

    /// As wide as a name can be.
    pub const WIDEST: &str = "WWWWWWWWWWWWWWWW";

    pub fn full() -> State {
        let member = |at: usize| Member {
            name: if at == 0 { WIDEST } else { "Nina" }.into(),
            is_ready: at % 2 == 0,
            is_here: at != 3,
        };
        let friend = |at: usize| Friend {
            name: if at == 0 { WIDEST } else { "Olaf" }.into(),
            at: [Some(At::Lounge), Some(At::Raid), None][at % 3],
        };
        let notice = |matter| Notice {
            id: Uuid::from_u128(matter as u128),
            from: WIDEST.into(),
            matter,
            seen: matter != Matter::Party,
        };
        State {
            name: Some(WIDEST.into()),
            hides: true,
            friends: (0..20).map(friend).collect(),
            blocked: vec![WIDEST.into(), "Pia".into()],
            notices: [Matter::Friend, Matter::Party, Matter::Accepted]
                .map(notice)
                .into(),
            party: Some(Party {
                members: (0..4).map(member).collect(),
                most: 4,
                map: maps::Id::FIRST.0.into(),
                raid: Some(Uuid::nil()),
            }),
        }
    }

    const ALL: [Folder; 3] = [Folder::Friends, Folder::Notifications, Folder::Blocked];

    #[test]
    fn folders_say_what_waits_in_them() {
        let state = full();
        let titles = |open: &[Folder]| {
            let lines = lines(&state, open, &Place::Folders, None).rest;
            let titles = lines.into_iter().filter(|line| line.tone == Tone::Title);
            titles.map(|line| line.words).collect::<Vec<_>>()
        };
        let closed = ["+ FRIENDS", "+ NOTIFICATIONS (2)", "+ BLOCKED (2)"];
        assert_eq!(titles(&[]), closed);
        assert_eq!(titles(&ALL)[1], "- NOTIFICATIONS (2)");
        let quiet = lines(&State::default(), &ALL, &Place::Folders, None).rest;
        let words: Vec<_> = quiet.iter().map(|line| &*line.words).collect();
        assert_eq!(words[2..], ["- NOTIFICATIONS", "Nothing new"]);
    }

    #[test]
    fn only_the_leader_chooses_the_map() {
        let mut state = full();
        let wishes = |state: &State| {
            let head = lines(state, &[], &Place::Folders, None).party.remove(0);
            head.buttons.into_iter().map(|one| one.does).next()
        };
        let Some(Does::Wish(Wish::GoTo(map))) = wishes(&state) else {
            panic!("the leader can go on to the next one");
        };
        assert_ne!(map, maps::Id::FIRST.0);
        // It goes around.
        let mut seen = vec![map.clone()];
        while let Some(next) = after(seen.last().unwrap()).filter(|next| *next != map) {
            seen.push(next.into());
        }
        let open = maps::all().iter().filter(|map| map.is_open()).count();
        assert_eq!(seen.len(), open);
        state.party.as_mut().unwrap().members.swap(0, 1);
        assert_eq!(wishes(&state), None);
    }

    #[test]
    fn who_was_found_goes_with_what_is_typed() {
        let one = |name: &str| Found {
            name: name.into(),
            at: At::Lounge,
            is: Relation::Stranger,
        };
        let found = [one("Nina"), one("Olaf")];
        let names = |typed: &str| {
            let lines = adding(typed, Some(&found)).split_off(2);
            lines.into_iter().map(|line| line.words).collect::<Vec<_>>()
        };
        assert_eq!(names(""), ["Nina", "Olaf"]);
        assert_eq!(names("LA"), ["Olaf"]);
        assert_eq!(names("x"), ["Nobody online is called that"]);
        assert_eq!(adding("", None)[2].words, "Looking...");
    }
}
