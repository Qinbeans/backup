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
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct News {
    /// Who are online.
    pub friends: usize,
    pub notifications: usize,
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

    fn ask(&self, how: Method, path: &str, token: Option<&str>, body: Vec<u8>) -> Result<Answer> {
        let address = format!("{}/{}/{path}", self.0, messages::VERSION);
        let mut request = Request::builder().method(how).uri(address);
        if let Some(token) = token {
            request = request.header("authorization", format!("Bearer {token}"));
        }
        let request = request.header("content-type", "application/json");
        let agent = web::agent(&self.0, 0);
        let answer = agent.run(request.body(body)?);
        let mut answer = answer.context("The server could not be reached")?;
        let code = answer.status().as_u16();
        let body = answer.body_mut().with_config().limit(MOST).read_to_vec();
        let body = body.context("The server could not be reached")?;
        Ok(Answer { code, body })
    }

    pub fn sign_in(&self, asks: &SignIn) -> Result<SignedIn> {
        let body = serde_json::to_vec(asks)?;
        let answer = self.ask(Method::POST, "sign_in", None, body)?;
        match answer.code {
            401 | 403 => bail!("The server does not let you in"),
            _ => answer.read(),
        }
    }

    pub fn session(&self, pass: &str) -> Result<Session, Failed> {
        let answer = self.ask(Method::POST, "sessions", Some(pass), Vec::new());
        let answer = answer.map_err(Failed::Later)?;
        match answer.code {
            401 => Err(Failed::Out),
            _ => answer.read().map_err(Failed::Later),
        }
    }

    /// The pass and all of its sessions are worth nothing after this.
    pub fn sign_out(&self, pass: &str) -> Result<()> {
        let answer = self.ask(Method::DELETE, "sessions", Some(pass), Vec::new())?;
        match answer.code {
            200..=299 | 401 => Ok(()),
            code => Err(anyhow!("The server says {code}")),
        }
    }

    pub fn news(&self, session: &str) -> Result<News> {
        let path = "people/counts";
        self.ask(Method::GET, path, Some(session), Vec::new())?
            .read()
    }
}
