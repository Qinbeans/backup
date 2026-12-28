//! The thread that talks to the server, whenever there is one.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use uuid::Uuid;

use super::desk::{Desk, Right};
use super::messages::{Asks, Data, Home, Start, State, Ticket};
use super::post::data;
use super::server::{Failed, Server, SignedIn};
use super::version::Version;
use super::waiting::{Raid, Waiting};
use crate::logging::events;
use crate::storage::character::Sheet;
use crate::storage::stash::Locker;
use crate::trade::{Ask, Deal, Moved, Why, moved};

/// Until it is tried again after no answer: at first, and at most.
const SOON: Duration = Duration::from_secs(1);
const LATE: Duration = Duration::from_secs(10);
/// Until it is asked again what became of a raid, and how often.
const ASKS: Duration = Duration::from_millis(500);
const TIMES: u32 = 60;
/// Until it is asked again whether it has been updated.
const UPDATED: Duration = Duration::from_secs(30);
/// How much is asked for at once, and how long after the last time: whoever does a lot in a row
/// needs few questions for it.
const AT_ONCE: usize = 16;
const BETWEEN: Duration = Duration::from_millis(200);

const NOT_COUNTED: &str = "The server did not count that raid. You have what you had before it";
const BROUGHT: &str = "What you had on this computer is with the server now";

/// What it is told.
pub enum Word {
    /// What the player has now, and how often they had looked.
    Has(Data, u32),
    /// Have this done, which was asked for in this era.
    Asks(Ask, u32),
    Began(Uuid, Start),
    /// There is a new file.
    Kept,
}

pub struct Sender {
    pub server: Server,
    /// The same, for the others who talk to it.
    pub signed_in: SignedIn,
    pub waiting: Waiting,
    pub ticket: Arc<Mutex<Option<Ticket>>>,
    /// The server's version, while it does not go with this one.
    pub apart: Arc<Mutex<Option<Version>>>,
    pub desk: Desk,
    /// Where the player's files are.
    pub folder: PathBuf,
    /// What the player had before the first of `asks`, until it is known that they do.
    pub sees: Option<Data>,
    /// How often they had looked when they saw the last that is known here.
    pub looks: u32,
    /// What was done and has no answer, in its order.
    pub asks: Vec<Ask>,
    /// How many of those were sent, and may be done.
    pub tried: usize,
    pub began: Option<(Uuid, Start)>,
    /// Whether the game has only just been opened.
    pub is_new: bool,
    /// What the player is told if they do not have what they see.
    pub refused: Option<&'static str>,
}

/// Whether a raid's file is no longer needed.
enum Dealt {
    Done(State),
    Aside(String),
}

impl Sender {
    pub fn run(mut self, words: &Receiver<Word>) {
        let (mut wait, mut answered) = (Duration::ZERO, None);
        loop {
            let first = match wait {
                // There is nothing to do until something happens.
                Duration::MAX => words.recv().map_err(|_| RecvTimeoutError::Disconnected),
                wait => words.recv_timeout(wait),
            };
            match first {
                Ok(word) => self.hear(word),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return,
            }
            while let Ok(word) = words.try_recv() {
                self.hear(word);
            }
            match self.round() {
                Ok(()) => {
                    if answered != Some(true) {
                        tracing::info!(event = events::SERVER_REACHED);
                    }
                    (wait, answered) = (Duration::MAX, Some(true));
                }
                Err(Failed::Later(why)) => {
                    self.desk.lock().is_there = false;
                    match answered {
                        Some(false) => tracing::debug!(event = events::SERVER_LOST, why),
                        _ => tracing::info!(event = events::SERVER_LOST, why),
                    }
                    let longer = wait.checked_mul(2).unwrap_or(SOON);
                    (wait, answered) = (longer.clamp(SOON, LATE), Some(false));
                }
                Err(Failed::Apart(version)) => {
                    self.desk.lock().is_there = false;
                    if self.is_apart(Some(version)) {
                        tracing::warn!(event = events::SERVER_APART, server = %version);
                    }
                    self.signed_in.set(None);
                    (wait, answered) = (UPDATED, Some(false));
                }
                Err(Failed::No(code)) => {
                    self.desk.lock().is_there = false;
                    tracing::warn!(event = events::SERVER_LOST, why = "it says no", code);
                    // Somebody has to do something about it first.
                    (wait, answered) = (LATE, Some(false));
                }
            }
        }
    }

    /// Note it for the menus. Returns whether it is news.
    fn is_apart(&self, version: Option<Version>) -> bool {
        let mut known = self.apart.lock().unwrap_or_else(PoisonError::into_inner);
        std::mem::replace(&mut *known, version) != version
    }

    fn hear(&mut self, word: Word) {
        match word {
            Word::Has(data, looks) => {
                self.looks = looks;
                // Whatever was asked for before was seen by the player, too.
                if self.asks.is_empty() {
                    self.sees = Some(data);
                }
            }
            Word::Asks(ask, era) => self.hear_ask(ask, era),
            // While it goes on, things are neither here nor there.
            Word::Began(raid, start) => (self.began, self.sees) = (Some((raid, start)), None),
            // Its file says how it began, too. What the player has after it is still to come.
            Word::Kept => (self.began, self.sees) = (None, None),
        }
    }

    fn hear_ask(&mut self, ask: Ask, era: u32) {
        let mut desk = self.desk.lock();
        if desk.era != era {
            // Nothing of what it was done with is there any more.
            return;
        }
        // Only the last of many moves matters, unless the first may be done already.
        let is_free = self.asks.len() > self.tried;
        let last = self.asks.last_mut().filter(|_| is_free);
        let last = last.filter(|last| (&last.deal, &ask.deal) == (&Deal::Arrange, &Deal::Arrange));
        match last {
            Some(last) => {
                last.things = ask.things;
                desk.waits = desk.waits.saturating_sub(1);
            }
            None => self.asks.push(ask),
        }
    }

    /// Everything that there is to say, in the order in which it happened.
    fn round(&mut self) -> Result<(), Failed> {
        self.server.fits()?;
        // Whatever else it says to this game, it goes with it.
        self.is_apart(None);
        self.server.sign_in()?;
        self.signed_in.set(Some(self.server.clone()));
        let files = self.waiting.all();
        for path in files.map_err(|error| Failed::Later(format!("{error:#}")))? {
            self.send(&path)?;
        }
        if let Some((raid, start)) = &self.began {
            match self.server.start(*raid, start) {
                Ok(_) => {}
                // It is said again with the end, and answered then.
                Err(Failed::No(code)) => tracing::debug!(event = events::RAID_ANSWERED, code),
                Err(later) => return Err(later),
            }
            (self.began, self.is_new) = (None, false);
        }
        self.agree()?;
        self.settle()?;
        self.desk.lock().is_there = true;
        let ticket = self.server.ticket()?;
        *self.ticket.lock().unwrap_or_else(PoisonError::into_inner) = Some(ticket);
        Ok(())
    }

    fn send(&mut self, path: &Path) -> Result<(), Failed> {
        let here = |error: anyhow::Error| Failed::Later(format!("{error:#}"));
        let Some((raid, recording)) = Waiting::read(path).map_err(here)? else {
            tracing::warn!(event = events::RAID_SET_ASIDE, why = "it is broken");
            return self.waiting.set_aside(path).map_err(here);
        };
        match self.deal(&raid, &recording)? {
            Dealt::Done(state) => {
                tracing::info!(event = events::RAID_ANSWERED, id = %raid.raid, state = ?state);
                if state != State::Accepted {
                    self.refused = Some(NOT_COUNTED);
                } else {
                    return self.waiting.done(path).map_err(here);
                }
            }
            Dealt::Aside(why) => {
                self.refused = Some(NOT_COUNTED);
                tracing::warn!(event = events::RAID_SET_ASIDE, id = %raid.raid, why);
            }
        }
        self.waiting.set_aside(path).map_err(here)
    }

    fn deal(&self, raid: &Raid, recording: &[u8]) -> Result<Dealt, Failed> {
        let no = |code| Ok(Dealt::Aside(format!("it says {code}")));
        match self.server.start(raid.raid, &raid.start) {
            // Also if it was said before.
            Ok(_) => {}
            Err(Failed::No(code)) => return no(code),
            Err(later) => return Err(later),
        }
        let mut state = match self.server.end(raid.raid, &raid.end, recording) {
            Ok(state) => state,
            Err(Failed::No(code)) => return no(code),
            Err(later) => return Err(later),
        };
        for _ in 0..TIMES {
            if matches!(state, State::Accepted | State::Refused) {
                return Ok(Dealt::Done(state));
            }
            std::thread::sleep(ASKS);
            state = self.server.stands(raid.raid)?;
        }
        Err(Failed::Later("it takes its time".into()))
    }

    /// See whether the player has what they see. If not, that is put right.
    fn agree(&mut self) -> Result<(), Failed> {
        let Some(sees) = self.sees.clone() else {
            return Ok(());
        };
        let mut home = self.server.home()?;
        if let Some(raid) = home.raid.filter(|_| self.is_new) {
            // The game ended in the middle of it, and nobody will ever tell of its end.
            self.server.abandon(raid)?;
            home = self.server.home()?;
        }
        self.is_new = false;
        if let Some(kept) = home.brings.then(|| self.kept()).flatten() {
            let home = self.server.bring(&kept)?;
            self.put_right(home, Some(BROUGHT));
            return Ok(());
        }
        let there = &home.data;
        let is_like = (there.money, &there.made) == (sees.money, &sees.made)
            && (there.person.experience, there.person.stats)
                == (sees.person.experience, sees.person.stats);
        if !is_like || moved(&there.things, &sees.things) != Moved::Same {
            let says = self.refused.take();
            self.put_right(home, says);
            return Ok(());
        }
        if there.mark() != sees.mark() {
            // Things were moved just before the game was closed.
            let ask = Ask {
                id: Uuid::new_v4(),
                on: there.mark(),
                deal: Deal::Arrange,
                things: sees.things,
            };
            self.asks.insert(0, ask);
            self.desk.lock().waits += 1;
        }
        (self.sees, self.refused) = (None, None);
        Ok(())
    }

    /// Have everything done that the player did.
    fn settle(&mut self) -> Result<(), Failed> {
        while !self.asks.is_empty() {
            let many = self.asks.len().min(AT_ONCE);
            self.tried = self.tried.max(many);
            let asks = Asks {
                asks: self.asks[..many].to_vec(),
            };
            let refused = match self.server.settle(&asks) {
                Ok(answered) => answered.refused,
                Err(Failed::No(code)) => {
                    tracing::warn!(event = events::DEAL_REFUSED, code);
                    Some((Why::Impossible, self.server.home()?))
                }
                Err(later) => return Err(later),
            };
            if let Some((why, home)) = refused {
                tracing::warn!(event = events::DEAL_REFUSED, why = ?why);
                self.put_right(home, Some(why.taken_back()));
                return Ok(());
            }
            self.asks.drain(..many);
            self.tried -= many;
            let mut desk = self.desk.lock();
            desk.waits = desk.waits.saturating_sub(many);
            drop(desk);
            if !self.asks.is_empty() {
                std::thread::sleep(BETWEEN);
            }
        }
        if self.sees.is_none() {
            let mut desk = self.desk.lock();
            // Unless something else has been seen since.
            desk.is_agreed = desk.sees.is_some() && desk.looks == self.looks;
        }
        Ok(())
    }

    fn put_right(&mut self, home: Home, says: Option<&'static str>) {
        tracing::info!(event = events::DATA_DIFFERS, says);
        self.asks.clear();
        (self.tried, self.sees, self.refused) = (0, None, None);
        self.desk.put_right(Right { home, says });
    }

    /// What somebody had on this computer without signing in, if there ever was anything. It
    /// stays there.
    fn kept(&self) -> Option<Data> {
        let path = self.folder.join("stash.json");
        let locker = path.exists().then(|| Locker::at(path))?.ok()?;
        let sheet = Sheet::at(self.folder.join("character.json"));
        Some(data(&locker, &sheet.character))
    }
}
