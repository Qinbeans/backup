//! Somebody who roams the hills, alone or with another. They go by what they hear and by the
//! footprints they find, and come from the side.

use super::elite::has_cover_beside;
use super::{Role, Stalks, eye, flat};
use crate::STEP_RATE;
use crate::enemies::behaviour::{Around, GIVES_UP};
use crate::enemies::{Enemy, Foe, Mood, Whom};
use crate::protocol::{Did, Event, Events};
use crate::utils::angle::Turn;
use crate::utils::rng::Rng;
use crate::utils::vec3::Vec3;

/// How long they stand around, and how long they look where they have lost somebody, in steps.
const STANDS: u16 = (STEP_RATE * 5) as u16;
const SEARCHES: u16 = (STEP_RATE * 3) as u16;
/// They look into so many places near that, so far around, before they give up.
const PLACES: u8 = 4;
const NEAR: f32 = 17.0;
/// How far they go to the next place when nothing is going on, in metres, and how many of a hundred
/// times it is the nearest to the player of those they think of.
const ROAMS: [f32; 2] = [40.0, 150.0];
const DRIFTS: u32 = 55;
/// And until so many of them it is the way to animals that are no further than this, in metres, to
/// some place so near to them.
const AFTER_GAME: u32 = 85;
const TRACKS: f32 = 250.0;
const NEAR_GAME: f32 = 45.0;
/// They look for footprints, and hear what the other one knows, every so many steps.
const LOOKS: u64 = 12;
/// How far to the side of the player they go, in metres and in steps of a [`Turn`], and how many
/// such places they think of.
const BESIDE: [f32; 2] = [15.0, 40.0];
const ASIDE: [i32; 2] = [8_000, 22_000];
const THOUGHT: usize = 12;
/// Whoever is nearer than this, in metres, is shot at at once, and nobody runs this near.
const CLOSE: f32 = 24.0;
const QUIET: f32 = 55.0;
/// So many of a hundred times that they look they shoot from where they are.
const ENOUGH: u32 = 6;
/// So far from the first of a party the others stay, in metres.
const BEHIND: f32 = 6.0;
/// The player has to be this far from where they were for another plan, in metres.
const MOVED: f32 = 14.0;

/// How far to the side the elite goes: nearer if its gun does not reach as far.
fn in_reach(reach: f32) -> [f32; 2] {
    let [near, far] = BESIDE;
    [near.min(reach * 0.4), far.min(reach * 0.8)]
}

impl Enemy {
    pub(super) fn hunt_down(
        &mut self,
        stalks: &Stalks,
        around: &mut Around,
        whom: &Whom,
        rng: &mut Rng,
        events: &mut Events,
    ) {
        let away = (whom.position - self.position).length();
        let is_time = (around.step + u64::from(self.number)) % LOOKS == 0;
        if is_time {
            self.hear_from_party(around);
        }
        let knows = self.stalk.knows();
        // Something they have only just learned.
        let is_new = self.stalk.is_fresh(1);
        if self.stalk.is_hit && away > CLOSE {
            return self.go_beside(around, whom, rng);
        }
        let is_idle = matches!(self.mood, Mood::Standing | Mood::Roaming | Mood::Searching);
        if is_idle && is_time && !is_new && !knows && self.finds_prints(around) {
            return;
        }
        match self.mood {
            Mood::Standing | Mood::Roaming if knows => self.become_(Mood::Startled),
            Mood::Standing | Mood::Roaming | Mood::Searching if is_new || knows => {
                self.stalk.tried = 0;
                self.go_beside(around, whom, rng);
            }
            Mood::Standing => {
                self.look_around(around, rng);
                if self.since > STANDS {
                    self.roam(around, whom, rng);
                }
            }
            Mood::Roaming => {
                if self.go(around, self.kind.roams, events) || self.since > GIVES_UP {
                    self.become_(Mood::Standing);
                }
            }
            Mood::Searching => {
                self.turn_by(self.next, self.kind.turns / 2);
                if self.since == 1 {
                    let turn = Turn(rng.below(1 << 16) as u16).sin_cos();
                    self.next = self.position + Vec3::new(turn.0, 0.0, turn.1) * 5.0;
                }
                if self.since > SEARCHES {
                    self.stalk.tried += 1;
                    let near = around.paths.anywhere_near(self.stalk.last, NEAR, rng);
                    match near.filter(|_| self.stalk.tried <= PLACES) {
                        Some(at) => {
                            self.goal = at;
                            self.become_(Mood::Stalking);
                        }
                        None => self.become_(Mood::Standing),
                    }
                }
            }
            Mood::Startled => {
                self.turn_to(self.stalk.last);
                if self.since >= self.kind.startled {
                    self.stalk.tried = 0;
                    self.go_beside(around, whom, rng);
                }
            }
            Mood::Stalking | Mood::Hunting => {
                self.follow(around, whom, knows, is_time, rng, events);
            }
            Mood::WindingUp => {
                self.turn_to(self.stalk.last);
                let attack = self.kind.attack;
                if !self.stalk.sees && self.fired == 0 {
                    self.become_(Mood::Stalking);
                } else if self.since >= self.aims(whom) + u16::from(self.fired) * attack.between
                    && self.is_facing(whom.position)
                {
                    let fired = self.fired + 1;
                    self.fire(stalks, around.level, whom, rng, events);
                    self.fired = fired;
                    if fired >= attack.shots || self.stalk.left == 0 {
                        self.become_(Mood::Recovering);
                    }
                }
            }
            Mood::Recovering => {
                let takes = match self.stalk.left {
                    0 => stalks.reloads,
                    _ => self.kind.attack.recover,
                };
                if self.since < takes {
                    return;
                }
                if self.stalk.left == 0 {
                    self.stalk.left = stalks.holds;
                }
                if self.stalk.shots >= stalks.leaves_after || !knows {
                    self.go_beside(around, whom, rng);
                } else {
                    self.become_(Mood::WindingUp);
                }
            }
            _ => self.become_(Mood::Standing),
        }
    }

    /// Be on the way to where the player is, or was.
    fn follow(
        &mut self,
        around: &mut Around,
        whom: &Whom,
        knows: bool,
        is_time: bool,
        rng: &mut Rng,
        events: &mut Events,
    ) {
        let away = (whom.position - self.position).length();
        let is_in_reach = knows && away <= self.kind.attack.reach;
        let is_there = self.is_there(self.goal);
        // Whoever keeps walking is not waited for.
        let is_enough = is_time && rng.below(100) < ENOUGH;
        if is_in_reach && (away < CLOSE || is_there || is_enough) && !self.is_blocked(around, whom)
        {
            self.become_(Mood::WindingUp);
            self.fired = 0;
            events.push(Event::Enemy {
                who: self.number,
                at: self.position,
                did: Did::WoundUp,
            });
            return;
        }
        if is_time && knows && (self.goal - self.stalk.last).length() > BESIDE[1] + MOVED {
            return self.go_beside(around, whom, rng);
        }
        if is_time && !knows && self.finds_prints(around) {
            return;
        }
        let speed = match self.mood {
            Mood::Hunting => self.kind.hunts,
            _ => (self.kind.roams + self.kind.hunts) / 2.0,
        };
        if !self.go(around, speed, events) && self.since < GIVES_UP {
            return;
        }
        // Nobody is where they were thought to be, or the place to shoot from was none.
        let is_beside = (self.goal - self.stalk.last).length() > NEAR;
        if self.stalk.is_fresh(25) && is_beside {
            self.goal = self.stalk.last;
            self.become_(Mood::Stalking);
        } else {
            self.become_(Mood::Searching);
        }
    }

    /// Go to a place from where one sees the player from the side, or to where they were.
    pub(super) fn go_beside(&mut self, around: &Around, whom: &Whom, rng: &mut Rng) {
        self.stalk.shots = 0;
        let last = self.stalk.last;
        let from = flat(self.position - last).normalized();
        // The two of a party come from both sides.
        let own = if self.number % 2 == 0 { 1 } else { -1 };
        let [least, most] = ASIDE;
        let is_elite = (self.kind.stalks).is_some_and(|stalks| stalks.role == Role::Elite);
        let [near, far] = match is_elite {
            true => in_reach(self.kind.attack.reach),
            false => BESIDE,
        };
        let mut places = (0..THOUGHT).filter_map(|i| {
            let turn = least + rng.below((most - least) as u32) as i32;
            let side = if i * 2 < THOUGHT { own } else { -own };
            let (sin, cos) = Turn::default().turned(turn * side).sin_cos();
            let way = Vec3::new(
                from.x * cos - from.z * sin,
                0.0,
                from.x * sin + from.z * cos,
            );
            let off = near + rng.below(100) as f32 / 100.0 * (far - near);
            let at = around.paths.anywhere_near(last + way * off, 2.0, rng)?;
            let is_good =
                around.level.is_seen(eye(at), eye(last)) && !self.is_someones(around, at, BEHIND);
            is_good.then_some(at)
        });
        let first = places.next();
        // The elite would rather have something near it to get behind.
        let has_cover = |at: &Vec3| is_elite && has_cover_beside(around, *at, last);
        let found = match first.filter(|at| !has_cover(at)) {
            Some(open) if is_elite => places.find(has_cover).or(Some(open)),
            _ => first,
        };
        self.goal = found.unwrap_or(last);
        let away = (whom.position - self.position).length();
        // Quietly, once they are near.
        self.become_(match away > QUIET || self.stalk.is_hit {
            true => Mood::Hunting,
            false => Mood::Stalking,
        });
    }

    /// Follow footprints, if there are any here that lead on.
    pub(super) fn finds_prints(&mut self, around: &Around) -> bool {
        // Only those of players are looked for, and the newest ones are followed, whose ever they are.
        if !self.foe.is_player() {
            return false;
        }
        let all = around
            .friends
            .party
            .iter()
            .filter(|(_, member)| member.out.is_none());
        let found = all.filter_map(|(who, member)| {
            let (print, next) = member.trail.found(self.position, self.stalk.followed)?;
            Some((Foe::Player(who), print, next))
        });
        let newest = found.max_by_key(|(foe, print, _)| (print.made, *foe == self.foe));
        let Some((foe, found, next)) = newest else {
            return false;
        };
        if foe != self.foe && around.living().any(|whom| whom.foe == foe) {
            self.foe = foe;
        }
        self.stalk.followed = found.made;
        self.stalk.tried = 0;
        // They know where somebody was, and not that they are still there.
        self.stalk.last = next;
        self.goal = next;
        self.become_(Mood::Stalking);
        true
    }

    /// Whatever one of a party learns, the others know soon.
    pub(super) fn hear_from_party(&mut self, around: &Around) {
        let party = self.stalk.party;
        let others = around.friends.all.iter().flatten();
        let others =
            others.filter(|other| party != 0 && other.stalk.party == party && !other.is_dead());
        // Of several the one who has learned something last.
        let other = others.min_by_key(|other| other.stalk.age);
        let Some((told, foe)) = other.map(|other| (other.stalk, other.foe)) else {
            return;
        };
        if foe != self.foe && (self.stalk.sees || self.stalk.is_fresh(5)) {
            return; // They have somebody of their own.
        }
        if told.age < self.stalk.age.saturating_sub(30) && told.is_fresh(5) {
            (self.stalk.last, self.stalk.age) = (told.last, told.age);
            if foe != self.foe {
                (self.foe, self.held) = (foe, 0);
                self.stalk.sure = 0;
            }
        }
    }

    /// Go on to another place, or after the first of the party.
    fn roam(&mut self, around: &Around, whom: &Whom, rng: &mut Rng) {
        let party = self.stalk.party;
        let mut others = around.friends.all.iter().flatten();
        let first = others.find(|other| {
            party != 0
                && other.stalk.party == party
                && !other.is_dead()
                && other.number < self.number
        });
        if let Some(first) = first {
            let goal = match first.mood {
                Mood::Roaming => first.goal,
                _ => first.position,
            };
            let near = around.paths.anywhere_near(goal, BEHIND, rng);
            self.goal = near.unwrap_or(goal);
            return self.become_(Mood::Roaming);
        }
        let places = &around.level.arrivals.places;
        let [least, most] = ROAMS;
        let mut drawn = Vec::new();
        for _ in 0..24 {
            let any = rng.below(places.len().max(1) as u32) as usize;
            let at = match places.get(any) {
                Some(at) => Some(*at),
                None => around.paths.anywhere_near(self.position, least, rng),
            };
            let off = |at: &Vec3| (*at - self.position).length();
            drawn.extend(at.filter(|at| places.is_empty() || (least..most).contains(&off(at))));
        }
        drawn.truncate(5);
        let nearest = || {
            let away = |at: &Vec3| (*at - whom.position).length();
            let all = drawn.iter().copied();
            all.min_by(|a, b| away(a).total_cmp(&away(b)))
        };
        let game = around.friends.all.iter().flatten();
        let game = game.filter(|one| one.is_game() && !one.is_dead());
        let away = |one: &&Enemy| (one.position - self.position).length();
        let game = game.filter(|one| away(one) < TRACKS);
        let tracks = game.min_by(|a, b| away(a).total_cmp(&away(b)));
        let goal = match (rng.below(100), tracks) {
            (0..DRIFTS, _) => nearest(),
            // They know where animals go, and wait for them there.
            (0..AFTER_GAME, Some(game)) => {
                around.paths.anywhere_near(game.position, NEAR_GAME, rng)
            }
            _ => drawn.first().copied(),
        };
        self.goal = goal.unwrap_or(self.position);
        self.become_(Mood::Roaming);
    }
}
