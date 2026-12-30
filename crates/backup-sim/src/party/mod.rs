//! The players who are in a raid together, from one to [`MOST_PLAYERS`]. Everybody keeps their
//! number, whatever becomes of them: events, commands and enemies call them by it.

mod ahead;
mod member;

use std::ops::{Index, IndexMut};

pub use ahead::Ahead;
pub use member::{HOLDS_ON, Member, Out};

use crate::level::{BLOCK_SIZE, Level};
use crate::player::{BODY, EYE_HEIGHT, InTheWay, Player};
use crate::utils::angle::Turn;
use crate::utils::vec3::Vec3;
use crate::wire::wire;

/// How many players there can be in a raid.
pub const MOST_PLAYERS: usize = 4;

/// How far from the first one the others begin, in metres, and in how many directions a place is
/// looked for.
const BESIDE: [f32; 4] = [1.2, 1.7, 2.4, 3.2];
const WAYS: u16 = 8;
/// So far from each other they begin at least, in metres.
const APART: f32 = 0.9;

/// All of them. `players[0]` is the body of the first one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Party {
    members: [Option<Member>; MOST_PLAYERS],
}

impl Party {
    /// With nobody but this one.
    pub fn new(first: Player) -> Self {
        Self {
            members: [Some(Member::new(first)), None, None, None],
        }
    }

    /// One more. Returns the number they have from now on, or none if there is no room.
    pub(crate) fn join(&mut self, level: &Level, mut player: Player) -> Option<u8> {
        let number = self.members.iter().position(Option::is_none)?;
        player.position = self.place(level).unwrap_or(level.spawn);
        self.members[number] = Some(Member::new(player));
        Some(number as u8)
    }

    /// A place beside the first one where nobody stands, and nothing is in between.
    fn place(&self, level: &Level) -> Option<Vec3> {
        let eye = Vec3::new(0.0, EYE_HEIGHT, 0.0);
        let ways = (0..WAYS).map(|i| Turn(i * (u16::MAX / WAYS + 1)).sin_cos());
        let mut places = BESIDE.into_iter().flat_map(|far| {
            let around = ways.clone();
            around.map(move |(sin, cos)| level.spawn + Vec3::new(sin * far, 0.0, cos * far))
        });
        places.find_map(|at| {
            let ground = BODY
                .ground(level, at)
                .filter(|_| !BODY.is_stuck(level, at))?;
            let is_free = self.iter().all(|(_, member)| {
                let away = member.player.position - ground;
                away.length() > APART
            });
            let is_open = level.is_open(level.spawn + eye, ground + eye);
            let is_level = (ground.y - level.spawn.y).abs() <= BLOCK_SIZE;
            (is_free && is_open && is_level).then_some(ground)
        })
    }

    /// The bodies of the others, as they are in the way of this one.
    pub(crate) fn beside(&self, who: u8) -> impl Iterator<Item = InTheWay> + Clone + use<> {
        let bodies: [_; MOST_PLAYERS] = std::array::from_fn(|i| {
            let other = i as u8;
            let other = self.get(other).filter(|one| other != who && one.is_there());
            other.map(|other| InTheWay::friend(&other.player))
        });
        bodies.into_iter().flatten()
    }

    /// All of them as this one knows them: only of themselves everything, down to the last bit.
    pub(crate) fn known_to(&self, who: u8) -> Self {
        let known = |(number, member): (u8, &Option<Member>)| {
            let member = member.as_ref()?;
            Some(match number == who {
                true => member.as_known(),
                false => member.as_seen(),
            })
        };
        let mut numbers = 0..;
        Self {
            members: self
                .members
                .each_ref()
                .map(|member| known((numbers.next()?, member))),
        }
    }

    /// The one with this number, whatever has become of them.
    pub fn get(&self, who: u8) -> Option<&Member> {
        self.members.get(usize::from(who))?.as_ref()
    }

    pub fn get_mut(&mut self, who: u8) -> Option<&mut Member> {
        self.members.get_mut(usize::from(who))?.as_mut()
    }

    /// Everybody who has been there from the beginning, with their numbers.
    pub fn iter(&self) -> impl Iterator<Item = (u8, &Member)> + Clone {
        let all = (0u8..).zip(&self.members);
        all.filter_map(|(who, member)| Some((who, member.as_ref()?)))
    }

    /// Those who are neither dead nor gone.
    pub fn living(&self) -> impl Iterator<Item = (u8, &Member)> + Clone {
        self.iter().filter(|(_, member)| member.is_there())
    }

    /// How many there have been from the beginning.
    pub fn count(&self) -> usize {
        self.iter().count()
    }

    /// Everything about them as numbers, to compare them by. What only matters with several, or if
    /// commands are missing, is only there then.
    pub(crate) fn more_numbers(&self) -> impl Iterator<Item = u32> + '_ {
        let is_alone = self.count() == 1;
        let all = self.iter();
        let all = all.filter(move |(_, member)| !is_alone || member.is_late());
        all.flat_map(|(who, member)| [u32::from(who)].into_iter().chain(member.numbers()))
    }
}

impl Index<u8> for Party {
    type Output = Player;

    /// # Panics
    /// If there is nobody with this number.
    fn index(&self, who: u8) -> &Player {
        match self.get(who) {
            Some(member) => &member.player,
            None => panic!("there is no player {who}"),
        }
    }
}

impl IndexMut<u8> for Party {
    fn index_mut(&mut self, who: u8) -> &mut Player {
        match self.get_mut(who) {
            Some(member) => &mut member.player,
            None => panic!("there is no player {who}"),
        }
    }
}

wire!(struct Party { members });
