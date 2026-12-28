//! Where the browser brings the answer: an address that only this computer can reach, for as long
//! as somebody signs in.

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, ErrorKind, Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, anyhow, bail};
use openidconnect::url::Url;

use crate::release::Stopped;

/// The provider has to know the address beforehand, and not all of them take any port. If the
/// first is in use, it is the next.
pub const PORTS: [u16; 3] = [47810, 47811, 47812];
const PATH: &str = "/signed-in";

/// How long somebody may take to sign in.
const WAITS: Duration = Duration::from_secs(600);
/// How long a browser may take to say what it wants, and how much.
const ASKS: Duration = Duration::from_secs(2);
const MOST: u64 = 1 << 14;

pub struct Listener {
    listener: TcpListener,
    pub address: String,
}

impl Listener {
    pub fn open(ports: &[u16]) -> Result<Self> {
        let mut open = ports.iter().filter_map(|port| {
            let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, *port)).ok()?;
            listener.set_nonblocking(true).ok()?;
            Some(listener)
        });
        let listener = open.next();
        let listener = listener.context("Other programs use the ports for signing in")?;
        let port = listener.local_addr()?.port();
        Ok(Self {
            listener,
            address: format!("http://127.0.0.1:{port}{PATH}"),
        })
    }

    /// Wait for the code that belongs to this state. Whatever else is asked for here, by any other
    /// page or program, changes nothing.
    pub fn code(&self, state: &str, issuer: &str, cancel: &AtomicBool) -> Result<String, Stopped> {
        let since = Instant::now();
        loop {
            if cancel.load(Ordering::Relaxed) {
                return Err(Stopped::Cancelled);
            }
            if since.elapsed() > WAITS {
                return Err(anyhow!("Nobody has signed in").into());
            }
            let stream = match self.listener.accept() {
                Ok((stream, _)) => stream,
                Err(error) if error.kind() == ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(50));
                    continue;
                }
                Err(error) => return Err(error.into()),
            };
            if let Some(answer) = answer(stream, state, issuer) {
                return Ok(answer?);
            }
        }
    }
}

/// None if it was not the answer that is waited for.
fn answer(mut stream: TcpStream, state: &str, issuer: &str) -> Option<Result<String>> {
    // On some systems it would not wait either.
    stream.set_nonblocking(false).ok()?;
    stream.set_read_timeout(Some(ASKS)).ok()?;
    stream.set_write_timeout(Some(ASKS)).ok()?;
    let mut lines = BufReader::new((&stream).take(MOST)).lines();
    let first = lines.next()?.ok()?;
    // Some browsers mind if nobody listens to the end.
    lines
        .map_while(Result::ok)
        .take_while(|line| !line.is_empty())
        .for_each(drop);
    let code = read(&first, state, issuer);
    let (status, title, words) = match &code {
        None => ("404 Not Found", "NOTHING HERE", ""),
        Some(Ok(_)) => (
            "200 OK",
            "SIGNED IN",
            "Go back to the launcher. You can close this page.",
        ),
        Some(Err(_)) => (
            "200 OK",
            "NOT SIGNED IN",
            "Go back to the launcher and try again.",
        ),
    };
    let page = include_str!("page.html")
        .replace("TITLE", title)
        .replace("WORDS", words);
    let long = page.len();
    // Whether the page is shown does not matter for signing in.
    let _ = write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {long}\r\n\
         Cache-Control: no-store\r\nReferrer-Policy: no-referrer\r\nConnection: close\r\n\r\n{page}"
    );
    code
}

fn read(first: &str, state: &str, issuer: &str) -> Option<Result<String>> {
    let path = first.strip_prefix("GET ")?.split(' ').next()?;
    let url = Url::parse("http://127.0.0.1").ok()?.join(path).ok()?;
    if url.path() != PATH {
        return None;
    }
    let said: BTreeMap<_, _> = url.query_pairs().collect();
    // Only the provider knows it, as it was in what we asked.
    if said.get("state").map(AsRef::as_ref) != Some(state) {
        return None;
    }
    let read = || {
        // Some say who they are, so that nobody mixes up two providers.
        if said.get("iss").is_some_and(|iss| iss != issuer) {
            bail!("Somebody else has answered");
        }
        if let Some(error) = said.get("error") {
            let more = said.get("error_description").map_or("", AsRef::as_ref);
            return Err(anyhow!("{error}: {more}").context("Signing in was refused"));
        }
        let code = said.get("code").context("Signing in was refused")?;
        Ok(code.to_string())
    };
    Some(read())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_answer_to_our_question_counts() {
        let read = |line: &str| read(line, "s1", "https://id.example.org/");
        let code = read("GET /signed-in?code=a%2Bb&state=s1 HTTP/1.1");
        assert_eq!(code.unwrap().unwrap(), "a+b");
        for other in [
            "GET /signed-in?code=a&state=s2 HTTP/1.1",
            "GET /signed-in?code=a HTTP/1.1",
            "GET /favicon.ico?state=s1 HTTP/1.1",
            "POST /signed-in?code=a&state=s1 HTTP/1.1",
            "",
        ] {
            assert!(read(other).is_none(), "{other}");
        }
        for no in [
            "GET /signed-in?error=access_denied&state=s1 HTTP/1.1",
            "GET /signed-in?state=s1 HTTP/1.1",
            "GET /signed-in?code=a&state=s1&iss=https%3A%2F%2Fexample.org HTTP/1.1",
        ] {
            assert!(read(no).unwrap().is_err(), "{no}");
        }
    }
}
