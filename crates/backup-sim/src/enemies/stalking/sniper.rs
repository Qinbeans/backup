//! Somebody on a height with a long gun. They watch, and whoever is noticed is aimed at for a while
//! before the shot falls. After a few of them they are somewhere else.

use super::{Stalks, eye};
use crate::STEP_RATE;
use crate::enemies::behaviour::{Around, GIVES_UP};
use crate::enemies::{Enemy, Mood};
use crate::player::Player;
use crate::protocol::{Did, Event};
use crate::utils::rng::Rng;
use crate::utils::vec3::Vec3;

/// The least and the most steps they stay at one place where nothing happens, and how long they
/// look for whoever they have heard or lost.
const STAYS: [u32; 2] = [STEP_RATE * 35, STEP_RATE * 75];
const SEARCHES: u16 = (STEP_RATE * 14) as u16;
/// So long they keep aiming at where somebody was.
const WAITS: u16 = 40;
/// Whoever is nearer than this, in metres, is shot at without going anywhere first.
const CLOSE: f32 = 45.0;
/// How far the next place is, in metres, and how far from others and from the player.
const NEXT: [f32; 2] = [25.0, 190.0];
const APART: f32 = 45.0;
const AWAY: f32 = 60.0;
/// So many places are drawn, and from so many of them they think of what can be seen.
const DRAWN: usize = 40;
const THOUGHT: usize = 8;

impl Enemy {
    pub(super) fn lie_in_wait(
        &mut self,
        stalks: &Stalks,
        around: &mut Around,
        player: &Player,
        rng: &mut Rng,
        events: &mut Vec<Event>,
    ) {
        let away = (player.position - self.position).length();
        let knows = self.stalk.knows();
        let is_on_the_way = matches!(self.mood, Mood::Roaming | Mood::Hunting);
        if self.stalk.is_hit && away > CLOSE && !is_on_the_way {
            return self.move_on(around, player, true, rng);
        }
        match self.mood {
            Mood::Standing if knows => self.become_(Mood::Startled),
            Mood::Standing if self.stalk.is_fresh(1) => self.become_(Mood::Searching),
            Mood::Standing => {
                self.look_around(around, rng);
                let [least, most] = STAYS;
                let own = self.position.x.to_bits() ^ (u32::from(self.number) * 977);
                if u32::from(self.since) > least + own % (most - least) {
                    self.move_on(around, player, false, rng);
                }
            }
            Mood::Searching => {
                self.turn_to(self.stalk.last);
                if knows {
                    self.become_(Mood::WindingUp);
                    self.warn(events);
                } else if self.since > SEARCHES {
                    match rng.below(3) {
                        0 => self.become_(Mood::Standing),
                        _ => self.move_on(around, player, false, rng),
                    }
                }
            }
            Mood::Startled => {
                self.turn_to(self.stalk.last);
                if self.since >= self.kind.startled {
                    self.become_(Mood::WindingUp);
                    self.warn(events);
                }
            }
            Mood::WindingUp => {
                self.turn_to(self.stalk.last);
                if !self.stalk.sees && self.stalk.age > WAITS {
                    self.become_(Mood::Searching);
                } else if self.since >= self.aims(player)
                    && self.stalk.knows()
                    && self.is_facing(player.position)
                    && !self.is_blocked(around, player)
                {
                    self.fire(stalks, player, rng, events);
                    self.become_(Mood::Recovering);
                }
            }
            Mood::Recovering => {
                let is_empty = self.stalk.left == 0;
                let Self { kind, stalk, .. } = self;
                let takes = match is_empty {
                    true => stalks.reloads,
                    false => kind.attack.recover,
                };
                let is_off_balance = self.since_shot > self.since;
                if self.since < if is_off_balance { 30 } else { takes } {
                    return;
                }
                if is_empty {
                    stalk.left = stalks.holds;
                }
                // Not after the same number every time.
                let leaves = stalks.leaves_after + rng.below(2) as u8;
                if stalk.shots >= leaves && away > CLOSE {
                    self.move_on(around, player, true, rng);
                } else {
                    self.become_(Mood::Searching);
                }
            }
            Mood::Roaming | Mood::Hunting => {
                let speed = match self.mood {
                    Mood::Hunting => self.kind.hunts,
                    _ => self.kind.roams,
                };
                if knows && away < CLOSE {
                    self.become_(Mood::WindingUp);
                    self.warn(events);
                } else if self.go(around, speed, events) || self.since > GIVES_UP {
                    let is_after = self.stalk.is_fresh(40);
                    self.become_(match is_after {
                        true => Mood::Searching,
                        false => Mood::Standing,
                    });
                }
            }
            _ => self.become_(Mood::Standing),
        }
    }

    pub(super) fn warn(&self, events: &mut Vec<Event>) {
        let (who, at, did) = (self.number, self.position, Did::WoundUp);
        events.push(Event::Enemy { who, at, did });
    }

    /// Go to another height: one from where one sees the place where the player was, if they know
    /// of any, and not too near it.
    fn move_on(&mut self, around: &Around, player: &Player, in_haste: bool, rng: &mut Rng) {
        self.stalk.shots = 0;
        let knows_of = self.stalk.is_fresh(120);
        let last = self.stalk.last;
        let lookouts = &around.level.lookouts;
        let drawn = (0..DRAWN).filter_map(|_| {
            let any = rng.below(lookouts.len().max(1) as u32) as usize;
            lookouts.get(any).copied()
        });
        let [near, far] = NEXT;
        let reach = self.kind.attack.reach;
        let fits = |at: &Vec3| {
            let off = (*at - self.position).length();
            let from_last = (*at - last).length();
            (near..far).contains(&off)
                && (*at - player.position).length() > AWAY
                && (!knows_of || from_last < reach * 0.95)
                && !self.is_someones(around, *at, APART)
        };
        let drawn: Vec<Vec3> = drawn.filter(fits).take(THOUGHT).collect();
        let sees = |at: &&Vec3| around.level.is_seen(eye(**at), eye(last));
        let best = match knows_of {
            true => drawn.iter().find(sees).or(drawn.first()),
            false => drawn.first(),
        };
        match best {
            Some(at) => {
                self.goal = *at;
                self.become_(if in_haste {
                    Mood::Hunting
                } else {
                    Mood::Roaming
                });
            }
            None => self.become_(if knows_of {
                Mood::Searching
            } else {
                Mood::Standing
            }),
        }
    }
}
