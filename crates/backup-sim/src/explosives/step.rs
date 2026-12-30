//! One step of everything that will go off.

use super::blast::{Near, go_off};
use super::live::{Live, MOST_LIVE, gravity};
use crate::STEP;
use crate::enemies::{Enemy, Foe, HitBox};
use crate::health::Side;
use crate::level::{Level, Surface};
use crate::party::Party;
use crate::protocol::{By, Did, Event, Events, Harm};
use crate::utils::vec3::Vec3;

/// How thick it is, in metres.
const THICK: f32 = 0.04;
/// Off somebody it hardly bounces.
const DROPS: f32 = 0.12;
/// Slower than this, in metres a second, it no longer jumps.
const JUMPS: f32 = 0.9;
/// It is heard once in so many metres as it rolls, which is about once around.
const TURNS: f32 = 0.2;
/// It is heard to hit something if it does so faster than this.
const HEARD: f32 = 0.7;
/// Whoever has thrown it is not in its way for so many metres.
const LEAVES: f32 = 1.2;

/// What the ground does to it.
struct Ground {
    /// What is left of its speed after it hits it: straight at it, and along it.
    bounces: f32,
    slides: f32,
    /// How much slower it gets every second as it rolls there, in metres a second.
    rolls: f32,
}

impl Ground {
    fn of(surface: Surface) -> Self {
        let [bounces, slides, rolls] = match surface {
            Surface::Concrete | Surface::Tile | Surface::Metal | Surface::Grating => {
                [0.34, 0.72, 2.6]
            }
            Surface::Wood | Surface::Wet => [0.28, 0.68, 3.2],
            Surface::Gravel => [0.18, 0.50, 6.0],
            Surface::Earth | Surface::Grass | Surface::Water => [0.14, 0.50, 7.5],
        };
        Self {
            bounces,
            slides,
            rolls,
        }
    }
}

/// What it meets in a step.
enum Meets {
    Enemy(usize),
    Player(u8),
}

/// Let everything fly or roll on for a step, and go off if it is time.
pub(crate) fn step(
    level: &Level,
    live: &mut [Option<Live>; MOST_LIVE],
    enemies: &mut [Option<Enemy>],
    players: &mut Party,
    events: &mut Events,
) {
    for place in live.iter_mut() {
        let Some(one) = place else { continue };
        one.left = one
            .left
            .saturating_sub(u16::from(one.left != super::live::NEVER));
        let hits = one.fly(level, enemies, players, events);
        if one.wakes != super::live::NEVER {
            one.wakes = one.wakes.saturating_sub(1);
        }
        if hits || one.left == 0 {
            let (at, burst, by, mut rng) = (one.at, one.burst, one.by, one.rng);
            let what = one.what;
            let is_dud = one.is_dud();
            *place = None;
            if is_dud {
                continue;
            }
            let near = Near { enemies, players };
            go_off(level, at, (what, &burst), by, &mut rng, near, events);
        }
    }
}

impl Live {
    /// Returns whether it has hit something that sets it off.
    fn fly(
        &mut self,
        level: &Level,
        enemies: &mut [Option<Enemy>],
        players: &mut Party,
        events: &mut Events,
    ) -> bool {
        let under = self.holds(level).filter(|_| self.rests);
        if let Some(surface) = under {
            let speed = self.velocity.length();
            let slower = Ground::of(surface).rolls * STEP;
            if speed <= slower {
                self.velocity = Vec3::ZERO;
                return false;
            }
            self.velocity = self.velocity * ((speed - slower) / speed);
        } else {
            self.rests = false;
            self.velocity = gravity(self.velocity);
        }
        let way = self.velocity * STEP;
        let (far, ahead) = (way.length(), way.normalized());
        if far <= 0.0 {
            return false;
        }
        let hit = level.first_hit_within(self.at, ahead, far + THICK * 2.0);
        let wall = (hit.at - self.at).length() - THICK;
        let is_awake = self.wakes == 0;
        if let Some((near, whom)) = self.meets(ahead, far.min(wall.max(0.0)), enemies, players) {
            self.at += ahead * near;
            self.flown += near;
            self.strike(whom, ahead, enemies, players, events);
            if is_awake {
                return true;
            }
            self.fails();
            self.velocity = self.velocity * -DROPS;
            return false;
        }
        if wall > far {
            self.at += way;
            let turns = (self.flown / TURNS).floor();
            self.flown += far;
            if let Some(surface) = under.filter(|_| (self.flown / TURNS).floor() > turns) {
                events.push(Event::Rolled {
                    what: self.what,
                    at: self.at,
                    speed: far / STEP,
                    surface,
                });
            }
            return false;
        }
        self.at += ahead * wall.max(0.0);
        self.flown += wall.max(0.0);
        if !hit.block.is_solid() {
            self.at += way;
            return false;
        }
        if is_awake {
            return true;
        }
        self.fails();
        let surface = hit.block.surface();
        self.bounce(hit.normal, &Ground::of(surface));
        let speed = way.dot(hit.normal).abs() / STEP;
        if speed > HEARD {
            events.push(Event::Bounced {
                what: self.what,
                at: self.at,
                speed,
                surface,
            });
        }
        false
    }

    fn bounce(&mut self, normal: Vec3, ground: &Ground) {
        let into = self.velocity.dot(normal);
        let along = self.velocity - normal * into;
        let back = (-into * ground.bounces).max(0.0);
        self.velocity = along * ground.slides + normal * back;
        if normal.y > 0.6 && back < JUMPS {
            self.velocity.y = 0.0;
            self.rests = true;
        }
    }

    /// What there is still under it, if there is anything.
    fn holds(&self, level: &Level) -> Option<Surface> {
        let down = Vec3::new(0.0, -1.0, 0.0);
        let hit = level.first_hit_within(self.at, down, THICK * 3.0);
        let is_held = hit.block.is_solid() && (self.at - hit.at).length() < THICK * 2.5;
        is_held.then(|| hit.block.surface())
    }

    fn meets(
        &self,
        ahead: Vec3,
        within: f32,
        enemies: &[Option<Enemy>],
        players: &Party,
    ) -> Option<(f32, Meets)> {
        if self.rests {
            return None;
        }
        let is_own = |foe: Foe| foe == self.by && self.flown < LEAVES;
        let mut first: Option<(f32, Meets)> = None;
        let is_first = |first: &Option<(f32, Meets)>, near: f32| {
            near <= within && first.as_ref().is_none_or(|(before, _)| near < *before)
        };
        for (who, one) in enemies.iter().enumerate() {
            let Some(one) = one else { continue };
            // It takes no look at whoever is far off.
            if (one.position - self.at).length() > 6.0 || is_own(one.as_foe()) {
                continue;
            }
            if let Some((near, _)) = one.first_hit(self.at, ahead)
                && is_first(&first, near)
            {
                first = Some((near, Meets::Enemy(who)));
            }
        }
        for (who, one) in players.living() {
            if is_own(Foe::Player(who)) {
                continue;
            }
            if let Some((near, _)) = one.player.first_hit(one.wants.yaw, self.at, ahead)
                && is_first(&first, near)
            {
                first = Some((near, Meets::Player(who)));
            }
        }
        first
    }

    /// Hit somebody with all that it has.
    fn strike(
        &self,
        whom: Meets,
        ahead: Vec3,
        enemies: &mut [Option<Enemy>],
        players: &mut Party,
        events: &mut Events,
    ) {
        let [damage, penetration] = self.hits_with();
        if damage == 0 {
            return;
        }
        let (penetration, how) = (penetration.min(255) as u8, Harm::Shot);
        // Its tip is right at them.
        let from = self.at - ahead * 0.1;
        match whom {
            Meets::Enemy(number) => {
                let Some(one) = enemies[number].as_mut() else {
                    return;
                };
                let part = one.first_hit(from, ahead).map(|(_, part)| *part);
                // It is too thick for the small places that are weak to a shot.
                let Some(part) = part.map(|part| HitBox { times: 1, ..part }) else {
                    return;
                };
                let side = Side::hit(ahead, one.facing);
                let wound = part.hurt(&mut one.health, side, damage, penetration);
                let (who, at, weak) = (number as u8, self.at, part.is_weak());
                match self.by {
                    Foe::Player(player) => events.tell(
                        player,
                        Event::Wounded {
                            who,
                            at,
                            wound,
                            weak,
                            how,
                        },
                    ),
                    Foe::Enemy { who: by, .. } => {
                        events.push(Event::Crossfire { who, by, at, wound });
                    }
                }
                if wound.killed {
                    let (at, did) = (one.position, Did::Died);
                    events.push(Event::Enemy { who, at, did });
                }
                one.feel(&[wound], self.by);
            }
            Meets::Player(who) => {
                let Some(one) = players.get_mut(who) else {
                    return;
                };
                let met = one.player.first_hit(one.wants.yaw, from, ahead);
                let Some((_, limb)) = met else { return };
                let side = Side::hit(ahead, one.wants.yaw);
                let wound = (one.player.health).hurt(limb, side, damage, penetration);
                let by = match self.by {
                    Foe::Player(who) => By::Player(who),
                    Foe::Enemy { who, .. } => By::Enemy(who),
                };
                events.tell(
                    who,
                    Event::Hurt {
                        by,
                        from,
                        how,
                        wound,
                    },
                );
            }
        }
    }
}
