//! The best of the raiders. They look for somebody as a hunter does, but do not stay where they
//! have shot from: they get behind something, load there, and come from another side.

use super::{Stalks, eye};
use crate::STEP_RATE;
use crate::enemies::behaviour::Around;
use crate::enemies::{Enemy, Mood, Whom};
use crate::protocol::Events;
use crate::utils::angle::Turn;
use crate::utils::rng::Rng;
use crate::utils::vec3::Vec3;

/// They learn about where a player is after so many seconds without a trace of them, and so far
/// off it may be, as a part of how far away that is.
const TOLD_AFTER: u32 = 20;
const TOLD_ABOUT: f32 = 0.15;
/// Whoever is hit from nearer than this, in metres, shoots back and does not run.
const CLOSE: f32 = 14.0;
/// So far around they look for something to get behind, in metres, and at so many places.
const AROUND: f32 = 9.0;
const THOUGHT: usize = 24;
/// They do not run there for longer than this, in steps.
const RUNS: u16 = (STEP_RATE * 6) as u16;
/// Nobody turns their back to somebody as near as this, in metres.
const CORNERED: f32 = 6.0;
/// So far from a place there is something to get behind, in metres, or there is not.
const BESIDE: f32 = 2.5;

/// Whether one step or two from there somebody at `from` does not see one.
pub(super) fn has_cover_beside(around: &Around, at: Vec3, from: Vec3) -> bool {
    (0..8u16).any(|i| {
        let (sin, cos) = Turn(i << 13).sin_cos();
        let beside = at + Vec3::new(sin, 0.0, cos) * BESIDE;
        let stands = around.paths.stands(beside, 1.0);
        stands.is_some_and(|at| !around.level.is_seen(eye(at), eye(from)))
    })
}

impl Enemy {
    /// Get behind something, and stay there until they are ready. Returns whether that is all they
    /// do in this step.
    pub(super) fn keeps_hidden(
        &mut self,
        stalks: &Stalks,
        around: &mut Around,
        whom: &Whom,
        rng: &mut Rng,
        events: &mut Events,
    ) -> bool {
        if whom.is_dead {
            self.stalk.hides = false;
            return false;
        }
        let away = (whom.position - self.position).length();
        if !self.stalk.hides {
            let is_out = self.stalk.left == 0 || self.stalk.shots >= stalks.leaves_after;
            let is_done = self.mood == Mood::Recovering && self.since == 1 && is_out;
            let is_shot_at = self.stalk.is_hit && away > CLOSE;
            return (is_done || is_shot_at) && self.hide(around, rng)
                || self.is_told(around, whom, rng);
        }
        let knows = self.stalk.knows() && self.stalk.left > 0;
        match self.mood {
            Mood::Hunting => {
                if knows && away < CORNERED {
                    self.stalk.hides = false;
                    return false;
                }
                let is_there = self.go(around, self.dash(), events);
                if is_there || self.since > RUNS {
                    self.become_(Mood::Recovering);
                }
            }
            Mood::Recovering => {
                self.turn_to(self.stalk.last);
                let loads = self.stalk.left <= stalks.holds / 2;
                let takes = match loads {
                    true => stalks.reloads,
                    false => self.kind.attack.recover,
                };
                let is_time = !loads && self.hears_busy(whom);
                if self.since >= takes || is_time {
                    if loads {
                        self.stalk.left = stalks.holds;
                    }
                    self.stalk.hides = false;
                    self.go_beside(around, whom, rng);
                    // Straight there, before they are done with it.
                    if is_time {
                        self.goal = self.stalk.last;
                        self.become_(Mood::Hunting);
                    }
                } else if knows && self.since > self.kind.startled {
                    // Somebody came around the corner.
                    self.stalk.hides = false;
                    self.become_(Mood::Stalking);
                }
            }
            _ => {
                self.stalk.hides = false;
                return false;
            }
        }
        true
    }

    /// Run to the nearest place where whoever they are after does not see them, if there is one.
    fn hide(&mut self, around: &Around, rng: &mut Rng) -> bool {
        let last = self.stalk.last;
        let drawn = (0..THOUGHT).filter_map(|_| {
            let at = around.paths.anywhere_near(self.position, AROUND, rng)?;
            // Not past them.
            let is_nearer = (at - last).length() < CORNERED;
            (!is_nearer && !self.is_open_to(around, eye(last), at)).then_some(at)
        });
        let far = |at: &Vec3| (*at - self.position).length();
        let Some(at) = drawn.min_by(|a, b| far(a).total_cmp(&far(b))) else {
            return false;
        };
        self.goal = at;
        self.stalk.hides = true;
        self.become_(Mood::Hunting);
        true
    }

    /// Raiders know about where a player is, and so they do not wait for one.
    fn is_told(&mut self, around: &Around, whom: &Whom, rng: &mut Rng) -> bool {
        let looks = !matches!(
            self.mood,
            Mood::Startled | Mood::WindingUp | Mood::Recovering | Mood::Dead
        );
        if !looks || !self.kind.tracks || !whom.is_player() || self.stalk.is_fresh(TOLD_AFTER) {
            return false;
        }
        let off = (whom.position - self.position).length() * TOLD_ABOUT;
        let mut aside = || (rng.below(201) as f32 / 100.0 - 1.0) * off;
        let at = whom.position + Vec3::new(aside(), 0.0, aside());
        self.stalk
            .learn(around.paths.stands(at, 4.0).unwrap_or(whom.position));
        self.stalk.tried = 0;
        self.go_beside(around, whom, rng);
        true
    }
}
