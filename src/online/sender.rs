//! The thread that talks to the server, whenever there is one.

use std::path::Path;
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use uuid::Uuid;

use super::messages::{Data, Start, State, Ticket};
use super::server::{Failed, Server, SignedIn};
use super::things::Contents;
use super::version::Version;
use super::waiting::{Raid, Waiting};
use crate::logging::events;

/// Until it is tried again after no answer: at first, and at most.
const SOON: Duration = Duration::from_secs(5);
const LATE: Duration = Duration::from_secs(300);
/// Until it is asked again what became of a raid, and how often.
const ASKS: Duration = Duration::from_millis(500);
const TIMES: u32 = 60;
/// Until it is asked again whether it has been updated.
const UPDATED: Duration = Duration::from_secs(30);

/// What it is told.
pub enum Word {
    /// What the player has now.
    Has(Data),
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
    /// What the player has, as far as is known here.
    pub has: Option<Data>,
    pub began: Option<(Uuid, Start)>,
    /// The last difference, so that it is only logged once.
    pub differs: Option<String>,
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
                    if answered != Some(false) {
                        tracing::info!(event = events::SERVER_LOST, why);
                    }
                    let longer = wait.checked_mul(2).unwrap_or(SOON);
                    (wait, answered) = (longer.clamp(SOON, LATE), Some(false));
                }
                Err(Failed::Apart(version)) => {
                    if self.is_apart(Some(version)) {
                        tracing::warn!(event = events::SERVER_APART, server = %version);
                    }
                    self.signed_in.set(None);
                    (wait, answered) = (UPDATED, Some(false));
                }
                Err(Failed::No(code)) => {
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
            Word::Has(data) => self.has = Some(data),
            Word::Began(raid, start) => {
                self.has = Some(start.data.clone());
                self.began = Some((raid, start));
            }
            // Its file says how it began, too. What the player has after it is still to come.
            Word::Kept => (self.began, self.has) = (None, None),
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
            self.began = None;
        }
        // While a raid goes on, things are neither here nor there.
        self.compare()?;
        let ticket = self.server.ticket()?;
        *self.ticket.lock().unwrap_or_else(PoisonError::into_inner) = Some(ticket);
        Ok(())
    }

    fn send(&self, path: &Path) -> Result<(), Failed> {
        let here = |error: anyhow::Error| Failed::Later(format!("{error:#}"));
        let Some((raid, recording)) = Waiting::read(path).map_err(here)? else {
            tracing::warn!(event = events::RAID_SET_ASIDE, why = "it is broken");
            return self.waiting.set_aside(path).map_err(here);
        };
        match self.deal(&raid, &recording)? {
            Dealt::Done(state) => {
                tracing::info!(event = events::RAID_ANSWERED, id = %raid.raid, state = ?state);
                if state == State::Accepted {
                    return self.waiting.done(path).map_err(here);
                }
            }
            Dealt::Aside(why) => {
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

    /// Say where the server knows of something else than there is here. What the player has
    /// stays as it is.
    fn compare(&mut self) -> Result<(), Failed> {
        let there = self.server.data()?;
        let Some(here) = &self.has else {
            return Ok(());
        };
        let things = Contents::of(&here.things).beyond(&Contents::of(&there.things));
        let money = i64::from(here.money) - i64::from(there.money);
        let experience = i64::from(here.person.experience) - i64::from(there.person.experience);
        let differs = (!things.is_empty() || money != 0 || experience != 0)
            .then(|| format!("money {money:+}, experience {experience:+}, things {things:?}"));
        if differs != self.differs {
            match &differs {
                Some(here) => tracing::warn!(event = events::DATA_DIFFERS, here),
                None => tracing::info!(event = events::DATA_DIFFERS, here = "no longer"),
            }
            self.differs = differs;
        }
        Ok(())
    }
}
