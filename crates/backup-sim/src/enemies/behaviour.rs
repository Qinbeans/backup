//! What an enemy does with what it knows.

use super::{Attack, Enemy};
use crate::STEP;
use crate::health::Limb;
use crate::level::{BLOCK_SIZE, Level, Paths, collision::eased};
use crate::player::Player;
use crate::protocol::{Did, Event};
use crate::utils::angle::Turn;
use crate::utils::rng::Rng;
use crate::utils::vec3::Vec3;

/// Metres from one footstep to the next, when it walks and when it runs. The clips are made
/// for these, so that no foot slides on the floor.
const WALKS: f32 = 0.55;
const RUNS: f32 = 0.85;
/// It looks for the way anew after this many steps.
const LOOKS_AGAIN: u64 = 10;
/// How near counts as being there, in metres.
const THERE: f32 = 0.12;
/// Steps for which it still knows where somebody went who is out of sight.
pub(super) const REMEMBERS: u16 = 50;
/// The least and the most it stands around.
const STANDS: [u16; 2] = [70, 220];
/// What is left of its speed with a broken leg.
const LIMPS: f32 = 0.4;
/// The share of its shots that still hit with broken arms, and with every breath hard; and how
/// much further aside those of shaking arms go that miss.
const SHAKES: f32 = 0.35;
const HEAVES: f32 = 0.75;
const WILDER: f32 = 2.5;
/// How many of a hundred blows of broken arms miss. Those that land do half as much.
const FUMBLES: u32 = 35;
/// How much further a blow lands than where it begins, in metres: stepping back in time
/// helps, and one step does not.
const LUNGES: f32 = 0.35;
/// It goes to the nearest to the player of so many places to look for them.
const LOOKS_IN: u32 = 5;
/// How fast it falls, in metres a second.
const FALLS: f32 = 8.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mood {
    /// Knows of nobody, and stands around.
    Standing,
    Roaming,
    /// Has just noticed somebody.
    Startled,
    Hunting,
    /// About to hit.
    WindingUp,
    /// Has just hit, or been hit hard.
    Recovering,
    Dead,
}

/// Where it is and what time it is.
pub(crate) struct Around<'a> {
    pub level: &'a Level,
    pub paths: &'a mut Paths,
    pub seed: u64,
    pub step: u64,
}

/// Where it aims, as a part of the height of the eyes.
const CHEST: f32 = 2.0 / 3.0;

/// A hit on a player.
pub(crate) struct Blow {
    pub limb: Limb,
    pub damage: u16,
    pub penetration: u8,
}

impl Enemy {
    pub(super) fn become_(&mut self, mood: Mood) {
        self.mood = mood;
        self.since = 0;
        self.fired = 0;
    }

    /// Let one step pass. `events` has what the player did in it, and gets what the enemy
    /// does.
    pub(crate) fn step(
        &mut self,
        around: &mut Around,
        player: &Player,
        events: &mut Vec<Event>,
    ) -> Option<Blow> {
        self.since = self.since.saturating_add(1);
        self.since_shot = self.since_shot.saturating_add(1);
        self.settle(around.level);
        let much = |is_so| if is_so { 100 } else { 0 };
        self.injuries.step(much(self.heaves()), much(self.shakes()));
        if self.is_dead() {
            return None;
        }
        self.flinching = self.flinching.saturating_sub(1);
        let at = self.position;
        let who = self.number;
        let did = |did| Event::Enemy { who, at, did };
        let (sees, hears) = (
            self.sees(around.level, player),
            !player.health.is_dead()
                // Whoever is hit knows of it, however quiet the shot was.
                && (self.is_flood
                    || self.kind.tracks
                    || self.flinching > 0
                    || self.hears(player, events)),
        );
        self.knows = match sees || hears {
            true => REMEMBERS,
            false => self.knows.saturating_sub(1),
        };
        // Each has chances of its own.
        let own = u64::from(self.number) << 40;
        let mut rng =
            Rng::new(Rng::new(around.seed ^ 0x0045_4e45_4d59).next_u64() ^ around.step ^ own);
        match self.mood {
            Mood::Standing | Mood::Roaming if sees || hears => {
                self.goal = player.position;
                events.push(did(Did::Noticed));
                self.become_(Mood::Startled);
            }
            Mood::Standing => {
                let [least, most] = STANDS;
                // Each its own time, and the same for as long as it stands there.
                let stands = least + (self.steps.to_bits() % u32::from(most - least)) as u16;
                if self.since > stands {
                    self.goal = self.searches(around, player, &mut rng);
                    self.become_(Mood::Roaming);
                }
            }
            Mood::Roaming => {
                if self.go(around, self.kind.roams, events) {
                    self.become_(Mood::Standing);
                }
            }
            Mood::Startled => {
                if sees {
                    self.goal = player.position;
                }
                self.turn_to(self.goal);
                if self.since >= self.kind.startled {
                    self.become_(Mood::Hunting);
                }
            }
            Mood::Hunting => {
                if self.knows > 0 {
                    self.goal = player.position;
                }
                let away = (player.position - self.position).length();
                if sees && away <= self.kind.attack.reach {
                    self.turn_to(player.position);
                    if self.is_facing(player.position) {
                        events.push(did(Did::WoundUp));
                        self.become_(Mood::WindingUp);
                    }
                } else if self.go(around, self.kind.hunts, events) && self.knows == 0 {
                    // Whoever is where it cannot get to is waited for.
                    self.become_(Mood::Standing);
                }
            }
            Mood::WindingUp => {
                self.turn_to(player.position);
                if self.kind.attack.hits.is_some() && !sees {
                    // Whoever gets behind something in time is not shot at.
                    self.become_(Mood::Hunting);
                } else if let Some(hits) = self.kind.attack.hits {
                    let Attack {
                        wind_up,
                        between,
                        shots,
                        ..
                    } = self.kind.attack;
                    if self.since >= wind_up + u16::from(self.fired) * between {
                        events.push(did(Did::Fired));
                        self.fired += 1;
                        self.since_shot = 0;
                        if self.fired >= shots {
                            self.become_(Mood::Recovering);
                        }
                        return self.shoot(around, hits, player, &mut rng, events);
                    }
                } else if self.since >= self.kind.attack.wind_up {
                    events.push(did(Did::Swung));
                    self.become_(Mood::Recovering);
                    let away = (player.position - self.position).length();
                    let lands = away <= self.kind.attack.reach + LUNGES
                        && self.sees(around.level, player)
                        && !(self.shakes() && rng.below(100) < FUMBLES);
                    return lands.then(|| self.blow(&mut rng));
                }
            }
            Mood::Recovering => {
                if self.since >= self.kind.attack.recover {
                    self.become_(Mood::Hunting);
                }
            }
            Mood::Dead => {}
        }
        None
    }

    /// Shoot at a player who can be seen.
    fn shoot(
        &self,
        around: &Around,
        hits: u8,
        player: &Player,
        rng: &mut Rng,
        events: &mut Vec<Event>,
    ) -> Option<Blow> {
        let from = self.position + Vec3::new(0.0, self.kind.eyes - 0.2, 0.0);
        let to = player.position + Vec3::new(0.0, player.eyes * CHEST, 0.0) - from;
        // Half as many from as far as it shoots, and of those half at somebody who runs.
        let far = (to.length() / self.kind.attack.reach).min(1.0);
        let mut chance = f32::from(hits) * (1.0 - far * 0.5) * player.shows();
        if player.velocity.length() > 1.0 {
            chance *= 0.5;
        }
        if self.shakes() {
            chance *= SHAKES;
        }
        if self.heaves() {
            chance *= HEAVES;
        }
        if (rng.below(100) as f32) < chance {
            return Some(Blow {
                limb: match rng.below(12) {
                    0 => Limb::Head,
                    1..=6 => Limb::Torso,
                    7..=9 => Limb::Arms,
                    _ => Limb::Legs,
                },
                damage: self.kind.attack.damage,
                penetration: self.kind.attack.penetration,
            });
        }
        // Past the shoulder, or over the head.
        let ahead = to.normalized();
        let side = Vec3::new(-ahead.z, 0.0, ahead.x);
        let aside = 0.05 + rng.below(100) as f32 * 0.0012;
        let aside = if self.shakes() { aside * WILDER } else { aside };
        let aside = if rng.below(2) == 0 { aside } else { -aside };
        let up = rng.below(100) as f32 * 0.001;
        let past = (ahead + side * aside + Vec3::new(0.0, up, 0.0)).normalized();
        let hit = around.level.first_hit(from, past);
        if hit.block.is_solid() {
            events.push(Event::Struck { hit });
        }
        None
    }

    fn blow(&self, rng: &mut Rng) -> Blow {
        let weak = self.shakes();
        Blow {
            limb: match rng.below(4) {
                0 => Limb::Head,
                _ => Limb::Torso,
            },
            damage: self.kind.attack.damage / if weak { 2 } else { 1 },
            penetration: self.kind.attack.penetration,
        }
    }

    /// Turn towards a place, as far as it can in one step.
    fn turn_to(&mut self, at: Vec3) {
        let away = at - self.position;
        let Some(wanted) = Turn::towards(away.x, away.z) else {
            return;
        };
        let turn = i32::from(wanted.0.wrapping_sub(self.facing.0) as i16);
        let most = i32::from(self.kind.turns);
        self.facing = self.facing.turned(turn.clamp(-most, most));
    }

    /// Where to look next: anywhere, but it comes closer to the player with time.
    fn searches(&self, around: &Around, player: &Player, rng: &mut Rng) -> Vec3 {
        let paths = &*around.paths;
        let places = (0..LOOKS_IN).filter_map(|_| match around.level.arrivals.around {
            Some(far) => paths.anywhere_near(player.position, far, rng),
            None => paths.anywhere(rng),
        });
        let away = |at: &Vec3| (*at - player.position).length();
        let nearest = places.min_by(|a, b| away(a).total_cmp(&away(b)));
        nearest.unwrap_or(self.position)
    }

    /// Fall if there is nothing under it, and get to where it stands after a step.
    fn settle(&mut self, level: &Level) {
        let body = self.kind.body;
        if !body.is_held(level, self.position) {
            (self.position, _) = body.slide(level, self.position, 1, -FALLS * STEP);
        }
        self.lifted = eased(self.lifted);
    }

    /// Walk towards the goal. Returns whether it is there, or cannot get any nearer.
    fn go(&mut self, around: &mut Around, speed: f32, events: &mut Vec<Event>) -> bool {
        let flat = |v: Vec3| Vec3::new(v.x, 0.0, v.z);
        let left = self.goal - self.position;
        if flat(left).length() < THERE && left.y.abs() < BLOCK_SIZE {
            return true;
        }
        let at_next = flat(self.next - self.position).length() < THERE;
        if at_next || self.since <= 1 || (around.step + u64::from(self.number)) % LOOKS_AGAIN == 0 {
            let next = around.paths.next(around.level, self.position, self.goal);
            let Some(next) = next else { return true };
            self.next = next;
        }
        self.turn_to(self.next);
        let way = flat(self.next - self.position);
        // First turn, then go.
        if self.flinching > 0 || !self.is_facing(self.next) {
            return false;
        }
        let speed = speed * if self.limps() { LIMPS } else { 1.0 };
        let step = way.normalized() * (speed * STEP).min(way.length());
        let before = self.position;
        let body = self.kind.body;
        for axis in [0, 2] {
            (self.position, _) = body.stride(around.level, self.position, axis, step[axis]);
        }
        self.position = (body.ground(around.level, self.position)).unwrap_or(self.position);
        self.lifted -= self.position.y - before.y;
        let gone = flat(self.position - before).length();
        let stride = if self.mood == Mood::Roaming {
            WALKS
        } else {
            RUNS
        };
        let steps = self.steps.floor();
        self.steps += gone / stride;
        if self.steps.floor() > steps {
            let mut under = self.position;
            under.y -= BLOCK_SIZE / 2.0;
            let surface = around.level.block_at(under).surface();
            events.push(Event::Enemy {
                who: self.number,
                at: self.position,
                did: Did::Stepped { surface },
            });
        }
        false
    }
}
