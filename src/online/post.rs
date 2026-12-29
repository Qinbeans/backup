//! What the game says, without ever waiting for an answer.
//!
//! Two threads do the rest. One only writes files, and so is always quick: what it has been
//! told is safe. The other talks to the server, which can take as long as it likes.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread::{Builder, JoinHandle};
use std::time::{Duration, Instant};

use anyhow::{Result, anyhow};
use backup_recording::Ending;
use backup_sim::character::Character;
use backup_sim::stash::Place as At;
use uuid::Uuid;

use super::book::Place;
use super::desk::{Desk, News, Right};
use super::launcher::Launcher;
use super::live::Join;
use super::messages::{Data, End, Start, Ticket};
use super::people::{At as There, People};
use super::sender::{self, Word};
use super::server::{Server, SignedIn, Who};
use super::things::{Person, things};
use super::version::Version;
use super::waiting::{BEATS, Open, Raid, Waiting};
use super::{account, address, book};
use crate::content::looks::Looks;
use crate::logging::events;
use crate::storage::file;
use crate::storage::stash::Locker;
use crate::trade::market::{Bid, Wish};
use crate::trade::{Ask, Deal};

/// How long the game stays for what the player did last, when it is closed.
const STAYS: Duration = Duration::from_secs(3);

const NOBODY: &str = "Nobody answers. One has to be online for that";

enum Said {
    Has(Data, u32),
    Asks(Ask, u32),
    Bids(Bid),
    Began(Uuid, Start),
    Over {
        raid: Uuid,
        end: End,
        recording: Vec<u8>,
    },
    /// Nothing more comes.
    Stop,
}

/// For whoever has something to say. Cloning it is cheap. Without a server, it does nothing.
#[derive(Clone, Default)]
pub struct Online(Option<Inside>);

#[derive(Clone)]
struct Inside {
    say: Sender<Said>,
    ticket: Arc<Mutex<Option<Ticket>>>,
    apart: Arc<Mutex<Option<Version>>>,
    people: People,
    desk: Desk,
}

/// Keeps what is said, for as long as the game runs. When dropped, everything is in files.
#[must_use = "nothing is kept when this is dropped"]
#[derive(Default)]
pub struct Keeper {
    online: Online,
    thread: Option<JoinHandle<()>>,
}

impl Drop for Keeper {
    fn drop(&mut self) {
        if let Some(Inside { say, .. }) = &self.online.0 {
            // If nobody listens, there is nothing to wait for either.
            let _ = say.send(Said::Stop);
        }
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
        if let Some(Inside { desk, .. }) = &self.online.0 {
            let until = Instant::now() + STAYS;
            let waits = || {
                let desk = desk.lock();
                desk.is_there && desk.waits > 0
            };
            while waits() && Instant::now() < until {
                std::thread::sleep(Duration::from_millis(20));
            }
        }
    }
}

impl Keeper {
    /// Talk to the server that the game was built for, if there is one. `folder` is where the
    /// player's files are. Without the launcher nobody has signed in, and then there is only a
    /// server if one on this computer is asked for with `here`, to try things. This is not worth
    /// not playing for, so if it fails it is only logged.
    pub fn open(folder: &Path, launcher: Option<Launcher>, here: bool) -> Self {
        let Some(address) = address::ADDRESS else {
            return Self::default();
        };
        let who = match launcher {
            Some(launcher) => Who::signed_in(launcher),
            None if here && address::is_here(address) => {
                Who::here(folder.join(account::FILE), address)
            }
            None => return Self::default(),
        };
        Self::start(address, folder, who).unwrap_or_else(|error| {
            file::failed(&error);
            Self::default()
        })
    }

    /// The same with a server that is known only now, for tests.
    pub fn start(address: &str, folder: &Path, who: Who) -> Result<Self> {
        let waiting = Waiting::new(folder.join("raids"));
        let (ticket, apart) = (Arc::default(), Arc::default());
        let desk = Desk::default();
        let signed_in = SignedIn::default();
        let people = People::new(signed_in.clone())?;
        let sender = sender::Sender {
            signed_in,
            server: Server::new(address, who),
            waiting: waiting.clone(),
            ticket: Arc::clone(&ticket),
            apart: Arc::clone(&apart),
            desk: desk.clone(),
            folder: PathBuf::from(folder),
            sees: None,
            looks: 0,
            asks: Vec::new(),
            tried: 0,
            bids: Vec::new(),
            began: None,
            has_looked: false,
            refused: None,
        };
        let (tell, words) = channel();
        // Nobody waits for this one. Whatever it was doing is still in a file the next time.
        let name = |name: &str| Builder::new().name(name.into());
        name("online").spawn(move || sender.run(&words))?;
        let (say, said) = channel();
        let thread = name("raids").spawn(move || {
            // It takes a moment, so it is known before a raid asks for it. If it fails, that
            // is said there.
            let _ = pack();
            let mut began: Option<(Uuid, Start)> = None;
            loop {
                let said = match said.recv_timeout(BEATS) {
                    Ok(said) => said,
                    Err(RecvTimeoutError::Timeout) => {
                        if began.is_some() {
                            waiting.beat();
                        }
                        continue;
                    }
                    Err(RecvTimeoutError::Disconnected) => return,
                };
                let word = match said {
                    Said::Has(data, looks) => Word::Has(data, looks),
                    Said::Asks(ask, era) => Word::Asks(ask, era),
                    Said::Bids(bid) => Word::Bids(bid),
                    Said::Began(raid, start) => {
                        began = Some((raid, start.clone()));
                        let open = Open {
                            raid,
                            start: start.clone(),
                        };
                        if let Err(error) = waiting.begin(&open) {
                            file::failed(&error);
                        }
                        Word::Began(raid, start)
                    }
                    Said::Over {
                        raid,
                        end,
                        recording,
                    } => {
                        let Some((_, start)) = began.take().filter(|(id, _)| *id == raid) else {
                            continue;
                        };
                        let bytes = recording.len();
                        let kept = waiting.keep(&Raid { raid, start, end }, &recording);
                        match kept {
                            Ok(()) => {
                                tracing::info!(event = events::RAID_KEPT, id = %raid, bytes);
                                // Only now, or it would seem that the game was closed in it.
                                if let Err(error) = waiting.shut() {
                                    file::failed(&error);
                                }
                            }
                            Err(error) => file::failed(&error),
                        }
                        Word::Kept
                    }
                    Said::Stop => return,
                };
                // The files are written, whoever else listens.
                let _ = tell.send(word);
            }
        })?;
        Ok(Self {
            online: Online(Some(Inside {
                say,
                ticket,
                apart,
                people,
                desk,
            })),
            thread: Some(thread),
        })
    }

    pub fn online(&self) -> Online {
        self.online.clone()
    }
}

/// A raid that is about to begin, and what the player has before it.
#[derive(Clone, Debug, PartialEq)]
pub struct Going {
    pub raid: Uuid,
    pub data: Data,
}

/// Everything that the player has now.
pub(super) fn data(locker: &Locker, character: &Character) -> Data {
    Data {
        money: locker.money,
        things: things(locker, |_| true),
        made: locker.made.clone(),
        person: Person::of(character),
    }
}

/// The hash of the pack, worked out once.
pub fn pack() -> Result<u64> {
    static PACK: OnceLock<Result<u64, String>> = OnceLock::new();
    let pack = PACK.get_or_init(|| book::numbers().map_err(|error| format!("{error:#}")));
    pack.clone().map_err(|error| anyhow!(error))
}

/// Tells of one raid.
pub struct Report {
    online: Online,
    raid: Uuid,
    /// Until it has been said.
    start: Option<Start>,
}

impl Report {
    pub fn new(online: Online, going: Going, place: Place) -> Self {
        let Going { raid, data } = going;
        let Place {
            map,
            seed,
            chance,
            time,
        } = place;
        let start = Some(Start {
            map: map.into(),
            seed,
            chance,
            time: time.steps(),
            data,
        });
        Self {
            online,
            raid,
            start,
        }
    }

    /// It begins. Returns its id.
    pub fn began(&mut self) -> Uuid {
        if let Some(people) = self.online.people() {
            people.go(There::Raid);
        }
        if let Some(start) = self.start.take() {
            self.online.say(|| Said::Began(self.raid, start));
        }
        self.raid
    }

    /// It is over. `pack` is what comes out of it.
    pub fn over(&self, (recording, ending): (Vec<u8>, Ending), pack: Option<&Locker>) {
        let things = pack.map_or_else(Vec::new, |pack| things(pack, At::goes_along));
        let end = End {
            outcome: ending.outcome.into(),
            kills: ending.kills,
            health: ending.health,
            things,
        };
        let raid = self.raid;
        self.online.say(|| Said::Over {
            raid,
            end,
            recording,
        });
    }
}

impl Online {
    /// The next raid, if one has been handed out. Only once each.
    pub fn ticket(&self) -> Option<Ticket> {
        // The other thread holds it no longer than it takes to put one there.
        self.0.as_ref()?.ticket.lock().ok()?.take()
    }

    /// The server's version, if it does not go with this game. No raid is to begin then: what
    /// comes of it could never be counted there.
    pub fn apart(&self) -> Option<Version> {
        *self.0.as_ref()?.apart.lock().ok()?
    }

    /// Friends, notifications and the party. None without a server.
    pub fn people(&self) -> Option<&People> {
        Some(&self.0.as_ref()?.people)
    }

    fn say(&self, said: impl FnOnce() -> Said) {
        if let Some(Inside { say, .. }) = &self.0 {
            // There is nobody to tell if that thread has gone.
            let _ = say.send(said());
        }
    }

    /// The player goes into this raid. None if nobody wants to know.
    pub fn going(&self, raid: Uuid, locker: &Locker, character: &Character) -> Option<Going> {
        let data = self.0.as_ref().map(|_| data(locker, character))?;
        Some(Going { raid, data })
    }

    /// The same for a raid with others.
    pub fn join(&self, locker: &Locker, character: &Character, looks: Looks) -> Join {
        Join {
            data: data(locker, character),
            looks: looks.ids().map(String::from).into(),
        }
    }

    /// The player has this now, after a raid or when the game was opened.
    pub fn has(&self, locker: &Locker, character: &Character) {
        let Some(Inside { desk, .. }) = &self.0 else {
            return;
        };
        let data = data(locker, character);
        let mut desk = desk.lock();
        desk.sees = Some(data.clone());
        desk.is_agreed = false;
        desk.looks += 1;
        let looks = desk.looks;
        drop(desk);
        self.say(|| Said::Has(data, looks));
    }

    /// Whether what somebody has is up to a server.
    pub fn is_there(&self) -> bool {
        self.0.is_some()
    }

    /// Whether anything can be bought, sold or made now, or what is said if not.
    pub fn may_deal(&self) -> Result<(), &'static str> {
        match &self.0 {
            Some(Inside { desk, people, .. }) => {
                let desk = desk.lock();
                if desk.is_away {
                    return Err(sender::AWAY);
                }
                let is_there = desk.is_there && desk.sees.is_some() && people.known().is_up;
                is_there.then_some(()).ok_or(NOBODY)
            }
            None => Ok(()),
        }
    }

    /// Whether they are in a raid alone that another computer has to end.
    pub fn is_away(&self) -> bool {
        let inside = self.0.as_ref();
        inside.is_some_and(|inside| inside.desk.lock().is_away)
    }

    /// Whether the server knows of everything that the player did, so that a raid can begin.
    pub fn is_settled(&self) -> bool {
        self.0.as_ref().is_none_or(|inside| {
            let desk = inside.desk.lock();
            desk.is_agreed && desk.waits == 0 && desk.right.is_none()
        })
    }

    /// The player did this, and has this now. The server is asked for it, once.
    pub fn did(&self, deal: Deal, locker: &Locker, character: &Character) {
        self.ask(|_, _| deal, locker, character);
    }

    /// The same if they only moved things or threw some away.
    pub fn moved(&self, locker: &Locker, character: &Character) {
        let deal = |before: &Data, now: &Data| Deal::of_moving(&before.things, &now.things);
        self.ask(deal, locker, character);
    }

    fn ask(&self, deal: impl FnOnce(&Data, &Data) -> Deal, locker: &Locker, character: &Character) {
        let Some(Inside { desk, .. }) = &self.0 else {
            return;
        };
        let mut desk = desk.lock();
        // What they see is about to be another, and what they did goes with it.
        let Some(before) = desk.sees.take() else {
            return;
        };
        let now = data(locker, character);
        let ask = Ask {
            id: Uuid::new_v4(),
            on: before.mark(),
            deal: deal(&before, &now),
            things: now.things.clone(),
        };
        desk.sees = Some(now);
        desk.waits += 1;
        let era = desk.era;
        drop(desk);
        self.say(|| Said::Asks(ask, era));
    }

    /// The player wants this on the market. What comes of it is in [`Self::news`].
    pub fn wants(&self, wish: Wish) {
        let inside = self.0.as_ref().filter(|_| wish != Wish::Look);
        if let Some(Inside { desk, .. }) = inside {
            // No raid begins before there is an answer.
            desk.lock().waits += 1;
        }
        let id = Uuid::new_v4();
        self.say(|| Said::Bids(Bid { id, wish }));
    }

    /// What is on the market, and what came of a wish. Only once each.
    pub fn news(&self) -> Option<News> {
        self.0.as_ref()?.desk.lock().news.take()
    }

    /// What the player really has, if that is not what they see. Only once each.
    pub fn right(&self) -> Option<Right> {
        self.0.as_ref()?.desk.lock().right.take()
    }
}

#[cfg(test)]
mod tests {
    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::TcpListener;

    use super::super::messages::{Answered, Home, Ticket};
    use super::*;
    use crate::trade::Why;

    fn json(it: &impl serde::Serialize) -> Option<String> {
        serde_json::to_string(it).ok()
    }

    /// A server that answers with what `says` makes of each question, or with nothing.
    fn there(says: impl Fn(&str, &[u8]) -> Option<String> + Send + 'static) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let mut stream = stream.unwrap();
                let mut read = BufReader::new(stream.try_clone().unwrap());
                let (mut first, mut long) = (String::new(), 0);
                read.read_line(&mut first).unwrap();
                loop {
                    let mut line = String::new();
                    if read.read_line(&mut line).unwrap_or(0) <= 2 {
                        break;
                    }
                    if let Some(count) = line.to_lowercase().strip_prefix("content-length: ") {
                        long = count.trim().parse().unwrap();
                    }
                }
                let mut body = vec![0; long];
                read.read_exact(&mut body).unwrap();
                let what = first.rsplit_once(' ').unwrap().0;
                let Some(says) = says(what, &body) else {
                    continue;
                };
                let long = says.len();
                let head = "HTTP/1.1 200 -\r\nconnection: close\r\ncontent-length:";
                let _ = write!(stream, "{head} {long}\r\n\r\n{says}");
            }
        });
        address
    }

    fn until(is_so: impl Fn() -> bool) {
        let began = Instant::now();
        while !is_so() {
            assert!(began.elapsed() < Duration::from_secs(20));
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn without_an_answer_it_is_asked_again_and_a_no_is_put_right() {
        let folder = std::env::temp_dir().join(format!("backup-desk-{}", Uuid::new_v4()));
        let mut locker = Locker::unsaved().unwrap();
        let character = Character::default();
        let home = Home {
            data: data(&locker, &character),
            helped: false,
            raid: None,
            brings: false,
            earned: 0,
        };
        let asked = Arc::new(Mutex::new(Vec::<String>::new()));
        let (heard, first) = (Arc::clone(&asked), home.clone());
        let address = there(move |what, body| match what {
            "GET /version" => json(&Version::own().to_string()),
            "POST /v1/accounts" => Some(format!(
                r#"{{"account":"{}","token":"{}"}}"#,
                Uuid::new_v4(),
                "a".repeat(64)
            )),
            "GET /v1/home" => json(&first),
            "POST /v1/raids" => json(&Ticket {
                raid: Uuid::new_v4(),
                seed: 1,
                chance: 2,
            }),
            "POST /v1/home" => {
                let mut heard = heard.lock().unwrap();
                heard.push(String::from_utf8(body.into()).unwrap());
                match heard.len() {
                    1 | 2 => None,
                    3 => json(&Answered { refused: None }),
                    _ => json(&Answered {
                        refused: Some((Why::NotEnough, first.clone())),
                    }),
                }
            }
            _ => None,
        });
        let who = Who::here(folder.join(account::FILE), &address);
        let keeper = Keeper::start(&address, &folder, who).unwrap();
        let online = keeper.online();
        assert!(online.may_deal().is_err() && !online.is_settled());
        online.has(&locker, &character);
        until(|| online.is_settled());

        // Two answers are lost, and it is the same question every time.
        locker.money -= 10;
        online.did(Deal::Arrange, &locker, &character);
        assert!(!online.is_settled());
        until(|| online.is_settled());
        assert_eq!(online.right(), None);
        let all = asked.lock().unwrap().clone();
        assert_eq!((all.len(), &all[0], &all[1]), (3, &all[1], &all[2]));

        locker.money -= 10;
        online.did(Deal::Arrange, &locker, &character);
        // Whatever else is done until it is put right counts for nothing.
        until(|| online.0.as_ref().unwrap().desk.lock().right.is_some());
        assert!(!online.is_settled());
        online.did(Deal::Arrange, &locker, &character);
        let right = online.right().unwrap();
        assert_eq!(right.home, home);
        assert_eq!(right.says, Some(Why::NotEnough.taken_back()));
        online.has(&Locker::unsaved().unwrap(), &character);
        until(|| online.is_settled());
        assert_eq!(asked.lock().unwrap().len(), 4);
        drop(keeper);
        std::fs::remove_dir_all(folder).unwrap();
    }
}
