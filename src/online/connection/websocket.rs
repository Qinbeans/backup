//! A WebSocket, over the same way as everything else that is asked of the server.

use std::io::ErrorKind;
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

use anyhow::{Context, Result, bail};
use tungstenite::client::{IntoClientRequest, client_with_config};
use tungstenite::client_tls_with_config;
use tungstenite::handshake::HandshakeError;
use tungstenite::http::HeaderValue;
use tungstenite::http::header::{AUTHORIZATION, USER_AGENT};
use tungstenite::protocol::WebSocketConfig;
use tungstenite::stream::MaybeTlsStream;
use tungstenite::{Error, Message};

use super::{Carrier, Frame};
use crate::online::messages::MOST_BYTES;

/// How long it may take to get there, and to say a thing.
const CONNECTS: Duration = Duration::from_secs(5);
const TAKES: Duration = Duration::from_secs(10);

pub struct WebSocket {
    socket: tungstenite::WebSocket<MaybeTlsStream<TcpStream>>,
    /// The same as in there, for how long to wait on it.
    stream: TcpStream,
    waits: Duration,
}

impl WebSocket {
    /// `address` begins with https://, or http:// on this computer. The `token` says who one is.
    pub fn open(address: &str, token: &str) -> Result<Self> {
        let (is_safe, host) = match address.split_once("://") {
            Some(("https", host)) => (true, host.split('/').next().unwrap_or(host)),
            Some(("http", host)) => (false, host.split('/').next().unwrap_or(host)),
            _ => bail!("it is no address"),
        };
        // A colon within brackets belongs to the number of a computer.
        let has_port = host.rsplit(']').next().is_some_and(|end| end.contains(':'));
        let place = match (has_port, is_safe) {
            (true, _) => host.to_owned(),
            (false, true) => format!("{host}:443"),
            (false, false) => format!("{host}:80"),
        };
        let mut failed = None;
        let mut places = place.to_socket_addrs().context("nobody knows it")?;
        let stream = places.find_map(|place| {
            let stream = TcpStream::connect_timeout(&place, CONNECTS);
            stream.map_err(|error| failed = Some(error)).ok()
        });
        let Some(stream) = stream else {
            bail!("nobody answers: {failed:?}");
        };
        // What a raid says is small, and is to go at once.
        stream.set_nodelay(true)?;
        stream.set_read_timeout(Some(TAKES))?;
        stream.set_write_timeout(Some(TAKES))?;
        let ours = stream.try_clone()?;

        let rest = address.split_once("://").map_or("", |(_, rest)| rest);
        let scheme = if is_safe { "wss" } else { "ws" };
        let mut request = format!("{scheme}://{rest}").into_client_request()?;
        let headers = request.headers_mut();
        let mut token = HeaderValue::from_str(&format!("Bearer {token}"))?;
        token.set_sensitive(true);
        headers.insert(AUTHORIZATION, token);
        let game = concat!("backup/", env!("CARGO_PKG_VERSION"));
        headers.insert(USER_AGENT, HeaderValue::from_static(game));
        let most = WebSocketConfig::default()
            .max_message_size(Some(MOST_BYTES))
            .max_frame_size(Some(MOST_BYTES));
        // Never one without encryption where there has to be some.
        let opened = match is_safe {
            true => client_tls_with_config(request, stream, Some(most), None).map_err(why)?,
            false => {
                let stream = MaybeTlsStream::Plain(stream);
                client_with_config(request, stream, Some(most)).map_err(why)?
            }
        };
        Ok(Self {
            socket: opened.0,
            stream: ours,
            waits: TAKES,
        })
    }
}

fn why<R: tungstenite::handshake::HandshakeRole>(error: HandshakeError<R>) -> anyhow::Error {
    match error {
        HandshakeError::Failure(Error::Http(answer)) => {
            anyhow::anyhow!("it says {}", answer.status().as_u16())
        }
        HandshakeError::Failure(error) => error.into(),
        HandshakeError::Interrupted(_) => anyhow::anyhow!("it takes too long"),
    }
}

impl Carrier for WebSocket {
    fn read(&mut self, within: Duration) -> Result<Option<Frame>> {
        if self.waits != within {
            self.stream.set_read_timeout(Some(within))?;
            self.waits = within;
        }
        Ok(Some(match self.socket.read() {
            Ok(Message::Text(word)) => Frame::Word(word.as_str().into()),
            Ok(Message::Binary(bytes)) => Frame::Raid(bytes.into()),
            Ok(Message::Close(_)) => bail!("the other side closed it"),
            // A ping is answered with the next thing that is read or written.
            Ok(_) => Frame::Alive,
            Err(Error::Io(error))
                if matches!(
                    error.kind(),
                    ErrorKind::WouldBlock | ErrorKind::TimedOut | ErrorKind::Interrupted
                ) =>
            {
                return Ok(None);
            }
            Err(error) => return Err(error.into()),
        }))
    }

    fn write(&mut self, frame: Frame) -> Result<()> {
        let message = match frame {
            Frame::Word(word) => Message::text(word),
            Frame::Raid(bytes) => Message::binary(bytes),
            Frame::Alive => Message::Ping(Default::default()),
        };
        Ok(self.socket.send(message)?)
    }
}

#[cfg(test)]
mod tests {
    use std::io::Read;
    use std::net::TcpListener;
    use std::thread::spawn;
    use std::time::Instant;

    use tungstenite::accept_hdr;
    use tungstenite::handshake::server::{Request, Response};

    use super::*;

    #[test]
    #[allow(clippy::result_large_err)]
    fn both_sides_hear_each_other_many_times_a_second() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}/v1/live", listener.local_addr().unwrap());
        let there = spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let look = |request: &Request, answer: Response| {
                assert_eq!(request.uri().path(), "/v1/live");
                assert_eq!(request.headers()[AUTHORIZATION], "Bearer secret");
                let game = request.headers()[USER_AGENT].to_str().unwrap();
                assert!(game.starts_with("backup/"));
                Ok(answer)
            };
            let mut socket = accept_hdr(stream, look).unwrap();
            socket.send(Message::Ping(Default::default())).unwrap();
            // Says everything back, until the other side has gone.
            while let Ok(message) = socket.read() {
                if message.is_binary() || message.is_text() {
                    socket.send(message).unwrap();
                }
            }
        });
        let mut socket = WebSocket::open(&address, "secret").unwrap();
        let soon = Duration::from_millis(2);
        let next = |socket: &mut WebSocket| {
            let began = Instant::now();
            loop {
                match socket.read(soon).unwrap() {
                    None => assert!(began.elapsed() < TAKES),
                    Some(frame) => return frame,
                }
            }
        };
        assert_eq!(next(&mut socket), Frame::Alive);
        assert_eq!(socket.read(soon).unwrap(), None);
        for number in 0..100u8 {
            let frame = match number % 10 {
                0 => Frame::Word(format!("word {number}")),
                _ => Frame::Raid(vec![number; 1200]),
            };
            socket.write(frame.clone()).unwrap();
            assert_eq!(next(&mut socket), frame);
        }
        drop(socket);
        there.join().unwrap();
    }

    #[test]
    fn nobody_there_is_no_reason_to_panic() {
        for address in ["http://127.0.0.1:1/v1/live", "nowhere", "ftp://a"] {
            assert!(WebSocket::open(address, "secret").is_err(), "{address}");
        }
        // Encryption is begun, and whoever cannot do it gets nothing.
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("https://{}/v1/live", listener.local_addr().unwrap());
        let there = spawn(move || {
            let mut first = [0; 3];
            let (mut stream, _) = listener.accept().unwrap();
            stream.read_exact(&mut first).unwrap();
            first
        });
        assert!(WebSocket::open(&address, "secret").is_err());
        assert_eq!(there.join().unwrap()[0], 22, "a handshake");
    }
}
