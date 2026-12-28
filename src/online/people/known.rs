//! What is known of other people now, and asking for something about them. Nobody waits for
//! either: one thread hears what the server tells, and another asks.

use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::Builder;

use anyhow::{Result, anyhow};
use uuid::Uuid;

use super::{Answer, At, Found, Said, State, Told, Wish};
use crate::logging::events;
use crate::online::connection::{Connection, Hears};
use crate::online::live::{Begins, Join};
use crate::online::messages::Data;
use crate::online::server::{Answer as Asked, Failed, Server, SignedIn};

/// What came of a wish.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reply {
    Is(Answer),
    /// It was too often, or nobody answers.
    Later,
}

/// What the server says of a raid that this player is in.
#[derive(Clone, Debug, Default)]
pub enum Raids {
    /// Nothing yet.
    #[default]
    Unknown,
    Nowhere,
    In(Arc<Begins>),
}

/// What came of joining a raid that was called.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Went {
    /// It begins once everybody has.
    In,
    /// It is not called any more.
    Over,
    /// What this game has is not what the server knows.
    Refused,
    /// It can be tried again.
    Later,
}

/// What is known now. Taking a copy costs nearly nothing.
#[derive(Clone, Debug, Default)]
pub struct Known {
    /// Whether it still changes with what happens there.
    pub is_up: bool,
    /// None if nothing was ever told.
    pub state: Option<Arc<State>>,
    /// Those online who have in their names what was asked for last, and what that was.
    pub found: Option<(Arc<str>, Arc<[Found]>)>,
    /// What came of the last wish, and how many there have been.
    pub reply: Option<(u32, Reply)>,
    pub raid: Raids,
    /// The last raid that was to be joined.
    pub went: Option<(Uuid, Went)>,
    /// What the player has, as it was asked for last, and how often it was told.
    pub home: Option<(u32, Arc<Data>)>,
    /// The player gave this one up, and the server has not said yet that they are out of it.
    pub leaves: Option<Uuid>,
}

#[derive(Default)]
struct Inside {
    known: Known,
    /// Where the player is.
    at: At,
    /// A raid that they do not want to be told of any more, and whether they gave it up.
    left: Option<(Uuid, bool)>,
}

type Shared = Arc<Mutex<Inside>>;

fn lock(inside: &Shared) -> MutexGuard<'_, Inside> {
    inside.lock().unwrap_or_else(PoisonError::into_inner)
}

enum Ask {
    Wish(Wish),
    Find(String),
    Join(Uuid, Box<Join>),
    Leave(Uuid),
    Home,
}

/// For whoever shows other people, or wants something of them. Clones are the same one.
#[derive(Clone)]
pub struct People {
    inside: Shared,
    ask: Sender<Ask>,
    connection: Connection,
}

struct Ear(Shared);

fn at(at: At) -> String {
    serde_json::to_string(&Said::At(at)).unwrap_or_default()
}

impl Hears for Ear {
    fn up(&mut self) -> Vec<String> {
        vec![at(lock(&self.0).at)]
    }

    fn word(&mut self, word: &str) {
        match serde_json::from_str(word) {
            Ok(Told::State(state)) => {
                let mut inside = lock(&self.0);
                inside.known.state = Some(Arc::new(state));
                inside.known.is_up = true;
            }
            Ok(Told::Raid(raid)) => {
                lock(&self.0).known.raid = match raid {
                    Some(begins) => Raids::In(Arc::new(*begins)),
                    None => Raids::Nowhere,
                };
            }
            Err(error) => {
                tracing::warn!(event = events::CONNECTION_NONSENSE, error = %error);
            }
        }
    }

    fn down(&mut self) {
        let known = &mut lock(&self.0).known;
        known.is_up = false;
        known.raid = Raids::Unknown;
    }
}

impl People {
    /// Talk about them with this server, as soon as one is signed in there.
    pub fn new(server: SignedIn) -> Result<Self> {
        let inside = Shared::default();
        let (ask, asks) = channel();
        let (ours, there) = (Arc::clone(&inside), server.clone());
        // It ends when nobody can ask any more.
        let thread = Builder::new().name("people".into());
        thread.spawn(move || answer(&ours, &there, &asks))?;
        let open = move || match server.get() {
            Some(mut server) => {
                // What one is known by there may have run out meanwhile.
                server.sign_in().map_err(|why| anyhow!("{why:?}"))?;
                server.connect().map(Some)
            }
            None => Ok(None),
        };
        let connection = Connection::new(open, Ear(Arc::clone(&inside)))?;
        Ok(Self {
            inside,
            ask,
            connection,
        })
    }

    pub fn known(&self) -> Known {
        let inside = lock(&self.inside);
        let mut known = inside.known.clone();
        if let (Raids::In(begins), Some((left, gave_up))) = (&inside.known.raid, inside.left) {
            if begins.raid == left {
                known.leaves = gave_up.then_some(left);
                known.raid = Raids::Unknown;
            }
        }
        known
    }

    pub fn wish(&self, wish: Wish) {
        // If that thread has gone, the game is closing.
        let _ = self.ask.send(Ask::Wish(wish));
    }

    /// Look for those online who have this in their names.
    pub fn find(&self, name: &str) {
        let _ = self.ask.send(Ask::Find(name.into()));
    }

    /// Go into the raid that the party was called to, see [`Known::went`].
    pub fn join(&self, raid: Uuid, join: Join) {
        let _ = self.ask.send(Ask::Join(raid, Box::new(join)));
    }

    /// Give a raid up that goes on at the server.
    pub fn leave(&self, raid: Uuid) {
        lock(&self.inside).left = Some((raid, true));
        let _ = self.ask.send(Ask::Leave(raid));
    }

    /// Do not go back into this one from here, whatever becomes of the player there.
    pub fn let_be(&self, raid: Uuid) {
        let left = &mut lock(&self.inside).left;
        if left.is_none_or(|(which, _)| which != raid) {
            *left = Some((raid, false));
        }
    }

    /// Ask for everything that the player has, see [`Known::home`].
    pub fn ask_home(&self) {
        let _ = self.ask.send(Ask::Home);
    }

    /// The player is there now.
    pub fn go(&self, to: At) {
        let before = std::mem::replace(&mut lock(&self.inside).at, to);
        if before != to {
            // Without a connection, it is said when there is one.
            self.connection.say(at(to));
        }
    }

    /// What all of this goes over. A raid with others does, too.
    pub fn connection(&self) -> &Connection {
        &self.connection
    }
}

fn answer(inside: &Shared, server: &SignedIn, asks: &Receiver<Ask>) {
    let mut count = 0;
    while let Ok(first) = asks.recv() {
        let mut find = None;
        // Whoever types quickly only wants to know the last of it.
        for ask in [first].into_iter().chain(asks.try_iter()) {
            match ask {
                Ask::Find(name) => find = Some(name),
                Ask::Wish(wish) => {
                    let reply = match signed_in(server, |server| server.wish(&wish)) {
                        Some(Ok(answer)) => Reply::Is(answer),
                        Some(Err(failed)) => later(&failed),
                        None => Reply::Later,
                    };
                    count += 1;
                    lock(inside).known.reply = Some((count, reply));
                }
                Ask::Join(raid, join) => {
                    let went = match signed_in(server, |server| server.join(raid, &join)) {
                        Some(Ok(Answer::Done)) => Went::In,
                        Some(Ok(_)) => Went::Over,
                        Some(Err(Failed::No(code))) => {
                            tracing::warn!(event = events::RAID_NOT_JOINED, %raid, code);
                            Went::Refused
                        }
                        Some(Err(failed)) => {
                            later(&failed);
                            Went::Later
                        }
                        None => Went::Later,
                    };
                    lock(inside).known.went = Some((raid, went));
                }
                Ask::Leave(raid) => {
                    if let Some(Err(failed)) = signed_in(server, |server| server.leave(raid)) {
                        // It is over for them once nobody is left there.
                        later(&failed);
                    }
                }
                Ask::Home => match signed_in(server, Server::data) {
                    Some(Ok(data)) => {
                        let home = &mut lock(inside).known.home;
                        let before = home.as_ref().map_or(0, |(times, _)| *times);
                        *home = Some((before + 1, Arc::new(data)));
                    }
                    Some(Err(failed)) => drop(later(&failed)),
                    None => {}
                },
            }
        }
        let Some(name) = find else { continue };
        match signed_in(server, |server| server.online(&name)) {
            Some(Ok(found)) => lock(inside).known.found = Some((name.into(), found.into())),
            Some(Err(failed)) => drop(later(&failed)),
            None => {}
        }
    }
}

/// Ask as whoever is signed in, if anybody is.
fn signed_in<T>(server: &SignedIn, what: impl FnOnce(&Server) -> Asked<T>) -> Option<Asked<T>> {
    let mut server = server.get()?;
    Some(server.sign_in().and_then(|()| what(&server)))
}

fn later(failed: &Failed) -> Reply {
    tracing::debug!(event = events::PEOPLE_UNANSWERED, why = ?failed);
    Reply::Later
}
