//! A server of the web that is just large enough to try things with.

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;

pub struct Asked {
    /// Such as `GET /a/b`.
    pub what: String,
    pub query: String,
    /// By their names in small letters.
    pub head: BTreeMap<String, String>,
    pub body: String,
}

#[derive(Default)]
pub struct Reply {
    pub code: u16,
    pub to: Option<String>,
    pub body: Vec<u8>,
    /// Stop after so many bytes, as if the line was cut, or only pause for a while.
    pub cut: Option<usize>,
    pub pause: Option<usize>,
}

impl Reply {
    pub fn code(code: u16) -> Self {
        Self {
            code,
            ..Self::default()
        }
    }

    pub fn ok(body: impl Into<Vec<u8>>) -> Self {
        let body = body.into();
        Self {
            body,
            ..Self::code(200)
        }
    }

    pub fn to(address: String) -> Self {
        Self {
            to: Some(address),
            ..Self::code(302)
        }
    }
}

/// Answers everybody for as long as the test runs. Returns the address, without a slash.
pub fn serve(port: u16, answer: impl Fn(Asked) -> Reply + Send + Sync + 'static) -> String {
    let listener = TcpListener::bind(("127.0.0.1", port)).unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let answer = Arc::new(answer);
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let answer = Arc::clone(&answer);
            // Whoever is gone does not need an answer.
            std::thread::spawn(move || one(stream.unwrap(), &*answer).ok());
        }
    });
    address
}

fn one(mut stream: TcpStream, answer: &dyn Fn(Asked) -> Reply) -> std::io::Result<()> {
    let mut from = BufReader::new(stream.try_clone()?);
    let mut line = String::new();
    from.read_line(&mut line)?;
    let mut parts = line.split_whitespace();
    let how = parts.next().unwrap_or_default().to_owned();
    let path = parts.next().unwrap_or_default();
    let (path, query) = path.split_once('?').unwrap_or((path, ""));
    let mut head = BTreeMap::new();
    for line in from.by_ref().lines() {
        let line = line?;
        let Some((name, value)) = line.split_once(": ") else {
            break;
        };
        head.insert(name.to_lowercase(), value.to_owned());
    }
    let long = head
        .get("content-length")
        .and_then(|long| long.parse().ok());
    let mut body = vec![0; long.unwrap_or(0)];
    from.read_exact(&mut body)?;
    let reply = answer(Asked {
        what: format!("{how} {path}"),
        query: query.into(),
        head,
        body: String::from_utf8_lossy(&body).into_owned(),
    });
    let mut head = format!("HTTP/1.1 {} -\r\n", reply.code);
    if let Some(to) = reply.to {
        head += &format!("Location: {to}\r\n");
    }
    head += &format!(
        "Content-Length: {}\r\nConnection: close\r\n",
        reply.body.len()
    );
    head += "Content-Type: application/json\r\n\r\n";
    stream.write_all(head.as_bytes())?;
    if let Some(at) = reply.pause {
        stream.write_all(&reply.body[..at])?;
        std::thread::sleep(std::time::Duration::from_secs(5));
        return stream.write_all(&reply.body[at..]);
    }
    stream.write_all(&reply.body[..reply.cut.unwrap_or(reply.body.len())])
}
