//! Asking the server.

use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use anyhow::{Context, Result};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use ureq::Agent;
use ureq::http::{Method, Request};
use uuid::Uuid;

use super::connection::WebSocket;
use super::messages::{self, Account, Data, End, MOST_BYTES, Stands, Start, State, Ticket};
use super::people::{Answer as Told, Found, Wish, goes_in_a_name};
use super::version::Version;

/// How long anything may take.
const CONNECTS: Duration = Duration::from_secs(5);
const TAKES: Duration = Duration::from_secs(30);

/// Why there is no answer.
#[derive(Debug)]
pub enum Failed {
    /// It can be tried again later.
    Later(String),
    /// It says no, and will do so again.
    No(u16),
    /// It is of a version that this game does not go with.
    Apart(Version),
}

pub type Answer<T> = std::result::Result<T, Failed>;

/// Something about this computer is in the way, which may change.
fn here(error: anyhow::Error) -> Failed {
    Failed::Later(format!("{error:#}"))
}

/// Who the player is there. It is told to nobody else, and never logged.
#[derive(Clone, Serialize, Deserialize)]
struct Known {
    account: Uuid,
    token: String,
}

/// The server, once one is signed in there, for the others who talk to it as the same player.
#[derive(Clone, Default)]
pub struct SignedIn(Arc<Mutex<Option<Server>>>);

impl SignedIn {
    pub fn get(&self) -> Option<Server> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    pub fn set(&self, server: Option<Server>) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = server;
    }
}

#[derive(Clone)]
pub struct Server {
    address: String,
    agent: Agent,
    /// Accounts by the address of their server, so that none learns the token of another.
    path: PathBuf,
    known: Option<Known>,
}

impl Server {
    pub fn new(address: &str, path: PathBuf) -> Self {
        let config = Agent::config_builder()
            .http_status_as_error(false)
            .https_only(!address.starts_with("http://"))
            .max_redirects(0)
            // Nobody in between is to see the token.
            .proxy(None)
            .timeout_connect(Some(CONNECTS))
            .timeout_global(Some(TAKES))
            .user_agent(concat!("backup/", env!("CARGO_PKG_VERSION")))
            .build();
        let known = accounts(&path).remove(address);
        Self {
            address: address.into(),
            agent: config.new_agent(),
            path,
            known,
        }
    }

    fn ask<T: DeserializeOwned>(&self, how: Method, path: &str, body: Vec<u8>) -> Answer<T> {
        let address = format!("{}/{path}", self.address);
        let mut request = Request::builder().method(how).uri(address);
        if let Some(Known { token, .. }) = &self.known {
            request = request.header("authorization", format!("Bearer {token}"));
        }
        let request = request.body(body).map_err(|error| here(error.into()))?;
        let answer = self.agent.run(request);
        let mut answer = answer.map_err(|error| Failed::Later(error.to_string()))?;
        match answer.status().as_u16() {
            200..=299 => {}
            // It is busy, or broken.
            // Or it was updated a moment ago, which is found out the next time.
            code @ (408 | 426 | 429 | 500..=599) => {
                return Err(Failed::Later(format!("it says {code}")));
            }
            code => return Err(Failed::No(code)),
        }
        let body = answer.body_mut().with_config().limit(MOST_BYTES as u64);
        let body = body.read_to_vec().map_err(|error| here(error.into()))?;
        serde_json::from_slice(&body).map_err(|_| Failed::Later("it speaks nonsense".into()))
    }

    fn get<T: DeserializeOwned>(&self, path: &str) -> Answer<T> {
        let path = format!("{}/{path}", messages::VERSION);
        self.ask(Method::GET, &path, Vec::new())
    }

    fn post<T: DeserializeOwned>(&self, path: &str, body: Vec<u8>) -> Answer<T> {
        let path = format!("{}/{path}", messages::VERSION);
        self.ask(Method::POST, &path, body)
    }

    /// Whether it goes with this game, which comes before everything else.
    pub fn fits(&self) -> Answer<()> {
        let version = match self.ask::<String>(Method::GET, "version", Vec::new()) {
            Ok(text) => text
                .parse()
                .map_err(|_| Failed::Later("it speaks nonsense".into()))?,
            Err(Failed::No(404)) => Version::SILENT,
            Err(failed) => return Err(failed),
        };
        match Version::own().goes_with(version) {
            true => Ok(()),
            false => Err(Failed::Apart(version)),
        }
    }

    /// Become somebody there, unless the player is already.
    pub fn sign_in(&mut self) -> Answer<()> {
        if self.known.is_some() {
            return Ok(());
        }
        let Account { account, token } = self.post("accounts", Vec::new())?;
        let known = Known { account, token };
        let mut all = accounts(&self.path);
        all.insert(self.address.clone(), known.clone());
        write_secretly(&self.path, &all).map_err(here)?;
        self.known = Some(known);
        Ok(())
    }

    pub fn data(&self) -> Answer<Data> {
        self.get("me")
    }

    /// The next raid. It stays the same until it is begun.
    pub fn ticket(&self) -> Answer<Ticket> {
        self.post("raids", Vec::new())
    }

    /// May be said again.
    pub fn start(&self, raid: Uuid, start: &Start) -> Answer<State> {
        let body = serde_json::to_vec(start).map_err(|error| here(error.into()))?;
        let stands: Stands = self.post(&format!("raids/{raid}/start"), body)?;
        Ok(stands.state)
    }

    /// And so may this.
    pub fn end(&self, raid: Uuid, end: &End, recording: &[u8]) -> Answer<State> {
        let body = messages::write_end(end, recording).map_err(here)?;
        let stands: Stands = self.post(&format!("raids/{raid}/end"), body)?;
        Ok(stands.state)
    }

    /// Something about other people.
    pub fn wish(&self, wish: &Wish) -> Answer<Told> {
        let body = serde_json::to_vec(wish).map_err(|error| here(error.into()))?;
        self.post("people", body)
    }

    /// Those who are online and whose names begin like this.
    pub fn online(&self, name: &str) -> Answer<Vec<Found>> {
        let name: String = name.chars().filter(|one| goes_in_a_name(*one)).collect();
        self.get(&format!("people/online?name={name}"))
    }

    /// Open the lasting connection.
    pub fn connect(&self) -> Result<WebSocket> {
        let known = self.known.as_ref().context("nobody is signed in")?;
        let address = format!("{}/{}/live", self.address, messages::VERSION);
        WebSocket::open(&address, &known.token)
    }

    pub fn stands(&self, raid: Uuid) -> Answer<State> {
        let stands: Stands = self.get(&format!("raids/{raid}"))?;
        Ok(stands.state)
    }
}

/// A file that cannot be read is one with nobody in it. It is kept beside the new one.
fn accounts(path: &Path) -> BTreeMap<String, Known> {
    let Ok(text) = fs::read(path) else {
        return BTreeMap::new();
    };
    serde_json::from_slice(&text).unwrap_or_else(|_| {
        // Without its old name it is in nobody's way.
        let _ = fs::rename(path, path.with_extension("json.broken"));
        BTreeMap::new()
    })
}

/// Only the player can read it.
fn write_secretly(path: &Path, all: &BTreeMap<String, Known>) -> Result<()> {
    let new = path.with_extension("json.new");
    let written = || -> Result<()> {
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        // One that was left there could be open to others.
        let _ = fs::remove_file(&new);
        let mut options = fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let mut file = options.open(&new)?;
        file.write_all(&serde_json::to_vec_pretty(all)?)?;
        file.sync_all()?;
        Ok(fs::rename(&new, path)?)
    };
    written().with_context(|| format!("writing {}", path.display()))
}
