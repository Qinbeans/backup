//! What a game and the server say to each other while a raid goes on, as bytes. What is in a raid
//! is put into bytes by the rules themselves, see [`wire`], and this only says what goes with it.
//!
//! Over one connection nothing is lost, and everything comes in its order. Reading never panics,
//! whatever comes. If there is nothing in it, the connection is of no use any more.

use backup_sim::protocol::{Command, Told};
use backup_sim::wire;
use uuid::Uuid;

/// The longest name of a thing.
const LONGEST: usize = 64;
/// How many deeds go into one message.
pub const MOST_DEEDS: usize = 16;

/// Something that a player does with their things. It has a number, and is said until the server
/// has heard of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Deed {
    /// Use one of this kind to get better.
    Use(String),
}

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
    pub deeds: Vec<(u32, Deed)>,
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
    /// Deeds up to this one are done.
    pub deeds: u32,
    /// What happened, by step, and the number of the first of these messages.
    pub first: u32,
    pub told: Vec<(u64, Vec<Told>)>,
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
        let count = self.small()?;
        self.take(count.into())
    }

    fn done<T>(self, it: T) -> Option<T> {
        self.0.is_empty().then_some(it)
    }
}

fn part(to: &mut Vec<u8>, bytes: &[u8]) {
    // Nothing that is written here is as long as that.
    let count = u16::try_from(bytes.len()).unwrap_or(u16::MAX);
    to.extend(count.to_le_bytes());
    to.extend(&bytes[..count.into()]);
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
                let deeds = &does.deeds[..does.deeds.len().min(MOST_DEEDS)];
                to.push(deeds.len() as u8);
                for (number, deed) in deeds {
                    to.extend(number.to_le_bytes());
                    match deed {
                        Deed::Use(kind) => {
                            to.push(0);
                            part(&mut to, kind.as_bytes());
                        }
                    }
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
                let count = from.byte().filter(|n| usize::from(*n) <= MOST_DEEDS)?;
                let mut deeds = Vec::new();
                for _ in 0..count {
                    let number = from.number()?;
                    let deed = match from.byte()? {
                        0 => {
                            let kind = from.part().filter(|kind| kind.len() <= LONGEST)?;
                            Deed::Use(String::from_utf8(kind.into()).ok()?)
                        }
                        _ => return None,
                    };
                    deeds.push((number, deed));
                }
                let (first, commands) = wire::read_commands(from.0)?;
                Some(Self::Does(Does {
                    stamp,
                    seen,
                    heard,
                    deeds,
                    first,
                    commands,
                }))
            }
            2 => from.done(Self::Away),
            _ => None,
        }
    }
}

impl Tick {
    /// `told` is as the rules have written it, as it may be sent more than once.
    pub fn write(&self, told: &[&[u8]]) -> Vec<u8> {
        let mut to = vec![2];
        let (stamp, kept) = self.stamp.unwrap_or((0, 0));
        to.push(u8::from(self.stamp.is_some()) | u8::from(self.margin.is_some()) << 1);
        to.extend(stamp.to_le_bytes());
        to.extend(kept.to_le_bytes());
        to.extend(self.margin.unwrap_or(0).to_le_bytes());
        for number in [self.missed, self.deeds, self.first] {
            to.extend(number.to_le_bytes());
        }
        to.extend((told.len() as u16).to_le_bytes());
        told.iter().for_each(|told| part(&mut to, told));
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
                let told = tick.told.iter();
                let told: Vec<_> = told.map(|(at, told)| wire::write_told(*at, told)).collect();
                let told: Vec<_> = told.iter().map(Vec::as_slice).collect();
                tick.write(&told)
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
                let (missed, deeds, first) = (from.number()?, from.number()?, from.number()?);
                let mut told = Vec::new();
                for _ in 0..from.small()? {
                    told.push(wire::read_told(from.part()?)?);
                }
                Some(Self::Tick(Tick {
                    stamp: (flags & 1 != 0).then_some(stamp),
                    margin: (flags & 2 != 0).then_some(margin),
                    missed,
                    deeds,
                    first,
                    told,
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
                deeds: vec![(4, Deed::Use("placeholder:bandage".into()))],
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
                deeds: 6,
                first: 5,
                told: vec![(100, vec![told, told]), (101, vec![])],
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
