//! One lasting connection to the server, over which either side says something whenever there
//! is something to say. What that means is not known here.
//!
//! Two things go over it: words, which are few and all of them count, and what belongs to a raid
//! as it goes on, which is bytes and comes many times a second. Nothing is ever left out of either: if
//! too much waits, the connection is cut, and both sides begin anew.
//!
//! Nobody waits for it: a thread of its own carries everything. It can be cut at any time and
//! then opens itself again. Whatever was on its way is lost, so [`Hears::up`] says anew what the
//! other side has to know, and the other side does the same.
//!
//! What carries it is a [`Carrier`], today a WebSocket. Another one only has to be opened.

mod websocket;

use std::collections::VecDeque;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::thread::{Builder, sleep};
use std::time::{Duration, Instant};

use anyhow::{Result, ensure};
use uuid::Uuid;

pub use websocket::WebSocket;

use crate::logging::events;

/// Without a sign of life for this long, it has been cut and nobody said so. The server gives
/// one every 20 seconds.
const SILENT: Duration = Duration::from_secs(50);
/// Until it is opened again: at first, and at most.
const SOON: Duration = Duration::from_millis(500);
const LATE: Duration = Duration::from_secs(30);
/// One that lasted this long was a good one, and the next is opened soon.
const LASTED: Duration = Duration::from_secs(10);
/// How long to listen before looking whether there is something to say: in the menus, and
/// while a raid goes on.
const CALM: Duration = Duration::from_millis(50);
const BUSY: Duration = Duration::from_millis(2);
/// A raid goes on while something of it came or went within this time.
const RAID: Duration = Duration::from_secs(1);
/// So much of a raid can wait on either side, which is several seconds of it.
const MOST_WAITING: usize = 256;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Frame {
    Word(String),
    Raid(Vec<u8>),
    /// The other side is still there.
    Alive,
}

/// What brings frames from one side to the other, in their order.
pub trait Carrier {
    /// The next one, if there is one within about this time.
    fn read(&mut self, within: Duration) -> Result<Option<Frame>>;
    fn write(&mut self, frame: Frame) -> Result<()>;
}

/// Whoever wants to know what is said, on the connection's own thread.
pub trait Hears: Send + 'static {
    /// It is open, for the first time or again. Returns what the other side has to know now.
    fn up(&mut self) -> Vec<String>;
    fn word(&mut self, word: &str);
    fn down(&mut self);
}

#[derive(Default)]
struct Waiting {
    words: VecDeque<String>,
    /// Of the raid: what goes out, and what has come.
    out: VecDeque<Vec<u8>>,
    came: VecDeque<Vec<u8>>,
    is_up: bool,
    /// How often it was opened.
    times: u32,
    /// Somebody wants another one.
    renew: bool,
}

/// The game's end of it. Clones are the same one, and with the last of them it closes.
#[derive(Clone)]
pub struct Connection(Arc<Mutex<Waiting>>);

/// See [`Connection::by_hand`].
pub struct OtherSide(Arc<Mutex<Waiting>>);

impl OtherSide {
    /// Everything of the raid that was sent since the last time.
    pub fn take(&self) -> Vec<Vec<u8>> {
        lock(&self.0).out.drain(..).collect()
    }

    pub fn send(&self, bytes: Vec<u8>) {
        put(&mut lock(&self.0).came, bytes);
    }
}

fn lock(waiting: &Mutex<Waiting>) -> MutexGuard<'_, Waiting> {
    // Nobody holds it for longer than it takes to put something in or to take it out.
    waiting.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Returns whether there was still room for it.
fn put(queue: &mut VecDeque<Vec<u8>>, bytes: Vec<u8>) -> bool {
    let has_room = queue.len() < MOST_WAITING;
    if has_room {
        queue.push_back(bytes);
    }
    has_room
}

impl Connection {
    /// Open one, and open it again whenever it is cut. `open` returns none for as long as there
    /// is nobody to talk to yet.
    pub fn new<C: Carrier>(
        mut open: impl FnMut() -> Result<Option<C>> + Send + 'static,
        mut hears: impl Hears,
    ) -> Result<Self> {
        let waiting = Arc::new(Mutex::new(Waiting::default()));
        let ours = Arc::downgrade(&waiting);
        // Nobody waits for this thread. It ends by itself when nobody is left to listen.
        Builder::new().name("connection".into()).spawn(move || {
            let mut wait = SOON;
            while ours.strong_count() > 0 {
                let began = Instant::now();
                match open() {
                    Ok(Some(carrier)) => {
                        let Err(why) = talk(carrier, &ours, &mut hears) else {
                            return;
                        };
                        tracing::info!(event = events::CONNECTION_LOST, why = format!("{why:#}"));
                        hears.down();
                        if began.elapsed() > LASTED {
                            wait = SOON;
                        }
                    }
                    Ok(None) => wait = SOON,
                    Err(why) => {
                        tracing::debug!(event = events::CONNECTION_LOST, why = format!("{why:#}"));
                    }
                }
                rest(wait, &ours);
                wait = (wait * 2).min(LATE);
            }
        })?;
        Ok(Self(waiting))
    }

    /// One that is always open and that nobody carries, and its other side. For whoever plays both, to try
    /// how something goes over it, step by step.
    pub fn by_hand() -> (Self, OtherSide) {
        let waiting = Waiting {
            is_up: true,
            times: 1,
            ..Waiting::default()
        };
        let both = Arc::new(Mutex::new(waiting));
        (Self(Arc::clone(&both)), OtherSide(both))
    }

    /// Whether it is open. If it was cut just now, that may not be known yet.
    pub fn is_up(&self) -> bool {
        lock(&self.0).is_up
    }

    /// How often it has been opened. When this changes, something may have been lost.
    pub fn times(&self) -> u32 {
        lock(&self.0).times
    }

    /// Say something. It is lost if it is not open, see [`Hears::up`].
    pub fn say(&self, word: String) {
        let mut waiting = lock(&self.0);
        if waiting.is_up {
            waiting.words.push_back(word);
        }
    }

    /// Send something of the raid that goes on.
    pub fn send(&self, bytes: Vec<u8>) {
        let mut waiting = lock(&self.0);
        if waiting.is_up && !put(&mut waiting.out, bytes) {
            waiting.renew = true;
        }
    }

    /// Everything of the raid that has come since the last time, the oldest first.
    pub fn take(&self) -> Vec<Vec<u8>> {
        lock(&self.0).came.drain(..).collect()
    }

    /// Cut it and open another one, for whoever has waited too long for something.
    pub fn renew(&self) {
        lock(&self.0).renew = true;
    }
}

/// Wait before the next one, but not all at the same time after the server was away.
fn rest(wait: Duration, ours: &Weak<Mutex<Waiting>>) {
    let by_chance = Uuid::new_v4().as_u128() as u32 % 1000;
    let until = Instant::now() + wait.mul_f32(0.5 + by_chance as f32 / 1000.0);
    while Instant::now() < until && ours.strong_count() > 0 {
        let wanted = |ours: Arc<Mutex<Waiting>>| std::mem::take(&mut lock(&ours).renew);
        if ours.upgrade().is_some_and(wanted) {
            return;
        }
        sleep(CALM);
    }
}

/// Go on until it is cut, which is an error, or until nobody listens any more.
fn talk(
    mut carrier: impl Carrier,
    ours: &Weak<Mutex<Waiting>>,
    hears: &mut impl Hears,
) -> Result<()> {
    let Some(waiting) = ours.upgrade() else {
        return Ok(());
    };
    {
        let mut waiting = lock(&waiting);
        // Of the raid, only what comes from now on fits together.
        *waiting = Waiting {
            is_up: true,
            times: waiting.times + 1,
            ..Waiting::default()
        };
    }
    drop(waiting);
    tracing::info!(event = events::CONNECTION_UP);
    let first = hears.up();
    let result = go_on(&mut carrier, ours, hears, first);
    if let Some(waiting) = ours.upgrade() {
        lock(&waiting).is_up = false;
    }
    result
}

fn go_on(
    carrier: &mut impl Carrier,
    ours: &Weak<Mutex<Waiting>>,
    hears: &mut impl Hears,
    first: Vec<String>,
) -> Result<()> {
    for word in first {
        carrier.write(Frame::Word(word))?;
    }
    let (mut heard, mut raid) = (Instant::now(), None::<Instant>);
    loop {
        let Some(waiting) = ours.upgrade() else {
            return Ok(());
        };
        let (words, out) = {
            let mut waiting = lock(&waiting);
            ensure!(!waiting.renew, "another one is wanted");
            let words = std::mem::take(&mut waiting.words);
            (words, std::mem::take(&mut waiting.out))
        };
        if !out.is_empty() {
            raid = Some(Instant::now());
        }
        let words = words.into_iter().map(Frame::Word);
        for frame in words.chain(out.into_iter().map(Frame::Raid)) {
            carrier.write(frame)?;
        }
        let is_busy = raid.is_some_and(|last| last.elapsed() < RAID);
        match carrier.read(if is_busy { BUSY } else { CALM })? {
            Some(frame) => {
                heard = Instant::now();
                match frame {
                    Frame::Word(word) => hears.word(&word),
                    Frame::Raid(bytes) => {
                        raid = Some(heard);
                        ensure!(
                            put(&mut lock(&waiting).came, bytes),
                            "nobody takes what comes"
                        );
                    }
                    Frame::Alive => {}
                }
            }
            None => ensure!(heard.elapsed() < SILENT, "nothing was heard for long"),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};

    use anyhow::bail;

    use super::*;

    /// One that only goes to another thread.
    struct Pipe {
        out: Sender<Frame>,
        come: Receiver<Frame>,
    }

    impl Carrier for Pipe {
        fn read(&mut self, _: Duration) -> Result<Option<Frame>> {
            match self.come.try_recv() {
                Ok(frame) => Ok(Some(frame)),
                Err(TryRecvError::Empty) => {
                    sleep(Duration::from_millis(1));
                    Ok(None)
                }
                Err(TryRecvError::Disconnected) => bail!("cut"),
            }
        }

        fn write(&mut self, frame: Frame) -> Result<()> {
            Ok(self.out.send(frame)?)
        }
    }

    struct Heard(Sender<String>);

    impl Hears for Heard {
        fn up(&mut self) -> Vec<String> {
            vec!["here I am".into()]
        }

        fn word(&mut self, word: &str) {
            let _ = self.0.send(word.into());
        }

        fn down(&mut self) {
            let _ = self.0.send("down".into());
        }
    }

    const LONG: Duration = Duration::from_secs(20);

    fn until(is_so: impl Fn() -> bool) {
        let began = Instant::now();
        while !is_so() {
            assert!(began.elapsed() < LONG, "it takes too long");
            sleep(Duration::from_millis(1));
        }
    }

    #[test]
    fn it_opens_itself_again_and_says_anew_what_counts() {
        let (offer, pipes) = channel::<Pipe>();
        let (hears, heard) = channel();
        let open = move || Ok(pipes.try_recv().ok());
        let connection = Connection::new(open, Heard(hears)).unwrap();
        connection.say("nobody hears this".into());
        assert!(!connection.is_up());
        for time in 1..=3 {
            let ((out, there), (say, come)) = (channel(), channel());
            offer.send(Pipe { out, come }).unwrap();
            let first = there.recv_timeout(LONG).unwrap();
            assert_eq!(first, Frame::Word("here I am".into()));
            assert!(connection.is_up());
            assert_eq!(connection.times(), time);
            connection.say("hello".into());
            assert_eq!(
                there.recv_timeout(LONG).unwrap(),
                Frame::Word("hello".into())
            );
            connection.send(vec![1, 2]);
            assert_eq!(there.recv_timeout(LONG).unwrap(), Frame::Raid(vec![1, 2]));
            say.send(Frame::Word("hello yourself".into())).unwrap();
            assert_eq!(heard.recv_timeout(LONG).unwrap(), "hello yourself");
            // They are kept for whoever does not look for a while.
            for number in 0..200 {
                say.send(Frame::Raid(vec![number])).unwrap();
            }
            say.send(Frame::Word("done".into())).unwrap();
            assert_eq!(heard.recv_timeout(LONG).unwrap(), "done");
            let came = connection.take();
            assert_eq!(came, (0..200).map(|n| vec![n]).collect::<Vec<_>>());
            assert!(connection.take().is_empty());
            // It is cut: by them, by us, and as nobody looks for too long.
            match time {
                1 => drop(say),
                2 => connection.renew(),
                _ => {
                    for _ in 0..=MOST_WAITING {
                        let _ = say.send(Frame::Raid(vec![0]));
                    }
                }
            }
            assert_eq!(heard.recv_timeout(LONG).unwrap(), "down");
            until(|| !connection.is_up());
        }
    }

    #[test]
    fn it_ends_with_the_last_who_holds_it() {
        let ((out, there), (say, come)) = (channel(), channel());
        let mut pipe = Some(Pipe { out, come });
        let connection = Connection::new(move || Ok(pipe.take()), Heard(channel().0)).unwrap();
        there.recv_timeout(LONG).unwrap();
        drop(connection.clone());
        assert!(connection.is_up());
        drop(connection);
        until(|| say.send(Frame::Alive).is_err());
    }
}
