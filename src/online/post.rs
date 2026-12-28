//! What the game says, without ever waiting for an answer.
//!
//! Two threads do the rest. One only writes files, and so is always quick: what it has been
//! told is safe. The other talks to the server, which can take as long as it likes.

use std::path::Path;
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread::{Builder, JoinHandle};

use anyhow::{Result, anyhow};
use backup_recording::Ending;
use backup_sim::character::Character;
use backup_sim::stash::Place as At;
use uuid::Uuid;

use super::book::Place;
use super::launcher::Launcher;
use super::live::Join;
use super::messages::{Data, End, Start, Ticket};
use super::people::{At as There, People};
use super::sender::{self, Word};
use super::server::{Server, SignedIn, Who};
use super::things::{Person, things};
use super::version::Version;
use super::waiting::{Raid, Waiting};
use super::{account, address, book};
use crate::content::looks::Looks;
use crate::logging::events;
use crate::storage::file;
use crate::storage::stash::Locker;

enum Said {
    Has(Data),
    Began(Uuid, Start),
    Over {
        raid: Uuid,
        end: End,
        recording: Vec<u8>,
    },
    /// Nothing more comes.
    Stop,
}

/// For whoever has something to say. Cloning it is cheap. Without a server, it does nothing.
#[derive(Clone, Default)]
pub struct Online(Option<Inside>);

#[derive(Clone)]
struct Inside {
    say: Sender<Said>,
    ticket: Arc<Mutex<Option<Ticket>>>,
    apart: Arc<Mutex<Option<Version>>>,
    people: People,
}

/// Keeps what is said, for as long as the game runs. When dropped, everything is in files.
#[must_use = "nothing is kept when this is dropped"]
#[derive(Default)]
pub struct Keeper {
    online: Online,
    thread: Option<JoinHandle<()>>,
}

impl Drop for Keeper {
    fn drop(&mut self) {
        if let Some(Inside { say, .. }) = &self.online.0 {
            // If nobody listens, there is nothing to wait for either.
            let _ = say.send(Said::Stop);
        }
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl Keeper {
    /// Talk to the server that the game was built for, if there is one. `folder` is where the
    /// player's files are. Without the launcher nobody has signed in, and then only a server on
    /// this computer is talked to. This is not worth not playing for, so if it fails it is only
    /// logged.
    pub fn open(folder: &Path, launcher: Option<Launcher>) -> Self {
        let Some(address) = address::ADDRESS else {
            return Self::default();
        };
        let who = match launcher {
            Some(launcher) => Who::signed_in(launcher),
            None if address::is_here(address) => Who::here(folder.join(account::FILE), address),
            None => return Self::default(),
        };
        Self::start(address, folder, who).unwrap_or_else(|error| {
            file::failed(&error);
            Self::default()
        })
    }

    /// The same with a server that is known only now, for tests.
    pub fn start(address: &str, folder: &Path, who: Who) -> Result<Self> {
        let waiting = Waiting::new(folder.join("raids"));
        let (ticket, apart) = (Arc::default(), Arc::default());
        let signed_in = SignedIn::default();
        let people = People::new(signed_in.clone())?;
        let sender = sender::Sender {
            signed_in,
            server: Server::new(address, who),
            waiting: waiting.clone(),
            ticket: Arc::clone(&ticket),
            apart: Arc::clone(&apart),
            has: None,
            began: None,
            differs: None,
        };
        let (tell, words) = channel();
        // Nobody waits for this one. Whatever it was doing is still in a file the next time.
        let name = |name: &str| Builder::new().name(name.into());
        name("online").spawn(move || sender.run(&words))?;
        let (say, said) = channel();
        let thread = name("raids").spawn(move || {
            // It takes a moment, so it is known before a raid asks for it. If it fails, that
            // is said there.
            let _ = pack();
            let mut began: Option<(Uuid, Start)> = None;
            for said in said {
                let word = match said {
                    Said::Has(data) => Word::Has(data),
                    Said::Began(raid, start) => {
                        began = Some((raid, start.clone()));
                        Word::Began(raid, start)
                    }
                    Said::Over {
                        raid,
                        end,
                        recording,
                    } => {
                        let Some((_, start)) = began.take().filter(|(id, _)| *id == raid) else {
                            continue;
                        };
                        let bytes = recording.len();
                        let kept = waiting.keep(&Raid { raid, start, end }, &recording);
                        match kept {
                            Ok(()) => tracing::info!(event = events::RAID_KEPT, id = %raid, bytes),
                            Err(error) => file::failed(&error),
                        }
                        Word::Kept
                    }
                    Said::Stop => return,
                };
                // The files are written, whoever else listens.
                let _ = tell.send(word);
            }
        })?;
        Ok(Self {
            online: Online(Some(Inside {
                say,
                ticket,
                apart,
                people,
            })),
            thread: Some(thread),
        })
    }

    pub fn online(&self) -> Online {
        self.online.clone()
    }
}

/// A raid that is about to begin, and what the player has before it.
#[derive(Clone, Debug, PartialEq)]
pub struct Going {
    pub raid: Uuid,
    pub data: Data,
}

/// Everything that the player has now.
fn data(locker: &Locker, character: &Character) -> Data {
    Data {
        money: locker.money,
        things: things(locker, |_| true),
        made: locker.made.clone(),
        person: Person::of(character),
    }
}

/// The hash of the pack, worked out once.
pub fn pack() -> Result<u64> {
    static PACK: OnceLock<Result<u64, String>> = OnceLock::new();
    let pack = PACK.get_or_init(|| book::numbers().map_err(|error| format!("{error:#}")));
    pack.clone().map_err(|error| anyhow!(error))
}

/// Tells of one raid.
pub struct Report {
    online: Online,
    raid: Uuid,
    /// Until it has been said.
    start: Option<Start>,
}

impl Report {
    pub fn new(online: Online, going: Going, place: Place) -> Self {
        let Going { raid, data } = going;
        let Place { map, seed, chance } = place;
        let start = Some(Start {
            map: map.into(),
            seed,
            chance,
            data,
        });
        Self {
            online,
            raid,
            start,
        }
    }

    /// It begins. Returns its id.
    pub fn began(&mut self) -> Uuid {
        if let Some(people) = self.online.people() {
            people.go(There::Raid);
        }
        if let Some(start) = self.start.take() {
            self.online.say(|| Said::Began(self.raid, start));
        }
        self.raid
    }

    /// It is over. `pack` is what comes out of it.
    pub fn over(&self, (recording, ending): (Vec<u8>, Ending), pack: Option<&Locker>) {
        let things = pack.map_or_else(Vec::new, |pack| things(pack, At::goes_along));
        let end = End {
            outcome: ending.outcome.into(),
            kills: ending.kills,
            health: ending.health,
            things,
        };
        let raid = self.raid;
        self.online.say(|| Said::Over {
            raid,
            end,
            recording,
        });
    }
}

impl Online {
    /// The next raid, if one has been handed out. Only once each.
    pub fn ticket(&self) -> Option<Ticket> {
        // The other thread holds it no longer than it takes to put one there.
        self.0.as_ref()?.ticket.lock().ok()?.take()
    }

    /// The server's version, if it does not go with this game. No raid is to begin then: what
    /// comes of it could never be counted there.
    pub fn apart(&self) -> Option<Version> {
        *self.0.as_ref()?.apart.lock().ok()?
    }

    /// Friends, notifications and the party. None without a server.
    pub fn people(&self) -> Option<&People> {
        Some(&self.0.as_ref()?.people)
    }

    fn say(&self, said: impl FnOnce() -> Said) {
        if let Some(Inside { say, .. }) = &self.0 {
            // There is nobody to tell if that thread has gone.
            let _ = say.send(said());
        }
    }

    /// The player goes into this raid. None if nobody wants to know.
    pub fn going(&self, raid: Uuid, locker: &Locker, character: &Character) -> Option<Going> {
        let data = self.0.as_ref().map(|_| data(locker, character))?;
        Some(Going { raid, data })
    }

    /// The same for a raid with others.
    pub fn join(&self, locker: &Locker, character: &Character, looks: Looks) -> Join {
        Join {
            data: data(locker, character),
            looks: looks.ids().map(String::from).into(),
        }
    }

    /// The player has this now.
    pub fn has(&self, locker: &Locker, character: &Character) {
        self.say(|| Said::Has(data(locker, character)));
    }
}
