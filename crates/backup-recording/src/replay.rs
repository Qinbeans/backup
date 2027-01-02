use backup_sim::explosives::{GRENADES, Grenade, Grenades};
use backup_sim::protocol::{Command, Event};
use backup_sim::raid::Raid;

use crate::begin::{Begin, Gun};
use crate::bytes::Reader;
use crate::play::{self, Call, Entry};
use crate::recorded::Progress;
use crate::{Ending, MOST_BYTES, MOST_STEPS, Wrong};

/// Knows what the names in a recording stand for. Everything asked of it may be nonsense.
pub trait Book {
    /// The hash over its numbers.
    fn pack(&self) -> u64;
    fn weapon(&self, gun: &Gun) -> Option<backup_sim::player::Weapon>;
    /// The launcher that is under this gun, if it has one.
    fn under(&self, gun: &Gun) -> Option<backup_sim::player::Weapon>;
    /// What the grenades are like, by their numbers.
    fn grenades(&self) -> [Option<Grenade>; GRENADES];
    /// The raid at its beginning. The weapons are in the loadout already.
    fn raid(&self, begin: &Begin) -> Option<Raid>;
}

/// What has just happened in a raid that is played again.
#[derive(Clone, Debug, PartialEq)]
pub enum Happened {
    Step(Vec<Event>),
    Call(Box<Call>),
}

/// Plays a recording again, one thing after the other.
pub struct Replay<'a, B> {
    from: Reader<'a>,
    book: &'a B,
    begin: Begin,
    raid: Raid,
    progress: Progress,
    last: Command,
    /// Steps with the last command that are still to come.
    same: u32,
    ending: Option<Ending>,
}

impl<'a, B: Book> Replay<'a, B> {
    pub fn new(bytes: &'a [u8], book: &'a B) -> Result<Self, Wrong> {
        if bytes.len() > MOST_BYTES {
            return Err(Wrong::TooLong);
        }
        let mut from = Reader::new(bytes);
        let mut begin = Begin::read(&mut from)?;
        if begin.pack != book.pack() {
            return Err(Wrong::OtherVersion);
        }
        for (weapon, gun) in begin.loadout.weapons.iter_mut().zip(&begin.guns) {
            let known = gun.as_ref().map(|gun| book.weapon(gun));
            *weapon = known.map(|w| w.ok_or(Wrong::Unknown("gun"))).transpose()?;
        }
        for (under, gun) in begin.loadout.under.iter_mut().zip(&begin.guns) {
            *under = gun.as_ref().and_then(|gun| book.under(gun));
        }
        let left = begin.loadout.grenades.all();
        begin.loadout.grenades = Grenades::new(book.grenades(), left);
        let raid = book.raid(&begin).ok_or(Wrong::Unknown("raid"))?;
        Ok(Self {
            from,
            book,
            progress: Progress::new(&raid),
            begin,
            raid,
            last: Command::default(),
            same: 0,
            ending: None,
        })
    }

    pub fn begin(&self) -> &Begin {
        &self.begin
    }

    /// As it is now.
    pub fn raid(&self) -> &Raid {
        &self.raid
    }

    /// How it ended, once nothing more happens.
    pub fn ending(&self) -> Option<Ending> {
        self.ending
    }

    /// Let the next thing happen. None once it has ended just as the recording says.
    pub fn go_on(&mut self) -> Result<Option<Happened>, Wrong> {
        if self.same > 0 {
            self.same -= 1;
            return self.step().map(Some);
        }
        if self.ending.is_some() {
            return Ok(None);
        }
        match play::read(&mut self.from, &self.last)? {
            Entry::Same(0) => Err(Wrong::Broken("nothing happens")),
            Entry::Same(steps) => {
                self.same = steps - 1;
                self.step().map(Some)
            }
            Entry::Step(command) => {
                self.last = command;
                self.step().map(Some)
            }
            Entry::Call(call) => {
                self.call(&call)?;
                Ok(Some(Happened::Call(call)))
            }
            Entry::End(said) => {
                let ending = self.progress.end(&self.raid);
                let differs = |what| Err(Wrong::Differs(what));
                if ending.outcome != said.outcome {
                    return differs("how it ends");
                } else if ending.steps != said.steps {
                    return differs("how long it takes");
                } else if ending.kills != said.kills {
                    return differs("who is killed");
                } else if ending.health != said.health {
                    return differs("how the player is");
                } else if ending.trail != said.trail {
                    return differs("what happens in it");
                }
                self.ending = Some(ending);
                Ok(None)
            }
        }
    }

    fn step(&mut self) -> Result<Happened, Wrong> {
        self.is_going_on()?;
        if self.progress.steps >= MOST_STEPS {
            return Err(Wrong::TooLong);
        }
        let events = self.raid.step(&self.last);
        self.progress.follow(&self.raid, &events);
        Ok(Happened::Step(events))
    }

    fn is_going_on(&self) -> Result<(), Wrong> {
        match self.raid.is_over() {
            true => Err(Wrong::Differs("it was over before")),
            false => Ok(()),
        }
    }

    fn call(&mut self, call: &Call) -> Result<(), Wrong> {
        self.is_going_on()?;
        match call {
            Call::Restock {
                magazines,
                shells,
                inside,
                chambers,
            } => {
                let magazines = magazines.iter().copied();
                self.raid.restock(magazines, *shells, *inside, *chambers);
            }
            Call::Carry { place, carried } => {
                if *place > 1 {
                    return Err(Wrong::Broken("nobody has a third hand"));
                }
                let under = carried.as_ref().and_then(|(gun, _)| self.book.under(gun));
                let carried = carried.as_ref().map(|(gun, loaded)| {
                    let weapon = self.book.weapon(gun).ok_or(Wrong::Unknown("gun"))?;
                    Ok((weapon, *loaded))
                });
                self.raid.carry(*place, carried.transpose()?, under);
            }
            Call::Wear { armour, plates } => self.raid.wear(*armour, *plates),
            Call::Burden(grams) => self.raid.burden(*grams),
            Call::Grenades(left) => self.raid.grenades(*left),
            Call::Treat(medicine) => {
                if !self.raid.treat(*medicine) {
                    return Err(Wrong::Differs("there is nothing to treat"));
                }
            }
            Call::Search(Some(who)) => self.raid.searched(*who),
            Call::Search(None) | Call::Open(_) | Call::Close => {}
        }
        Ok(())
    }
}
