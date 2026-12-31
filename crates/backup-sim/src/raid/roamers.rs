//! Those who hunt the players, and animals: there from the beginning, and between the waves too.

use super::Raid;
use crate::enemies::{Enemy, Kind, nearest};
use crate::level::collision::Body;
use crate::level::{Level, Paths};
use crate::protocol::{MOST_ENEMIES, Snapshot};
use crate::utils::vec3::Vec3;

/// The body of one lies there until every player is so far from it, in metres.
const LEFT_ALONE: f32 = 70.0;

/// Whoever hunts, and with whom.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Roamer {
    pub kind: Kind,
    /// Those with the same number keep together. 0 is for whoever is alone.
    pub party: u8,
    /// They hold the place of the level that belongs to somebody, and nobody comes for them when they
    /// are dead.
    pub holds: bool,
}

/// All of them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Roamers {
    pub who: Vec<Roamer>,
    /// Steps after which somebody else comes for one who is dead. If it is 0, nobody does.
    pub again: u32,
    /// The number of the first of them.
    first: usize,
}

impl Roamers {
    pub fn new(who: Vec<Roamer>, again: u32) -> Self {
        Self {
            who,
            again,
            first: 0,
        }
    }

    /// Whether an enemy with this number is one of them.
    pub(super) fn has(&self, number: usize) -> bool {
        (self.first..self.first + self.who.len()).contains(&number)
    }

    /// Whether any of them looks for footprints.
    pub(super) fn hunt(&self) -> bool {
        self.who.iter().any(|roamer| roamer.kind.stalks.is_some())
    }

    /// One of them somewhere, far from all players. `whom` is the one it comes for.
    fn place(
        &self,
        i: usize,
        level: &Level,
        paths: &[(Body, Paths)],
        state: &Snapshot,
        whom: &[(u8, Vec3)],
        seed: u64,
    ) -> Option<Enemy> {
        let Roamer { kind, party, holds } = self.who[i];
        let (_, paths) = paths.iter().find(|(body, _)| *body == kind.body)?;
        let (mut others, mut beside) = (Vec::new(), None);
        for (other, roamer) in self.who.iter().enumerate().filter(|(other, _)| *other != i) {
            let one = state.enemies[self.first + other].as_ref();
            if let Some(one) = one.filter(|one| !one.is_dead()) {
                others.push(one.position);
                if party != 0 && roamer.party == party {
                    beside = Some(one.position);
                }
            }
        }
        let number = self.first + i;
        let seed = seed ^ (number as u64) << 24 ^ state.step << 32;
        let players: Vec<Vec3> = whom.iter().map(|(_, at)| *at).collect();
        // Nobody appears next to a player, whoever is there already.
        let is_game = kind.flees.is_some();
        let beside = beside.filter(|at| is_game || nearest(&players, *at) > LEFT_ALONE);
        let own = level.guarded.filter(|_| holds).map(|(middle, _)| middle);
        let new = Enemy::who_hunts(kind, level, paths, &players, &others, (beside, own), seed);
        let who = whom.first().map_or(0, |(who, _)| *who);
        new.map(|new| {
            let new = new.of_party(party).at_post();
            new.numbered(number as u8).sent_for(who)
        })
    }
}

impl Raid {
    /// With others who hunt the players all the time. Only once the waves and the flood are known.
    ///
    /// # Panics
    /// If there are too many.
    pub fn with_roamers(mut self, mut roamers: Roamers) -> Self {
        self.know_ways(roamers.who.iter().map(|roamer| roamer.kind.body));
        roamers.first = self.in_waves() + super::MOST_OF_FLOOD;
        assert!(
            roamers.first + roamers.who.len() <= MOST_ENEMIES,
            "too many enemies"
        );
        for i in 0..roamers.who.len() {
            let whom = self.whom_for(roamers.first + i);
            let new = roamers.place(i, &self.level, &self.paths, &self.state, &whom, self.seed);
            self.put(roamers.first + i, new);
        }
        self.roamers = roamers;
        self
    }

    /// Before the first wave there is nothing but them for so many steps.
    pub fn with_quiet(mut self, steps: u32) -> Self {
        self.quiet = steps;
        self
    }

    /// Somebody else comes for one who has been dead for long.
    pub(super) fn renew_roamers(&mut self) {
        let roamers = &self.roamers;
        // One of them at a time, as a place has to be looked for.
        let count = roamers.who.len() as u64;
        if roamers.again == 0 || count == 0 {
            return;
        }
        if self.state.step % 30 >= count {
            return;
        }
        let i = (self.state.step % count) as usize;
        let whom = self.whom_for(roamers.first + i);
        let players: Vec<Vec3> = whom.iter().map(|(_, at)| *at).collect();
        let is_gone = |one: &Enemy| {
            one.is_dead()
                && u32::from(one.since) >= roamers.again.min(u32::from(u16::MAX))
                && nearest(&players, one.position) > LEFT_ALONE
        };
        let number = roamers.first + i;
        let is_free = match self.state.enemies[number].as_ref() {
            Some(one) => is_gone(one) && !roamers.who[i].holds,
            // Their body has vanished, or there has not been a place for them yet.
            None => self.bodies.vanished(number).is_none_or(|died| {
                self.state.step - died >= roamers.again.into() && !roamers.who[i].holds
            }),
        };
        if is_free {
            let new = roamers.place(i, &self.level, &self.paths, &self.state, &whom, self.seed);
            if new.is_some() {
                self.put(number, new);
            }
        }
    }
}
