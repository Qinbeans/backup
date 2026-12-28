//! What a game and the server say to each other while a raid goes on, as bytes. What is in a raid
//! is put into bytes by the rules themselves, see [`wire`], and this only says what goes with it.
//!
//! Over one connection nothing is lost, and everything comes in its order. Reading never panics,
//! whatever comes. If there is nothing in it, the connection is of no use any more.

use backup_sim::protocol::{Command, Told};
use backup_sim::wire;
use uuid::Uuid;

use crate::loot::{self, Answer, Ask, read_answer, read_ask};

/// How many things can be asked for in one message.
pub const MOST_ASKS: usize = 16;

/// See [`Does::late`].
pub const LATE_PARTS: f32 = 256.0;

#[derive(Clone, Debug, PartialEq)]
pub enum FromGame {
    /// The game wants to be in this raid from now on, over this connection. It is the first thing
    /// that is said.
    Here {
        raid: Uuid,
        /// It is ready to show it.
        has_loaded: bool,
        /// The number of the last message of what happened that it has heard, if it was in it before.
        heard: Option<u32>,
    },
    Does(Does),
    /// The game shows it no more. Whatever becomes of the player there does not change with that.
    Away,
}

/// What the player does.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Does {
    /// When this was said, in milliseconds by any clock. It comes back.
    pub stamp: u32,
    /// The step of the last view that has come, and the number of the last message of what happened.
    pub seen: u32,
    pub heard: u32,
    /// How late everybody else was seen when the last of the commands was given: so many parts of a step
    /// before the one that it is for, [`LATE_PARTS`] of them for each step.
    pub late: u16,
    /// What is done with things. Each has its number, and is said until the server has heard of it.
    pub asks: Vec<(u32, Ask)>,
    /// The step of the raid that the first of them is for, and one for each step from there.
    pub first: u32,
    pub commands: Vec<Command>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum FromServer {
    /// Not all have loaded yet. A bit for each who has.
    Waits {
        loaded: u8,
    },
    /// The same player is in it with another game now.
    Elsewhere,
    Tick(Tick),
}

/// Something that a player must not miss.
#[derive(Clone, Debug, PartialEq)]
pub enum News {
    /// What happened in this step.
    Told(u64, Vec<Told>),
    /// What has become of things.
    Answer(Answer),
}

/// How the raid goes on.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tick {
    /// The newest stamp that has come, and for how many milliseconds it was kept.
    pub stamp: Option<(u32, u16)>,
    /// For how many steps commands were there before they were needed: the least that this was since
    /// the last time. Less than nothing if they came too late.
    pub margin: Option<i16>,
    /// For how many steps in all there was no command.
    pub missed: u32,
    /// Everything up to this one that was asked for has been heard.
    pub asked: u32,
    /// The number of the first of the news, and all of them in their order.
    pub first: u32,
    pub news: Vec<News>,
    /// To be read with [`wire::Hears`].
    pub view: Vec<u8>,
}

struct From<'a>(&'a [u8]);

impl<'a> From<'a> {
    fn take(&mut self, count: usize) -> Option<&'a [u8]> {
        let (taken, rest) = self.0.split_at_checked(count)?;
        self.0 = rest;
        Some(taken)
    }

    fn array<const N: usize>(&mut self) -> Option<[u8; N]> {
        self.take(N)?.try_into().ok()
    }

    fn byte(&mut self) -> Option<u8> {
        self.array().map(|[byte]| byte)
    }

    fn small(&mut self) -> Option<u16> {
        self.array().map(u16::from_le_bytes)
    }

    fn number(&mut self) -> Option<u32> {
        self.array().map(u32::from_le_bytes)
    }

    /// Something with its length before it.
    fn part(&mut self) -> Option<&'a [u8]> {
        let count = self.number()?;
        self.take(usize::try_from(count).ok()?)
    }

    fn done<T>(self, it: T) -> Option<T> {
        self.0.is_empty().then_some(it)
    }
}

fn part(to: &mut Vec<u8>, bytes: &[u8]) {
    to.extend((bytes.len() as u32).to_le_bytes());
    to.extend(bytes);
}

impl FromGame {
    pub fn write(&self) -> Vec<u8> {
        let mut to = Vec::new();
        match self {
            Self::Here {
                raid,
                has_loaded,
                heard,
            } => {
                to.push(0);
                to.extend(raid.as_bytes());
                to.push(u8::from(*has_loaded) | u8::from(heard.is_some()) << 1);
                to.extend(heard.unwrap_or(0).to_le_bytes());
            }
            Self::Away => to.push(2),
            Self::Does(does) => {
                to.push(1);
                for number in [does.stamp, does.seen, does.heard] {
                    to.extend(number.to_le_bytes());
                }
                to.extend(does.late.to_le_bytes());
                let asks = &does.asks[..does.asks.len().min(MOST_ASKS)];
                to.push(asks.len() as u8);
                for (number, ask) in asks {
                    to.extend(number.to_le_bytes());
                    part(&mut to, &loot::write(ask));
                }
                to.extend(wire::write_commands(does.first, &does.commands));
            }
        }
        to
    }

    pub fn read(bytes: &[u8]) -> Option<Self> {
        let mut from = From(bytes);
        match from.byte()? {
            0 => {
                let raid = Uuid::from_bytes(from.array()?);
                let flags = from.byte().filter(|flags| *flags < 4)?;
                let heard = from.number()?;
                from.done(Self::Here {
                    raid,
                    has_loaded: flags & 1 != 0,
                    heard: (flags & 2 != 0).then_some(heard),
                })
            }
            1 => {
                let (stamp, seen, heard) = (from.number()?, from.number()?, from.number()?);
                let late = from.small()?;
                let count = from.byte().filter(|n| usize::from(*n) <= MOST_ASKS)?;
                let mut asks = Vec::new();
                for _ in 0..count {
                    asks.push((from.number()?, read_ask(from.part()?)?));
                }
                let (first, commands) = wire::read_commands(from.0)?;
                Some(Self::Does(Does {
                    stamp,
                    seen,
                    heard,
                    late,
                    asks,
                    first,
                    commands,
                }))
            }
            2 => from.done(Self::Away),
            _ => None,
        }
    }
}

impl News {
    pub fn write(&self) -> Vec<u8> {
        let (what, bytes) = match self {
            Self::Told(step, told) => (0, wire::write_told(*step, told)),
            Self::Answer(answer) => (1, loot::write(answer)),
        };
        [&[what], bytes.as_slice()].concat()
    }

    fn read(bytes: &[u8]) -> Option<Self> {
        let (what, bytes) = bytes.split_first()?;
        match what {
            0 => wire::read_told(bytes).map(|(step, told)| Self::Told(step, told)),
            1 => read_answer(bytes).map(Self::Answer),
            _ => None,
        }
    }
}

impl Tick {
    /// `news` are written already, as they may be sent more than once.
    pub fn write(&self, news: &[&[u8]]) -> Vec<u8> {
        let mut to = vec![2];
        let (stamp, kept) = self.stamp.unwrap_or((0, 0));
        to.push(u8::from(self.stamp.is_some()) | u8::from(self.margin.is_some()) << 1);
        to.extend(stamp.to_le_bytes());
        to.extend(kept.to_le_bytes());
        to.extend(self.margin.unwrap_or(0).to_le_bytes());
        for number in [self.missed, self.asked, self.first] {
            to.extend(number.to_le_bytes());
        }
        to.extend((news.len() as u16).to_le_bytes());
        news.iter().for_each(|news| part(&mut to, news));
        to.extend(&self.view);
        to
    }
}

impl FromServer {
    /// All but [`Tick`], which has its own.
    pub fn write(&self) -> Vec<u8> {
        match self {
            Self::Waits { loaded } => vec![0, *loaded],
            Self::Elsewhere => vec![1],
            Self::Tick(tick) => {
                let news: Vec<_> = tick.news.iter().map(News::write).collect();
                let news: Vec<_> = news.iter().map(Vec::as_slice).collect();
                tick.write(&news)
            }
        }
    }

    pub fn read(bytes: &[u8]) -> Option<Self> {
        let mut from = From(bytes);
        match from.byte()? {
            0 => {
                let loaded = from.byte()?;
                from.done(Self::Waits { loaded })
            }
            1 => from.done(Self::Elsewhere),
            2 => {
                let flags = from.byte().filter(|flags| *flags < 4)?;
                let stamp = (from.number()?, from.small()?);
                let margin = from.small()? as i16;
                let (missed, asked, first) = (from.number()?, from.number()?, from.number()?);
                let mut news = Vec::new();
                for _ in 0..from.small()? {
                    news.push(News::read(from.part()?)?);
                }
                Some(Self::Tick(Tick {
                    stamp: (flags & 1 != 0).then_some(stamp),
                    margin: (flags & 2 != 0).then_some(margin),
                    missed,
                    asked,
                    first,
                    news,
                    view: from.0.into(),
                }))
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use backup_sim::protocol::Event;
    use backup_sim::utils::rng::Rng;

    use super::*;

    fn games() -> Vec<FromGame> {
        let commands = [1, 0, -1].map(|forward| Command {
            forward,
            ..Command::default()
        });
        vec![
            FromGame::Here {
                raid: Uuid::new_v4(),
                has_loaded: true,
                heard: None,
            },
            FromGame::Here {
                raid: Uuid::new_v4(),
                has_loaded: false,
                heard: Some(77),
            },
            FromGame::Does(Does {
                stamp: 1,
                seen: 2,
                heard: 3,
                late: 700,
                asks: vec![(4, Ask::Open(None)), (5, Ask::Use(7)), (6, Ask::Close)],
                first: 5,
                commands: commands.into(),
            }),
            FromGame::Away,
        ]
    }

    fn servers() -> Vec<FromServer> {
        let told = Told {
            who: Some(1),
            event: Event::Jumped,
        };
        vec![
            FromServer::Waits { loaded: 5 },
            FromServer::Elsewhere,
            FromServer::Tick(Tick {
                stamp: Some((9, 8)),
                margin: Some(-3),
                missed: 7,
                asked: 6,
                first: 5,
                news: vec![
                    News::Told(100, vec![told, told]),
                    News::Answer(Answer::Done(3)),
                    News::Told(101, vec![]),
                ],
                view: vec![1, 2, 3],
            }),
            FromServer::Tick(Tick::default()),
        ]
    }

    #[test]
    fn everything_comes_as_it_was_said() {
        for one in games() {
            assert_eq!(FromGame::read(&one.write()), Some(one));
        }
        for one in servers() {
            assert_eq!(FromServer::read(&one.write()), Some(one));
        }
    }

    #[test]
    fn nonsense_does_no_harm() {
        let mut rng = Rng::new(5);
        let all = games().iter().map(FromGame::write).collect::<Vec<_>>();
        let more = servers().iter().map(FromServer::write).collect::<Vec<_>>();
        for good in all.iter().chain(&more) {
            for end in 0..good.len() {
                let _ = (FromGame::read(&good[..end]), FromServer::read(&good[..end]));
            }
            for _ in 0..2000 {
                let mut bad = good.clone();
                let at = rng.below(bad.len() as u32) as usize;
                bad[at] = rng.below(256) as u8;
                let _ = (FromGame::read(&bad), FromServer::read(&bad));
            }
        }
        let mut long = games()[0].write();
        long.push(0);
        assert_eq!(FromGame::read(&long), None);
    }
}
