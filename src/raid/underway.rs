//! The raid that is played: one alone, which goes on here and is written down, or one with others,
//! which goes on at the server. The range is neither: nothing of it is written down or told.

use std::ops::Deref;

use backup_recording::{Ending, Recorded};
use backup_sim::health::{Armour, PLATES};
use backup_sim::player::{KINDS, Magazine};
use backup_sim::protocol::{Change, Commands, Told};
use backup_sim::raid::Raid;

use crate::content::kit::Gun;
use crate::loot::Rules;
use crate::online::live::Live;

pub enum Underway {
    Alone(Box<Recorded>),
    Together(Box<Live>),
    Range(Box<Raid>),
}

impl Deref for Underway {
    type Target = Raid;

    fn deref(&self) -> &Raid {
        match self {
            Self::Alone(raid) => raid,
            Self::Together(raid) => raid,
            Self::Range(raid) => raid,
        }
    }
}

/// Of a raid with others, the server tells its own rules.
impl Rules for Underway {
    fn raid(&self) -> &Raid {
        self
    }

    fn change(&mut self, who: u8, change: Change, gun: Option<&Gun>) -> bool {
        match self {
            Self::Alone(raid) => raid.as_mut().change(who, change, gun),
            Self::Together(_) => false,
            Self::Range(raid) => Raid::change(raid, who, &change),
        }
    }
}

impl Underway {
    pub fn live(&mut self) -> Option<&mut Live> {
        match self {
            Self::Alone(_) | Self::Range(_) => None,
            Self::Together(live) => Some(live),
        }
    }

    /// The rules of the range, if that is what it is.
    pub fn range(&mut self) -> Option<&mut Raid> {
        match self {
            Self::Range(raid) => Some(raid),
            Self::Alone(_) | Self::Together(_) => None,
        }
    }

    /// Whether it is written down here what becomes of the player. The server does that otherwise.
    pub fn is_alone(&self) -> bool {
        matches!(self, Self::Alone(_))
    }

    /// How fast time goes in it.
    pub fn rate(&self) -> f32 {
        match self {
            Self::Alone(_) | Self::Range(_) => 1.0,
            Self::Together(live) => live.rate(),
        }
    }

    pub fn is_cut(&self) -> bool {
        match self {
            Self::Alone(_) | Self::Range(_) => false,
            Self::Together(live) => live.is_cut(),
        }
    }

    /// Let one step pass. What others do comes from the server.
    pub fn step_all(&mut self, commands: &Commands) -> Vec<Told> {
        match self {
            Self::Alone(raid) => raid.step_all(commands),
            Self::Range(raid) => raid.step_all(commands),
            Self::Together(live) => {
                let own = commands[usize::from(live.me())];
                live.step(&own.unwrap_or_default())
            }
        }
    }

    /// Its end, once, as it is written down.
    pub fn finish(&mut self) -> Option<(Vec<u8>, Ending)> {
        match self {
            Self::Alone(raid) => raid.finish(),
            Self::Together(_) | Self::Range(_) => None,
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
        chambers: [Option<u8>; 2],
    ) {
        self.alone(|raid| raid.restock(magazines, shells, inside, chambers));
    }

    pub fn wear(&mut self, armour: [Armour; 4], plates: [Armour; PLATES]) {
        self.alone(|raid| raid.wear(armour, plates));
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
