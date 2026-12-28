//! The raid that is played: one alone, which goes on here and is written down, or one with others,
//! which goes on at the server.

use std::ops::Deref;

use backup_recording::{Ending, Gun, Recorded};
use backup_sim::health::{Armour, Medicine};
use backup_sim::player::{KINDS, Loaded, Magazine, Weapon};
use backup_sim::protocol::{Commands, Told};
use backup_sim::raid::Raid;

use crate::online::live::Live;

pub enum Underway {
    Alone(Box<Recorded>),
    Together(Box<Live>),
}

impl Deref for Underway {
    type Target = Raid;

    fn deref(&self) -> &Raid {
        match self {
            Self::Alone(raid) => raid,
            Self::Together(raid) => raid,
        }
    }
}

impl Underway {
    pub fn live(&mut self) -> Option<&mut Live> {
        match self {
            Self::Alone(_) => None,
            Self::Together(live) => Some(live),
        }
    }

    /// Whether it is written down here what becomes of the player. The server does that otherwise.
    pub fn is_alone(&self) -> bool {
        matches!(self, Self::Alone(_))
    }

    /// How fast time goes in it.
    pub fn rate(&self) -> f32 {
        match self {
            Self::Alone(_) => 1.0,
            Self::Together(live) => live.rate(),
        }
    }

    pub fn is_cut(&self) -> bool {
        match self {
            Self::Alone(_) => false,
            Self::Together(live) => live.is_cut(),
        }
    }

    /// Let one step pass. What others do comes from the server.
    pub fn step_all(&mut self, commands: &Commands) -> Vec<Told> {
        match self {
            Self::Alone(raid) => raid.step_all(commands),
            Self::Together(live) => {
                let own = commands[usize::from(live.me())];
                live.step(&own.unwrap_or_default())
            }
        }
    }

    /// Use one of this kind. Returns whether they begin to.
    pub fn treat(&mut self, kind: &str, medicine: Medicine) -> bool {
        match self {
            Self::Alone(raid) => raid.treat(medicine),
            Self::Together(live) => live.treat(kind, medicine),
        }
    }

    /// Its end, once, as it is written down.
    pub fn finish(&mut self) -> Option<(Vec<u8>, Ending)> {
        match self {
            Self::Alone(raid) => raid.finish(),
            Self::Together(_) => None,
        }
    }

    /// Only what goes on here can be changed from here.
    fn alone(&mut self, change: impl FnOnce(&mut Recorded)) {
        if let Self::Alone(raid) = self {
            change(raid);
        }
    }

    pub fn restock(
        &mut self,
        magazines: Vec<Magazine>,
        shells: [u16; KINDS],
        inside: [Option<Magazine>; 2],
    ) {
        self.alone(|raid| raid.restock(magazines, shells, inside));
    }

    pub fn carry(&mut self, place: u8, carried: Option<(Gun, Weapon, Loaded)>) {
        self.alone(|raid| raid.carry(place, carried));
    }

    pub fn wear(&mut self, armour: [Armour; 4], plates: [Armour; 2]) {
        self.alone(|raid| raid.wear(armour, plates));
    }

    pub fn burden(&mut self, grams: u32) {
        self.alone(|raid| raid.burden(grams));
    }

    pub fn search(&mut self, who: Option<u8>) {
        self.alone(|raid| raid.search(who));
    }

    pub fn open(&mut self, number: u16) {
        self.alone(|raid| raid.open(number));
    }

    pub fn close(&mut self) {
        self.alone(Recorded::close);
    }
}
