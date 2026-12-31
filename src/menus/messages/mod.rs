//! Messages: friends, notifications and the party, in a dialogue that floats on top of whatever
//! page of the menu is open. While it is there, that page hears of nothing.

mod layout;
mod lines;
mod view;

use std::collections::VecDeque;

pub use view::View;

use super::boxes::Area;
use super::input::{Input, Typed};
use super::letters::width as wide;
use crate::logging::events;
use crate::online::people::{Answer, Known, LONGEST, People, Reply, Wish, goes_in_a_name};
use crate::online::version::Version;
use layout::{corner, dialogue, last, placed, targets};
use lines::{Does, Folder, Lines, Person, Place};

/// How long it is said what came of a wish, in seconds.
const SAID_FOR: f32 = 5.0;
/// The same for a note over the page, which nobody waits for.
const NOTED_FOR: f32 = 9.0;
/// After the last letter was typed, and between two looks at who is online.
const TYPED: f32 = 0.3;
const LOOKS: f32 = 4.0;

/// What can be done with somebody, at the pointer.
#[derive(Clone, Debug)]
struct Choice {
    choices: Vec<(&'static str, Wish)>,
    areas: Vec<Area>,
}

/// What the player has open there.
#[derive(Default)]
pub struct Messages {
    is_open: bool,
    open: Vec<Folder>,
    place: Place,
    /// The name that is typed, for whoever has none.
    name: String,
    scroll: usize,
    turned: f32,
    choice: Option<Choice>,
    /// Which of everything that can be clicked is chosen.
    chosen: Option<usize>,
    pointer: (f32, f32),
    lines: Lines,
    /// What was wished for and has no answer yet, and how many answers there were.
    wishes: VecDeque<Wish>,
    answered: u32,
    said: Option<(String, f32)>,
    /// What is told over the page without opening anything.
    note: Option<(Vec<String>, f32)>,
    /// Until it is looked again who is online.
    looks: f32,
    /// Whether it was said that everything new has been seen, until that is so.
    told_seen: bool,
    is_up: bool,
    /// Whether anything was ever told.
    knows: bool,
    has_news: bool,
    /// Whether the button is there, and whether the pointer is on it.
    is_there: bool,
    is_under: bool,
}

impl Messages {
    /// With the dialogue open from the start.
    pub fn new(is_open: bool) -> Self {
        Self {
            is_open,
            ..Self::default()
        }
    }

    /// Open the dialogue and say this in it.
    pub fn is_open(&self) -> bool {
        self.is_open
    }

    pub fn say(&mut self, words: &str) {
        self.is_open = true;
        self.said = Some((words.into(), SAID_FOR));
    }

    /// Tell something over the page, which goes on below it, or nothing any more.
    pub fn note(&mut self, lines: Vec<String>) {
        self.note = (!lines.is_empty()).then_some((lines, NOTED_FOR));
    }

    /// Call every frame, before anything else of the menu. `is_free` is whether nothing of the
    /// page has to be closed or let go first. Returns what the page may know of the input.
    pub fn update(
        &mut self,
        people: Option<&People>,
        apart: Option<Version>,
        (input, typed): (Input, &Typed),
        is_free: bool,
        delta: f32,
    ) -> Input {
        if let Some((_, left)) = &mut self.note {
            *left -= delta;
        }
        self.note.take_if(|(_, left)| *left <= 0.0);
        let (Some(people), true) = (people, is_free || self.is_open) else {
            // There is nobody to hear of, so there is no button either.
            (self.is_there, self.is_open) = (false, self.is_open && people.is_some());
            return input;
        };
        let known = people.known();
        let state = known.state.as_deref();
        self.is_there = true;
        self.is_up = known.is_up;
        self.has_news = state.is_some_and(|state| state.has_news());
        self.told_seen &= self.has_news;
        self.is_under = corner(input.width).holds(input.pointer);
        self.hear(&known);
        if state.is_some() && !std::mem::replace(&mut self.knows, true) && self.is_open {
            // It was opened before there was anything in it.
            self.open_news();
        }
        if !self.is_open {
            self.pointer = input.pointer;
            if !(input.click && self.is_under) {
                return input;
            }
            self.show();
            self.write(&known, apart);
        } else {
            self.write(&known, apart);
            if let Some(does) = self.act(&input, typed) {
                self.follow(does, people);
            }
            // As it is after that.
            self.write(&known, apart);
        }
        self.look(people, delta);
        // As if the player had put everything down.
        Input {
            width: input.width,
            pointer: self.pointer,
            ..Input::default()
        }
    }

    /// Nothing of it is seen, as while a raid is getting ready.
    pub fn close(&mut self) {
        (self.is_open, self.is_there) = (false, false);
        self.note = None;
    }

    fn show(&mut self) {
        tracing::info!(event = events::MESSAGES_OPENED);
        self.is_open = true;
        (self.choice, self.chosen, self.said) = (None, None, None);
        self.place = Place::Folders;
        self.scroll = 0;
        self.open_news();
    }

    /// The folder with something new is open, and the others leave it room.
    fn open_news(&mut self) {
        if self.has_news {
            self.open = vec![Folder::Notifications];
        }
    }

    fn write(&mut self, known: &Known, apart: Option<Version>) {
        self.lines = match (&known.state, apart) {
            (_, Some(_)) => lines::alone("The server is of another version"),
            (Some(state), _) if state.name.is_none() => lines::nameless(&self.name),
            (Some(state), _) => {
                let found = known.found.as_ref().map(|(_, found)| &**found);
                lines::lines(state, &self.open, &self.place, found)
            }
            (None, _) => lines::alone("Nobody answers. One has to be online"),
        };
    }

    /// What came of the last wishes.
    fn hear(&mut self, known: &Known) {
        let Some((count, reply)) = known.reply else {
            return;
        };
        let new = count.saturating_sub(self.answered);
        self.answered = count;
        for left in (0..new).rev() {
            let wish = self.wishes.pop_front();
            // Of those before only the last answer is known.
            if let Some(wish) = wish.filter(|_| left == 0) {
                self.said = says(&wish, reply).map(|says| (says, SAID_FOR));
                if matches!((&wish, reply), (Wish::Seen, Reply::Later)) {
                    self.told_seen = false;
                }
            }
        }
    }

    /// Look for who is online, and say what has been seen.
    fn look(&mut self, people: &People, delta: f32) {
        if let Some((_, left)) = &mut self.said {
            *left -= delta;
        }
        self.said.take_if(|(_, left)| *left <= 0.0);
        if !self.is_open {
            return;
        }
        if let Place::Adding(name) = &self.place {
            self.looks -= delta;
            if self.looks <= 0.0 {
                people.find(name);
                self.looks = LOOKS;
            }
        }
        let is_seen = self.place == Place::Folders && self.open.contains(&Folder::Notifications);
        if is_seen && self.has_news && !self.told_seen {
            self.told_seen = true;
            self.ask(Wish::Seen, people);
        }
    }

    fn ask(&mut self, wish: Wish, people: &People) {
        self.wishes.push_back(wish.clone());
        people.wish(wish);
    }

    /// What the player did there. Returns what is to happen.
    fn act(&mut self, input: &Input, typed: &Typed) -> Option<Does> {
        let moved = std::mem::replace(&mut self.pointer, input.pointer) != input.pointer;
        if let Some(choice) = &self.choice {
            return self.choose(choice.clone(), input, typed, moved);
        }
        if input.back {
            self.is_open = false;
            return None;
        }
        let is_beside = !dialogue(input.width).holds(input.pointer);
        if (input.click || input.context) && is_beside {
            self.is_open = false;
            return None;
        }
        if self.types(typed) {
            return Some(Does::BeCalled);
        }
        self.roll(input);
        let placed = placed(&self.lines, self.scroll, input.width);
        let targets = targets(&placed);
        let under = targets
            .iter()
            .position(|(area, _)| area.holds(input.pointer));
        if moved || input.click || input.context {
            self.chosen = under;
        }
        self.chosen = step(self.chosen, targets.len(), typed);
        let (area, does) = self.chosen.and_then(|at| targets.get(at))?;
        let is_person = matches!(does, Does::Ask(_));
        let is_clicked = input.click || (input.context && is_person);
        if let Does::Ask(person) = does {
            // Below the name, which stays to be read.
            let x = match is_clicked {
                true => input.pointer.0,
                false => area.x + 40.0,
            };
            let at = (x, area.y + area.high + 1.0);
            if is_clicked || typed.enter {
                self.choice = Some(choice(person, at, input.width));
                self.chosen = None;
            }
            return None;
        }
        (is_clicked || typed.enter).then(|| does.clone())
    }

    /// While the choices are there, nothing else is.
    fn choose(
        &mut self,
        choice: Choice,
        input: &Input,
        typed: &Typed,
        moved: bool,
    ) -> Option<Does> {
        let under = choice
            .areas
            .iter()
            .position(|area| area.holds(input.pointer));
        if input.back || ((input.click || input.context) && under.is_none()) {
            self.choice = None;
            return None;
        }
        if moved || input.click {
            self.chosen = under;
        }
        self.chosen = step(self.chosen, choice.areas.len(), typed);
        let (_, wish) = choice.choices.get(self.chosen?)?;
        if !(input.click || typed.enter) {
            return None;
        }
        self.choice = None;
        self.chosen = None;
        Some(Does::Wish(wish.clone()))
    }

    /// Put what was typed where it belongs. Returns whether a name is finished.
    fn types(&mut self, typed: &Typed) -> bool {
        let is_nameless = self.lines.foot.is_none() && self.lines.rest.len() > 1;
        let words = match &mut self.place {
            Place::Adding(name) => name,
            Place::Folders if is_nameless => &mut self.name,
            Place::Folders => return false,
        };
        let before = words.len();
        if typed.erase {
            words.pop();
        }
        let letters = typed.letters.iter().filter(|one| goes_in_a_name(**one));
        words.extend(letters.take(LONGEST - words.len()));
        if words.len() != before || !typed.letters.is_empty() {
            self.looks = TYPED;
            (self.scroll, self.chosen) = (0, None);
        }
        is_nameless && typed.enter && self.chosen.is_none()
    }

    fn roll(&mut self, input: &Input) {
        let last = last(&self.lines, input.width);
        self.turned -= input.wheel * 2.0;
        let lines = self.turned.trunc();
        self.turned -= lines;
        let to = self.scroll as f32 + lines;
        self.scroll = (to.max(0.0) as usize).min(last);
        if lines != 0.0 {
            self.chosen = None;
        }
    }

    fn follow(&mut self, does: Does, people: &People) {
        match does {
            Does::Fold(folder) => match self.open.iter().position(|open| *open == folder) {
                Some(at) => drop(self.open.remove(at)),
                None => self.open.push(folder),
            },
            Does::Add => {
                self.place = Place::Adding(String::new());
                (self.looks, self.scroll, self.chosen) = (0.0, 0, None);
            }
            Does::Back => {
                self.place = Place::Folders;
                (self.scroll, self.chosen) = (0, None);
            }
            Does::BeCalled => self.ask(Wish::BeCalled(self.name.clone()), people),
            Does::Wish(wish) => {
                // Whoever was asked is seen as such soon.
                self.looks = self.looks.min(TYPED);
                self.ask(wish, people);
            }
            Does::Ask(_) => {}
        }
    }
}

fn choice(person: &Person, at: (f32, f32), width: f32) -> Choice {
    let choices = person.choices();
    let widest = choices.iter().map(|(words, _)| wide(words));
    let widest = widest.fold(0.0, f32::max);
    Choice {
        areas: layout::choices(choices.len(), widest, at, width),
        choices,
    }
}

/// The next one that the arrows go to.
fn step(chosen: Option<usize>, count: usize, typed: &Typed) -> Option<usize> {
    if count == 0 {
        return None;
    }
    match (chosen, typed.up, typed.down) {
        (None, true, _) => Some(count - 1),
        (None, _, true) => Some(0),
        (Some(at), true, _) => Some((at.min(count) + count - 1) % count),
        (Some(at), _, true) => Some((at + 1) % count),
        (chosen, ..) => chosen,
    }
}

/// What the player is told of an answer, if it is not seen anyway.
fn says(wish: &Wish, reply: Reply) -> Option<String> {
    let answer = match reply {
        Reply::Is(answer) => answer,
        Reply::Later if *wish == Wish::Seen => return None,
        Reply::Later => return Some("Not now. Try again a little later".into()),
    };
    Some(match (answer, wish) {
        (Answer::Done, Wish::Befriend(name)) => format!("Asked {name}"),
        (Answer::Done, Wish::Invite(name)) => format!("Invited {name}"),
        (Answer::Done, _) => return None,
        (Answer::Nameless, _) => "You need a name first".into(),
        (Answer::NoName, _) => "3 to 16 letters or digits".into(),
        (Answer::Taken, _) => "Somebody else is called that".into(),
        (Answer::Nobody, _) => "They are not online".into(),
        (Answer::Gone, _) => "That is over".into(),
        (Answer::Full, _) => "The party is full".into(),
        (Answer::TooMany, _) => "Those would be too many".into(),
        (Answer::NotYours, Wish::BeCalled(_)) => "You have a name already".into(),
        (Answer::NotYours, _) => "Only the leader does that".into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn open(place: Place) -> Messages {
        let state = lines::tests::full();
        let lines = lines::lines(&state, &[], &place, None);
        Messages {
            is_open: true,
            place,
            lines,
            ..Messages::default()
        }
    }

    fn at(pointer: (f32, f32)) -> Input {
        Input {
            pointer,
            width: 320.0,
            ..Input::default()
        }
    }

    fn click(messages: &mut Messages, pointer: (f32, f32)) -> Option<Does> {
        let input = Input {
            click: true,
            ..at(pointer)
        };
        messages.act(&input, &Typed::default())
    }

    /// The middle of what does this.
    fn find(messages: &Messages, is: impl Fn(&Does) -> bool) -> (f32, f32) {
        let placed = placed(&messages.lines, messages.scroll, 320.0);
        let targets = targets(&placed);
        let (area, _) = targets.iter().find(|(_, does)| is(does)).unwrap();
        (area.x + area.wide / 2.0, area.y + area.high / 2.0)
    }

    #[test]
    fn escape_and_a_click_beside_it_close_it() {
        for input in [
            Input {
                back: true,
                ..at((200.0, 100.0))
            },
            Input {
                click: true,
                ..at((10.0, 100.0))
            },
        ] {
            let mut messages = open(Place::Folders);
            assert_eq!(messages.act(&input, &Typed::default()), None);
            assert!(!messages.is_open);
        }
        let mut messages = open(Place::Folders);
        assert_eq!(click(&mut messages, (200.0, 31.0)), None);
        assert!(messages.is_open, "it is on it");
        // So does the button, which is beside it.
        let corner = corner(320.0);
        click(&mut messages, (corner.x + 1.0, corner.y + 1.0));
        assert!(!messages.is_open);
    }

    #[test]
    fn a_right_click_on_a_friend_asks_what_to_do() {
        let mut messages = open(Place::Folders);
        messages.open = vec![Folder::Friends];
        let state = lines::tests::full();
        messages.lines = lines::lines(&state, &messages.open, &messages.place, None);
        let friend = find(&messages, |does| matches!(does, Does::Ask(_)));
        let input = Input {
            context: true,
            ..at(friend)
        };
        assert_eq!(messages.act(&input, &Typed::default()), None);
        let choice = messages.choice.clone().unwrap();
        assert_eq!(choice.choices[0].0, "Invite to party");
        let first = choice.areas[0];
        let wish = click(&mut messages, (first.x + 2.0, first.y + 2.0));
        let name = lines::tests::WIDEST.into();
        assert_eq!(wish, Some(Does::Wish(Wish::Invite(name))));
        assert!(messages.choice.is_none() && messages.is_open);
        // Escape first closes the list, and only then the dialogue.
        messages.act(&input, &Typed::default());
        let escape = Input {
            back: true,
            ..at(friend)
        };
        messages.act(&escape, &Typed::default());
        assert!(messages.choice.is_none() && messages.is_open);
        messages.act(&escape, &Typed::default());
        assert!(!messages.is_open);
    }

    #[test]
    fn only_letters_of_names_are_typed() {
        let mut messages = open(Place::Adding(String::new()));
        let typed = Typed {
            letters: "Ni na!2".chars().collect(),
            ..Typed::default()
        };
        messages.act(&at((200.0, 100.0)), &typed);
        assert_eq!(messages.place, Place::Adding("Nina2".into()));
        for _ in 0..4 {
            messages.act(&at((200.0, 100.0)), &typed);
        }
        let erase = Typed {
            erase: true,
            ..Typed::default()
        };
        messages.act(&at((200.0, 100.0)), &erase);
        let Place::Adding(name) = &messages.place else {
            panic!("it is still open");
        };
        assert_eq!(name.len(), LONGEST - 1);
    }

    #[test]
    fn the_arrows_go_around() {
        let mut messages = open(Place::Folders);
        let count = targets(&placed(&messages.lines, 0, 320.0)).len();
        let up = Typed {
            up: true,
            ..Typed::default()
        };
        messages.act(&at((0.0, 0.0)), &up);
        assert_eq!(messages.chosen, Some(count - 1));
        let down = Typed {
            down: true,
            ..Typed::default()
        };
        messages.act(&at((0.0, 0.0)), &down);
        assert_eq!(messages.chosen, Some(0));
    }

    #[test]
    fn every_answer_has_room() {
        let room = dialogue(320.0).wide - 12.0;
        let name = lines::tests::WIDEST.to_owned();
        for wish in [Wish::Befriend(name.clone()), Wish::Invite(name.clone())] {
            use Answer::*;
            for answer in [
                Done, Nameless, NoName, Taken, Nobody, Gone, Full, TooMany, NotYours,
            ] {
                let words = says(&wish, Reply::Is(answer)).unwrap();
                assert!(wide(&words) <= room, "{words}: {} of {room}", wide(&words));
            }
            let later = says(&wish, Reply::Later).unwrap();
            assert!(wide(&later) <= room);
        }
        assert_eq!(says(&Wish::Seen, Reply::Later), None);
    }
}
