//! What somebody who plays far from where the raid goes on has fired, as they see it fly. What it hits
//! on their own screen is shown at once. What that really does, the raid says later.

use std::collections::VecDeque;

use super::past::Seen;
use super::shooting::{self, FLYING, Volley};
use super::striking;
use crate::enemies::Enemy;
use crate::level::Level;
use crate::player::Strike;
use crate::protocol::{Command, Event, Events, Snapshot, Told};
use crate::utils::vec3::Vec3;

/// So many hits are waited for at most.
const MOST: usize = 64;

/// What leaves the hands of a player in one step.
#[derive(Clone, Debug)]
pub(crate) enum Leaves {
    Shot(Box<Volley>),
    /// From this eye, and with this command.
    Strike(Strike, Vec3, Command),
}

/// Somebody who was hit, by their number and how many had that before, at a step of the raid.
#[derive(Clone, Copy, Debug)]
struct Hurt {
    who: usize,
    before: u16,
    step: u32,
}

#[derive(Clone, Debug)]
pub struct Shots {
    flying: Box<[Option<Volley>; FLYING]>,
    hurt: VecDeque<Hurt>,
}

impl Default for Shots {
    fn default() -> Self {
        Self {
            flying: Box::new([None; FLYING]),
            hurt: VecDeque::new(),
        }
    }
}

impl Shots {
    /// Let one step pass, the one with this number in the raid. `seen` is what this player sees, and
    /// `leaves` what they have done in it. Returns what of that hits a wall or an enemy there. It never
    /// says that somebody was killed, or anything of the other players.
    pub(crate) fn step(
        &mut self,
        (level, seen): (&Level, &Snapshot),
        who: u8,
        step: u32,
        leaves: Vec<Leaves>,
    ) -> Vec<Event> {
        if leaves.is_empty() && self.flying.iter().all(Option::is_none) {
            return Vec::new();
        }
        let mut events = Events::default();
        let (mut enemies, mut players) = (seen.enemies, seen.players);
        for one in leaves {
            match one {
                Leaves::Shot(volley) => {
                    shooting::launch(&mut self.flying, who, *volley);
                }
                Leaves::Strike(strike, eye, command) => {
                    let enemies = (&mut enemies[..], Seen::Now);
                    striking::land(level, who, enemies, eye, &command, strike, &mut events);
                }
            }
        }
        let flying = &mut self.flying;
        shooting::fly(level, None, flying, &mut enemies, &mut players, &mut events);
        let mut own = Vec::new();
        for told in events.all.into_iter().filter(|told| told.who == Some(who)) {
            let Told { mut event, .. } = told;
            match &mut event {
                Event::Wounded { who, wound, .. } => {
                    wound.killed = false;
                    self.feels(&enemies[usize::from(*who)], usize::from(*who), step);
                }
                Event::Struck { .. } | Event::Knocked { .. } => {}
                _ => continue,
            }
            own.push(event);
        }
        own
    }

    fn feels(&mut self, one: &Option<Enemy>, who: usize, step: u32) {
        let Some(one) = one.as_ref().filter(|one| one.shows_it()) else {
            return;
        };
        if self.hurt.len() == MOST {
            self.hurt.pop_front();
        }
        let before = one.before();
        self.hurt.push_back(Hurt { who, before, step });
    }

    /// Let what this player has fired be where they see it.
    pub(crate) fn show_flying(&self, who: u8, seen: &mut Snapshot) {
        let places = seen.flying.iter_mut().zip(self.flying.iter()).enumerate();
        for (_, (shown, own)) in places.filter(|(place, _)| Volley::by(*place) == who) {
            *shown = *own;
        }
    }

    /// Let whoever was hit be seen to feel it, until the raid itself shows what that did. `at` is the
    /// step of the raid that `seen` shows.
    pub(crate) fn show(&mut self, seen: &mut Snapshot, at: f64) {
        self.hurt.retain(|one| f64::from(one.step) > at);
        for one in &self.hurt {
            let enemy = seen.enemies[one.who].as_mut();
            if let Some(enemy) = enemy.filter(|enemy| enemy.before() == one.before) {
                enemy.seem_hurt();
            }
        }
    }
}
