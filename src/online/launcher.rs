//! What the game and the launcher say to each other: lines of JSON, on the standard input and
//! output of the game. Nobody else sees those, unlike a command line, a variable or a file.
//!
//! The game asks, and the launcher answers. So the game only ever has a session that runs out
//! soon, and what new ones are made with never leaves the launcher.

use std::io::{BufRead, BufReader, Write, stdin, stdout};
use std::sync::mpsc::{Receiver, channel};
use std::thread::Builder;
use std::time::Duration;

use anyhow::Result;
use serde::{Deserialize, Serialize};

use super::messages::Session;

/// The game is started with this if there is a launcher to ask.
pub const FLAG: &str = "--from-launcher";
/// And with this to open Messages at once.
pub const MESSAGES: &str = "--messages";

/// How long the launcher may take. It has to ask the server.
const ANSWERS: Duration = Duration::from_secs(40);

/// What the game asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Asks {
    /// A session that is good for some time.
    Session,
}

/// What the launcher answers.
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tells {
    Session(Session),
    /// There is none, such as without a connection. It can be asked for again.
    Nothing,
}

/// The engine writes to the same place, so ours have a name.
#[derive(Serialize, Deserialize)]
struct Line {
    backup: Asks,
}

impl Asks {
    /// None if the line is about something else.
    pub fn read(line: &str) -> Option<Self> {
        let line: Line = serde_json::from_str(line.trim()).ok()?;
        Some(line.backup)
    }

    pub fn write(self, to: &mut impl Write) -> Result<()> {
        let line = serde_json::to_string(&Line { backup: self })?;
        // The engine may have stopped in the middle of a line.
        to.write_all(format!("\n{line}\n").as_bytes())?;
        Ok(to.flush()?)
    }
}

impl Tells {
    pub fn write(&self, to: &mut impl Write) -> Result<()> {
        let line = serde_json::to_string(self)?;
        to.write_all(format!("{line}\n").as_bytes())?;
        Ok(to.flush()?)
    }
}

/// The game's end of it.
pub struct Launcher {
    asks: Box<dyn Write + Send>,
    told: Receiver<Tells>,
}

impl Launcher {
    pub fn open() -> Result<Self> {
        Self::between(BufReader::new(stdin()), stdout())
    }

    pub(super) fn between(
        from: impl BufRead + Send + 'static,
        to: impl Write + Send + 'static,
    ) -> Result<Self> {
        let (tell, told) = channel();
        // It waits for as long as the game runs, and ends with it.
        Builder::new().name("launcher".into()).spawn(move || {
            for line in from.lines().map_while(Result::ok) {
                let Ok(tells) = serde_json::from_str(&line) else {
                    continue;
                };
                if tell.send(tells).is_err() {
                    return;
                }
            }
        })?;
        Ok(Self {
            asks: Box::new(to),
            told,
        })
    }

    /// Ask for a session, and wait for it. None if there is none now.
    pub fn session(&mut self) -> Option<Session> {
        // What came too late the last time may have run out by now.
        while self.told.try_recv().is_ok() {}
        Asks::Session.write(&mut self.asks).ok()?;
        match self.told.recv_timeout(ANSWERS).ok()? {
            Tells::Session(session) => Some(session),
            Tells::Nothing => None,
        }
    }
}

#[cfg(test)]
pub(super) mod tests {
    use std::net::{TcpListener, TcpStream};

    use super::*;

    /// What is written to the second can be read from the first. Rust has its own only from 1.87 on.
    pub fn pipe() -> (TcpStream, TcpStream) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let to = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        (listener.accept().unwrap().0, to)
    }

    #[test]
    fn the_launcher_answers_every_question() {
        let (from, mut tell) = pipe();
        let (asked, to) = pipe();
        let mut game = Launcher::between(BufReader::new(from), to).unwrap();
        let launcher = std::thread::spawn(move || {
            let mut lines = BufReader::new(asked).lines().map(Result::unwrap);
            let mut next = || lines.by_ref().find_map(|line| Asks::read(&line));
            assert_eq!(next(), Some(Asks::Session));
            writeln!(tell, "what is this").unwrap();
            let token = "abc".into();
            let session = Session { token, lasts: 60 };
            Tells::Session(session).write(&mut tell).unwrap();
            assert_eq!(next(), Some(Asks::Session));
            Tells::Nothing.write(&mut tell).unwrap();
        });
        assert!(game.session().is_some_and(|session| session.token == "abc"));
        assert!(game.session().is_none());
        launcher.join().unwrap();
        // It has gone, and nobody waits for it.
        assert!(game.session().is_none());
    }

    #[test]
    fn what_the_engine_writes_is_no_question() {
        for line in ["", "INFO: TIMER: ready", "{}", "3", r#"{"backup":"stash"}"#] {
            assert_eq!(Asks::read(line), None, "{line}");
        }
        assert_eq!(Asks::read(r#"{"backup":"session"}"#), Some(Asks::Session));
    }
}
