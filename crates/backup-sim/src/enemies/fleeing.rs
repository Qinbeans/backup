//! Animals that do nobody any harm: they graze in small groups, lift their heads when something is
//! near, and run from whoever comes too close and from every shot.

use super::behaviour::{Around, GIVES_UP};
use super::foes::Whom;
use super::{Enemy, Foe, Mood};
use crate::STEP_RATE;
use crate::protocol::{Did, Events};
use crate::utils::angle::Turn;
use crate::utils::rng::Rng;
use crate::utils::vec3::Vec3;
use crate::wire::wire;

/// What the rules have to know about whoever flees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flees {
    /// How near somebody can come who walks upright, in metres.
    pub near: f32,
    /// From how many times as far away as people they hear a shot, in percent.
    pub hears_shots: u16,
    /// How far they run, in metres.
    pub far: f32,
}

/// They look round every so many steps.
const LOOKS: u64 = 6;
/// From this many times as far away they lift their heads.
const WARY: f32 = 1.6;
/// How much further off they notice somebody who runs, and how much later one who hardly moves.
const RUNS: f32 = 1.5;
const STILL: f32 = 0.5;
/// How long they graze at one place, in steps, and how long they listen.
const GRAZES: [u32; 2] = [STEP_RATE * 6, STEP_RATE * 18];
const LISTENS: u16 = (STEP_RATE * 4) as u16;
/// How far they go to graze somewhere else, and how near to each other they stay, in metres.
const GOES: f32 = 12.0;
const TOGETHER: f32 = 9.0;
/// Whoever begins to run takes the others of the group along who are as near as this, in metres.
const TELLS: f32 = 30.0;
/// From a shot this many times as far away as somebody who walks they run. From further off they only
/// lift their heads.
const SHOTS: f32 = 3.0;
/// The others of a group run to this near the place that the first one runs to, in metres.
const BESIDE: f32 = 5.0;
/// Over open ground they go straight ahead, so far at a time, in metres.
const STRAIGHT: f32 = 6.0;
/// So many places to run to are thought of, and how far to the side of straight away they are at most.
const THOUGHT: u32 = 10;
const ASIDE: u32 = 14_000;

/// What an animal does about somebody.
#[derive(Clone, Copy, PartialEq)]
enum Fear {
    /// It lifts its head.
    Wary,
    Runs,
    /// It runs to where another one of the group runs.
    Follows(Vec3),
}

impl Enemy {
    /// Whether it is an animal that only runs away.
    pub fn is_game(&self) -> bool {
        self.kind.flees.is_some()
    }

    /// It has begun to run in this step, from this one.
    pub(super) fn is_startled_by(&self, foe: Foe) -> bool {
        self.is_game() && self.mood == Mood::Hunting && self.since <= 1 && self.foe == foe
    }

    /// Let one step pass for an animal.
    pub(super) fn graze(
        &mut self,
        flees: &Flees,
        around: &mut Around,
        rng: &mut Rng,
        events: &mut Events,
    ) {
        self.held = self.held.saturating_add(1);
        self.knows = 0;
        if let Some((whom, fear)) = self.fears(flees, around, events) {
            if fear != Fear::Wary {
                self.run_from(flees, &whom, fear, around, rng, events);
            } else if matches!(self.mood, Mood::Standing | Mood::Roaming) {
                self.goal = whom.position;
                self.become_(Mood::Searching);
            }
        }
        match self.mood {
            Mood::Standing => {
                let [least, most] = GRAZES;
                let own = self.steps.to_bits() ^ (u32::from(self.number) * 7919);
                if u32::from(self.since) > least + own % (most - least) {
                    self.graze_on(around, rng);
                }
            }
            Mood::Roaming => {
                if self.go(around, self.kind.roams, events) || self.since > GIVES_UP {
                    self.become_(Mood::Standing);
                }
            }
            Mood::Searching => {
                self.turn_to(self.goal);
                if self.since > LISTENS {
                    self.become_(Mood::Standing);
                }
            }
            Mood::Hunting => {
                if self.go(around, self.kind.hunts, events) || self.since > GIVES_UP {
                    self.goal = self.position - self.ahead() * 5.0;
                    self.become_(Mood::Searching);
                }
            }
            Mood::Dead => {}
            // Off balance, as after a hit.
            _ if self.since >= self.kind.attack.recover => self.become_(Mood::Standing),
            _ => {}
        }
    }

    /// The next piece of the way to its goal, where nothing is in between.
    pub(super) fn straight_ahead(&self, around: &Around) -> Option<Vec3> {
        let way = self.goal - self.position;
        let way = Vec3::new(way.x, 0.0, way.z);
        if !self.is_game() || way.length() < STRAIGHT {
            return None;
        }
        let ahead = self.position + way.normalized() * STRAIGHT;
        let place = around.paths.stands(ahead, 1.5)?;
        let is_clear = around.paths.is_clear(around.level, self.position, place);
        is_clear.then_some(place)
    }

    /// Somebody whom it has noticed, and what it does about them.
    fn fears(&mut self, flees: &Flees, around: &Around, events: &Events) -> Option<(Whom, Fear)> {
        let all = around.friends.all;
        let players = || around.players.iter().flatten().copied();
        if let Some(by) = self.struck_by.take() {
            let whom = match by {
                Foe::Player(who) => Some(around.player(who)),
                Foe::Enemy { who, .. } => all.get(usize::from(who))?.as_ref().map(Whom::from),
            };
            return whom.map(|whom| (whom, Fear::Runs));
        }
        let others = all.iter().flatten();
        // Whoever fires now is heard now.
        let fired = |one: &&Enemy| one.since_shot == 0 && !one.is_game();
        let shooters = others.clone().filter(fired).map(Whom::from);
        let mut shooters = shooters.chain(players());
        let heard = shooters.find(|whom| {
            let shot = self.hears_shot(whom, events);
            shot.is_some()
        });
        if let Some(whom) = heard {
            let is_near = (whom.position - self.position).length() < flees.near * SHOTS;
            return Some((whom, if is_near { Fear::Runs } else { Fear::Wary }));
        }
        // The rest of the group runs.
        let runs = others.clone().find(|one| {
            one.is_game()
                && one.stalk.is_with(&self.stalk)
                && one.mood == Mood::Hunting
                && one.since < 30
                && (one.position - self.position).length() < TELLS
        });
        if let Some(one) = runs.filter(|_| self.mood != Mood::Hunting) {
            let whom = match one.foe {
                Foe::Player(who) => around.player(who),
                Foe::Enemy { who, .. } => {
                    let from = all.get(usize::from(who)).and_then(Option::as_ref);
                    from.map_or_else(|| around.nearest_player(self.position), Whom::from)
                }
            };
            return Some((whom, Fear::Follows(one.goal)));
        }
        if (around.step + u64::from(self.number)) % LOOKS != 0 {
            return None;
        }
        let away = |whom: &Whom| (whom.position - self.position).length();
        let alive = others.filter(|one| !one.is_dead() && !one.is_game());
        let near = alive.map(Whom::from).chain(players());
        let near = near.filter(|whom| !whom.is_dead && away(whom) < flees.near * WARY * RUNS);
        let nearest = near.min_by(|a, b| away(a).total_cmp(&away(b)))?;
        let moves = match nearest.velocity.length() {
            speed if speed < 0.8 => STILL,
            speed if speed > 4.0 => RUNS,
            _ => 1.0,
        };
        let notices = flees.near * moves * nearest.shows;
        let is_seen = || around.level.is_seen_by_enemies(self.eye(), nearest.eye);
        let far = away(&nearest);
        // Right beside them it smells them.
        let is_noticed = far < notices * WARY && (far < flees.near * 0.25 || is_seen());
        let fear = if far < notices {
            Fear::Runs
        } else {
            Fear::Wary
        };
        is_noticed.then_some((nearest, fear))
    }

    /// Run away from them, where there is room for that.
    fn run_from(
        &mut self,
        flees: &Flees,
        whom: &Whom,
        fear: Fear,
        around: &Around,
        rng: &mut Rng,
        events: &mut Events,
    ) {
        // Whoever runs already does not turn round for each shot.
        if self.mood == Mood::Hunting && self.since < 60 {
            return;
        }
        if self.mood != Mood::Hunting {
            events.push(self.did(Did::Noticed));
        }
        (self.foe, self.held) = (whom.foe, 0);
        let mut off = self.position - whom.position;
        off.y = 0.0;
        let off = match off.length() < 0.1 {
            true => self.ahead(),
            false => off.normalized(),
        };
        let from = whom.position;
        let places = (0..THOUGHT).filter_map(|i| {
            let turn = rng.below(ASIDE * 2) as i32 - ASIDE as i32;
            let (sin, cos) = Turn::default().turned(turn).sin_cos();
            let way = Vec3::new(off.x * cos - off.z * sin, 0.0, off.x * sin + off.z * cos);
            // Less far if the land ends there.
            let far = flees.far * (1.0 - i as f32 / THOUGHT as f32 * 0.6);
            around
                .paths
                .anywhere_near(self.position + way * far, 4.0, rng)
        });
        let away = |at: &Vec3| (*at - from).length();
        let best = places.max_by(|a, b| away(a).total_cmp(&away(b)));
        let beside = match fear {
            Fear::Follows(goal) => around.paths.anywhere_near(goal, BESIDE, rng),
            _ => None,
        };
        let best = beside.or(best);
        // In a corner it goes anywhere.
        let best = best.or_else(|| around.paths.anywhere_near(self.position, flees.far, rng));
        self.goal = best.unwrap_or(self.position);
        self.become_(Mood::Hunting);
    }

    /// Graze somewhere else, near the first of the group.
    fn graze_on(&mut self, around: &Around, rng: &mut Rng) {
        let first = around.friends.all.iter().flatten().find(|one| {
            one.is_game()
                && !one.is_dead()
                && one.number < self.number
                && one.stalk.is_with(&self.stalk)
        });
        let place = match first {
            Some(first) => around.paths.anywhere_near(first.position, TOGETHER, rng),
            None => around.paths.anywhere_near(self.position, GOES, rng),
        };
        self.goal = place.unwrap_or(self.position);
        self.become_(Mood::Roaming);
    }
}

wire!(struct Flees { near, hears_shots, far });
