//! Asking the server.

use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use serde::de::DeserializeOwned;
use ureq::Agent;
use ureq::http::{Method, Request};
use uuid::Uuid;

use super::account::Known;
use super::connection::WebSocket;
use super::launcher::Launcher;
use super::live::Join;
use super::messages::{
    self, Account, Answered, Asks, Data, End, Home, MOST_BYTES, Session, Stands, Start, State,
    Ticket, Traded,
};
use super::people::{Answer as Told, Found, Wish, goes_in_a_name};
use super::version::Version;
use crate::trade::market::Bid;

/// How long anything may take.
const CONNECTS: Duration = Duration::from_secs(5);
const TAKES: Duration = Duration::from_secs(30);

/// So long before a session runs out there is a new one.
const EARLY: Duration = Duration::from_secs(300);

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

/// What everybody has who talks to the server as the same player.
type Shared<T> = Arc<Mutex<T>>;

fn lock<T>(shared: &Shared<T>) -> MutexGuard<'_, T> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Who the player is there.
#[derive(Clone)]
pub enum Who {
    /// Whoever has an account of this computer alone, in this file.
    Here { path: PathBuf, known: Option<Known> },
    /// Whoever has signed in with the launcher, for as long as the session lasts.
    SignedIn {
        launcher: Shared<Launcher>,
        session: Shared<Option<(Session, Instant)>>,
    },
}

impl Who {
    pub fn here(path: PathBuf) -> Self {
        Self::Here { path, known: None }
    }

    pub fn signed_in(launcher: Launcher) -> Self {
        let launcher = Arc::new(Mutex::new(launcher));
        let session = Arc::default();
        Self::SignedIn { launcher, session }
    }

    fn token(&self) -> Option<String> {
        match self {
            Self::Here { known, .. } => known.as_ref().map(|known| known.token.clone()),
            Self::SignedIn { session, .. } => {
                let session = lock(session);
                session.as_ref().map(|(session, _)| session.token.clone())
            }
        }
    }

    /// The server does not know them any more. Returns whether they can come in again.
    fn is_out(&self) -> bool {
        match self {
            Self::Here { .. } => false,
            Self::SignedIn { session, .. } => {
                lock(session).take();
                true
            }
        }
    }
}

/// Whether there is still enough of it for all that is said at once.
fn lasts((session, since): &(Session, Instant)) -> bool {
    let all = Duration::from_secs(session.lasts.into());
    since.elapsed() + EARLY.min(all / 2) < all
}

/// The server, once one is signed in there, for the others who talk to it as the same player.
#[derive(Clone, Default)]
pub struct SignedIn(Shared<Option<Server>>);

impl SignedIn {
    pub fn get(&self) -> Option<Server> {
        lock(&self.0).clone()
    }

    pub fn set(&self, server: Option<Server>) {
        *lock(&self.0) = server;
    }
}

#[derive(Clone)]
pub struct Server {
    address: String,
    agent: Agent,
    who: Who,
}

impl Server {
    pub fn new(address: &str, who: Who) -> Self {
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
        Self {
            address: address.into(),
            agent: config.new_agent(),
            who,
        }
    }

    fn ask<T: DeserializeOwned>(&self, how: Method, path: &str, body: Vec<u8>) -> Answer<T> {
        let address = format!("{}/{path}", self.address);
        let mut request = Request::builder().method(how).uri(address);
        if let Some(token) = self.who.token() {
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
            // It ran out, or is not known any more. There is a new one the next time.
            401 if self.who.is_out() => {
                return Err(Failed::Later("the session is over".into()));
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
        match &mut self.who {
            Who::Here { known: Some(_), .. } => Ok(()),
            Who::Here { path, known } => {
                // Only whoever has none gets a new one, and not whoever's cannot be read now.
                *known = Known::read(path, &self.address).map_err(here)?;
                if known.is_some() {
                    return Ok(());
                }
                let Account { account, token } = self.post("accounts", Vec::new())?;
                let new = Known { account, token };
                if let Who::Here { path, known } = &mut self.who {
                    new.keep(path, &self.address).map_err(here)?;
                    *known = Some(new);
                }
                Ok(())
            }
            Who::SignedIn { launcher, session } => {
                // The old one can still be used while the launcher takes its time.
                if !lock(session).as_ref().is_some_and(lasts) {
                    let new = lock(launcher).session().map(|new| (new, Instant::now()));
                    let new = new.ok_or(Failed::Later("the launcher has no session".into()))?;
                    *lock(session) = Some(new);
                }
                Ok(())
            }
        }
    }

    pub fn data(&self) -> Answer<Data> {
        self.get("me")
    }

    /// The same, with whatever else is to be known at home.
    pub fn home(&self) -> Answer<Home> {
        self.get("home")
    }

    /// Have these done. May be said again.
    pub fn settle(&self, asks: &Asks) -> Answer<Answered> {
        let body = serde_json::to_vec(asks).map_err(|error| here(error.into()))?;
        self.post("home", body)
    }

    /// Buy from others and sell to them. May be said again.
    pub fn trade(&self, bid: &Bid) -> Answer<Traded> {
        let body = serde_json::to_vec(bid).map_err(|error| here(error.into()))?;
        self.post("market", body)
    }

    /// Have this from now on, which only some may, and once.
    pub fn bring(&self, data: &Data) -> Answer<Home> {
        let body = serde_json::to_vec(data).map_err(|error| here(error.into()))?;
        self.post("home/bring", body)
    }

    /// Nobody is in this raid any more, and nothing is known of its end. May be said again.
    pub fn abandon(&self, raid: Uuid) -> Answer<State> {
        let stands: Stands = self.post(&format!("raids/{raid}/abandon"), Vec::new())?;
        Ok(stands.state)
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

    /// Go into the raid that the party was called to. May be said again.
    pub fn join(&self, raid: Uuid, join: &Join) -> Answer<Told> {
        let body = serde_json::to_vec(join).map_err(|error| here(error.into()))?;
        self.post(&format!("live/{raid}/join"), body)
    }

    /// Give that raid up.
    pub fn leave(&self, raid: Uuid) -> Answer<Told> {
        self.post(&format!("live/{raid}/leave"), Vec::new())
    }

    /// Those who are online and have this in their names.
    pub fn online(&self, name: &str) -> Answer<Vec<Found>> {
        let name: String = name.chars().filter(|one| goes_in_a_name(*one)).collect();
        self.get(&format!("people/online?name={name}"))
    }

    /// Open the lasting connection.
    pub fn connect(&self) -> Result<WebSocket> {
        let token = self.who.token().context("nobody is signed in")?;
        let address = format!("{}/{}/live", self.address, messages::VERSION);
        WebSocket::open(&address, &token)
    }

    pub fn stands(&self, raid: Uuid) -> Answer<State> {
        let stands: Stands = self.get(&format!("raids/{raid}"))?;
        Ok(stands.state)
    }
}

#[cfg(test)]
mod tests {
    use std::io::{BufRead, BufReader, Read, Write, pipe};
    use std::net::TcpListener;

    use super::*;
    use crate::online::launcher::Tells;

    /// Answers the first who asks with this, and returns the token they had.
    fn answer(server: &TcpListener, code: &str, body: &str) -> String {
        let (mut stream, _) = server.accept().unwrap();
        let mut lines = BufReader::new(stream.try_clone().unwrap()).lines();
        let head: Vec<String> = (lines.by_ref().map(Result::unwrap))
            .take_while(|line| !line.is_empty())
            .collect();
        let long = body.len();
        write!(
            stream,
            "HTTP/1.1 {code} -\r\ncontent-length: {long}\r\nconnection: close\r\n\r\n{body}"
        )
        .unwrap();
        let token = head
            .iter()
            .find_map(|line| line.strip_prefix("authorization: Bearer "));
        token.unwrap_or_default().into()
    }

    #[test]
    fn when_a_session_is_over_the_launcher_is_asked_for_another() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        let (from, mut tell) = pipe().unwrap();
        let (mut asked, to) = pipe().unwrap();
        let launcher = Launcher::between(BufReader::new(from), to).unwrap();
        let mut server = Server::new(&address, Who::signed_in(launcher));

        let launcher = std::thread::spawn(move || {
            for (token, lasts) in [("one", 3600), ("two", 0), ("three", 3600)] {
                let mut question = [0; "\n{\"backup\":\"session\"}\n".len()];
                asked.read_exact(&mut question).unwrap();
                let token = token.into();
                let session = Session { token, lasts };
                Tells::Session(session).write(&mut tell).unwrap();
            }
        });
        let there = std::thread::spawn(move || {
            [("401", "{}"), ("200", "[]"), ("200", "[]")].map(|(c, b)| answer(&listener, c, b))
        });

        server.sign_in().unwrap();
        // It is still good, so nobody is asked again.
        server.sign_in().unwrap();
        // Not a no: whatever was to be said is said again.
        let gone = server.get::<Vec<u8>>("me");
        assert!(matches!(gone, Err(Failed::Later(_))), "{gone:?}");
        server.sign_in().unwrap();
        assert!(server.get::<Vec<u8>>("me").is_ok());
        // This one ran out by itself.
        server.sign_in().unwrap();
        assert!(server.get::<Vec<u8>>("me").is_ok());
        launcher.join().unwrap();
        assert_eq!(there.join().unwrap(), ["one", "two", "three"]);
    }

    /// Nobody answers here, so whoever asks for a new account fails in another way.
    #[test]
    fn nobody_gets_a_new_account_while_the_old_one_cannot_be_read() {
        use crate::storage::file::tests::Kept;

        let address = "http://127.0.0.1:1";
        let known = r#"{"account": "67e55044-10b1-426f-9247-bb680e5fe0c8", "token": "one"}"#;
        let kept = Kept::new("account.json", &format!(r#"{{"{address}": {known}}}"#));
        let held = kept.make_unreadable();
        let mut server = Server::new(address, Who::here(kept.path()));
        let failed = server.sign_in();
        assert!(
            matches!(&failed, Err(Failed::Later(why)) if why.starts_with("reading ")),
            "{failed:?}"
        );
        drop(held);
        server.sign_in().unwrap();
        assert_eq!(server.who.token().as_deref(), Some("one"));
    }
}
