//! Asking the game's server, for as much as concerns the launcher.

use anyhow::{Context, Result, anyhow, bail};
use backup::online::messages::{self, Session, SignIn, SignedIn};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use ureq::http::{Method, Request};

use crate::web;

const MOST: u64 = 1 << 20;

/// Why there is no session.
#[derive(Debug)]
pub enum Failed {
    /// The pass is not good any more: one has to sign in again.
    Out,
    /// It may work later.
    Later(anyhow::Error),
}

/// What waits for somebody in the game.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct News {
    pub friends: usize,
    pub notifications: usize,
}

/// As much as is read here of what the server tells about others.
#[derive(Deserialize)]
struct People {
    #[serde(default)]
    friends: Vec<Friend>,
    #[serde(default)]
    notices: Vec<serde::de::IgnoredAny>,
}

#[derive(Deserialize)]
struct Friend {
    /// Where they are, if they are online.
    #[serde(default)]
    at: Option<String>,
}

#[derive(Clone)]
pub struct Server(String);

struct Answer {
    code: u16,
    body: Vec<u8>,
}

impl Answer {
    fn read<T: DeserializeOwned>(&self) -> Result<T> {
        match self.code {
            200 => serde_json::from_slice(&self.body).context("The server speaks nonsense"),
            code => bail!("The server says {code}"),
        }
    }
}

impl Server {
    pub fn new(address: &str) -> Self {
        Self(address.into())
    }

    fn ask(&self, how: Method, path: &str, who: Asks, body: Vec<u8>) -> Result<Answer> {
        let address = format!("{}/{}/{path}", self.0, messages::VERSION);
        let mut request = Request::builder().method(how).uri(address);
        if let Some(token) = who.token {
            request = request.header("authorization", format!("Bearer {token}"));
        }
        let request = request.header("content-type", "application/json");
        let agent = web::agent(&self.0, who.agent, 0);
        let answer = agent.run(request.body(body)?);
        let mut answer = answer.context("The server could not be reached")?;
        let code = answer.status().as_u16();
        let body = answer.body_mut().with_config().limit(MOST).read_to_vec();
        let body = body.context("The server could not be reached")?;
        Ok(Answer { code, body })
    }

    pub fn sign_in(&self, asks: &SignIn) -> Result<SignedIn> {
        let body = serde_json::to_vec(asks)?;
        let answer = self.ask(Method::POST, "sign_in", Asks::nobody(), body)?;
        match answer.code {
            401 | 403 => bail!("The server does not let you in"),
            _ => answer.read(),
        }
    }

    pub fn session(&self, pass: &str) -> Result<Session, Failed> {
        let answer = self.ask(Method::POST, "sessions", Asks::with(pass), Vec::new());
        let answer = answer.map_err(Failed::Later)?;
        match answer.code {
            401 => Err(Failed::Out),
            _ => answer.read().map_err(Failed::Later),
        }
    }

    /// The pass and all of its sessions are worth nothing after this.
    pub fn sign_out(&self, pass: &str) -> Result<()> {
        let answer = self.ask(Method::DELETE, "sessions", Asks::with(pass), Vec::new())?;
        match answer.code {
            200..=299 | 401 => Ok(()),
            code => Err(anyhow!("The server says {code}")),
        }
    }

    /// `game` is the version that is here: if it is too old for the server, it is told nothing.
    pub fn news(&self, session: &str, game: &str) -> Result<News> {
        let agent = &format!("backup/{game}");
        let token = Some(session);
        let answer = self.ask(Method::GET, "people", Asks { token, agent }, Vec::new())?;
        let People { friends, notices } = answer.read()?;
        Ok(News {
            friends: friends.iter().filter(|friend| friend.at.is_some()).count(),
            notifications: notices.len(),
        })
    }
}

struct Asks<'a> {
    token: Option<&'a str>,
    agent: &'a str,
}

impl<'a> Asks<'a> {
    fn nobody() -> Self {
        let agent = web::LAUNCHER;
        Self { token: None, agent }
    }

    fn with(token: &'a str) -> Self {
        let token = Some(token);
        Self {
            token,
            ..Self::nobody()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn friends_count_while_they_are_online() {
        let told = r#"{"name":"Ann","hides":false,"blocked":[],"party":null,
            "friends":[{"name":"Ben","at":"raid"},{"name":"Cat","at":null}],
            "notices":[{"id":"x","from":"Dan","matter":"friend","seen":true}]}"#;
        let People { friends, notices } = serde_json::from_str(told).unwrap();
        let online = friends.iter().filter(|friend| friend.at.is_some());
        assert_eq!((online.count(), notices.len()), (1, 1));
    }
}
