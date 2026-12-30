//! Where shots go. What leaves the muzzle flies on, a stretch in each step, until it hits
//! something.

use super::past::{Past, Seen};
use crate::STEP;
use crate::enemies::{Enemy, Foe, HitBox};
use crate::health::{Limb, Side};
use crate::level::Level;
use crate::party::{MOST_PLAYERS, Party};
use crate::player::{NEAREST, Shot};
use crate::protocol::{By, Command, Did, Event, Events, Harm, Kick, MOST_ENEMIES};
use crate::utils::angle::Turn;
use crate::utils::rng::Rng;
use crate::utils::vec3::Vec3;
use crate::wire::{rounded, wire};

/// How many shots of each player can be on their way at once. The fastest guns fire about fifteen in
/// the second or more that one needs for a kilometre.
const FLYING_OF_EACH: usize = 24;
pub const FLYING: usize = FLYING_OF_EACH * MOST_PLAYERS;

/// How far behind the front of a shot somebody who walks into it is still hit, in metres.
const BEHIND: f32 = 0.3;
/// How fast everything falls, in metres a second, faster by this much every second.
const FALLS: f32 = 9.81;
/// The sights are set for this far, in metres, if nothing else was chosen: there a shot goes
/// where they point.
pub const ZERO: f32 = NEAREST as f32;
/// Where one step ends the next begins, so nothing in between may be missed.
const NO_GAP: f32 = 0.01;
/// Whoever a tracer flies past as near as this, in metres, sees where it came from.
const SEES_LINE: f32 = 12.0;

/// What one shot threw, while some of it is still on its way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Volley {
    from: Vec3,
    yaw: Turn,
    pitch: Turn,
    /// Draws where each pellet goes, the same every time.
    rng: Rng,
    pellets: u8,
    pattern: [u16; 2],
    damage: u16,
    penetration: u8,
    flight: Flight,
    /// The kind of round, and from where to where one sees it fly, in metres, if it is a tracer.
    round: u8,
    traces: [u16; 2],
    /// Metres for which the sight was set.
    zero: u16,
    /// Metres it has come.
    flown: f32,
    /// A bit for each pellet that has hit something.
    landed: u32,
}

/// No shot gets slower than this, in metres a second. Slower than sound, the air hardly holds it up.
const SLOWEST: f32 = 250.0;

/// How something flies. The air slows it so that the square root of its speed falls by the same
/// amount on every metre, which is what tables of real rifle rounds show down to the speed of sound.
/// Everything else follows from that without going there step by step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Flight {
    /// Metres a second as it leaves the muzzle.
    pub speed: u16,
    /// How much the square root of that falls, in hundred thousandths for each metre.
    pub slows: u16,
}

impl Flight {
    /// The square roots of its speed at the muzzle, and after so many metres.
    fn roots(self, metres: f32) -> [f32; 2] {
        let first = f32::from(self.speed).max(1.0).sqrt();
        let left = first - f32::from(self.slows) / 100_000.0 * metres;
        [first, left.max(SLOWEST.sqrt().min(first))]
    }

    /// Metres a second after so many metres.
    pub fn speed_at(self, metres: f32) -> f32 {
        let [_, now] = self.roots(metres);
        now * now
    }

    /// Seconds that it takes for so many metres.
    pub fn seconds(self, metres: f32) -> f32 {
        let [first, now] = self.roots(metres);
        metres / (first * now)
    }

    /// How far it falls on so many metres.
    fn falls(self, metres: f32) -> f32 {
        let [first, now] = self.roots(metres);
        FALLS * metres * metres * (first + 2.0 * now) / (6.0 * first * first * first * now * now)
    }

    /// How far above a straight line from the eye through the sights it is after so many metres,
    /// if they are set for `zero`. Beyond that it is less than nothing.
    pub fn above_line(self, zero: f32, metres: f32) -> f32 {
        self.falls(zero) * (metres / zero) - self.falls(metres)
    }

    /// Where it is a step after it was this far.
    fn next(self, metres: f32) -> f32 {
        self.after(metres, STEP)
    }

    /// Where it is so many seconds after it was this far.
    pub fn after(self, metres: f32, seconds: f32) -> f32 {
        let [_, now] = self.roots(metres);
        let slows = f32::from(self.slows) / 100_000.0;
        metres + now * now * seconds / (1.0 + slows * now * seconds)
    }

    /// What is left after so many metres of what it does to whoever it hits, and of what it gets
    /// through armour with. Up to [`ZERO`], that is all of it.
    fn left(self, metres: f32) -> [f32; 2] {
        let [_, before] = self.roots(ZERO);
        let [_, now] = self.roots(metres.max(ZERO));
        let by = now / before;
        [by, by * by]
    }
}

impl Volley {
    /// The player whose shot is at this place among those that fly.
    pub fn by(place: usize) -> u8 {
        (place / FLYING_OF_EACH) as u8
    }

    /// The same as one gets to know it who only sees it fly.
    pub(super) fn as_seen(&self) -> Self {
        Self {
            from: self.from.map(rounded),
            flown: rounded(self.flown),
            ..*self
        }
    }

    /// Where something of it is that left in this direction, after so many metres.
    fn at(&self, direction: Vec3, metres: f32) -> Vec3 {
        let above = self.flight.above_line(self.zero.into(), metres);
        self.from + direction * metres + Vec3::new(0.0, above, 0.0)
    }

    /// The kind of round that this is, if it is a tracer.
    pub fn tracer(&self) -> Option<u8> {
        (self.traces != [0; 2]).then_some(self.round)
    }

    /// Whether it is the same shot, perhaps at another moment.
    pub fn is_same(&self, other: &Self) -> bool {
        self.rng == other.rng && self.from == other.from
    }

    /// Metres it has come.
    pub fn flown(&self) -> f32 {
        self.flown
    }

    pub fn flight(&self) -> Flight {
        self.flight
    }

    /// Where a shot with a single bullet is after so many metres.
    pub fn place(&self, metres: f32) -> Vec3 {
        self.at(ahead(self.yaw, self.pitch), metres)
    }

    /// The stretch of so many metres on which it glows, if there is one.
    fn glows(&self, from: f32, to: f32) -> Option<[f32; 2]> {
        let [lights, burns_out] = self.traces.map(f32::from);
        let (from, to) = (from.max(lights), to.min(burns_out));
        (from < to).then_some([from, to])
    }

    /// From where it leaves, and where it goes.
    pub(super) fn begins(&self) -> (Vec3, Vec3) {
        (self.from, ahead(self.yaw, self.pitch))
    }

    /// Metres for which the sight was set.
    pub(super) fn zero(&self) -> f32 {
        self.zero.into()
    }

    /// Draws what becomes of it.
    pub(super) fn chances(&self) -> Rng {
        self.rng
    }

    fn is_done(&self) -> bool {
        self.landed.count_ones() >= u32::from(self.pellets)
    }

    /// Everything about it as numbers, to compare it by.
    pub(crate) fn numbers(&self) -> impl Iterator<Item = u32> + use<> {
        let Self {
            from,
            yaw,
            pitch,
            rng,
            pellets,
            pattern: [aside, high],
            damage,
            penetration,
            flight: Flight { speed, slows },
            round,
            traces: [lights, burns_out],
            zero,
            flown,
            landed,
        } = *self;
        let floats = [from.x, from.y, from.z, flown].map(f32::to_bits);
        let state = rng.state();
        floats.into_iter().chain([
            u32::from(yaw.0) << 16 | u32::from(pitch.0),
            state as u32,
            (state >> 32) as u32,
            u32::from(zero - NEAREST) << 16 | u32::from(pellets) << 8 | u32::from(penetration),
            u32::from(aside) << 16 | u32::from(high),
            u32::from(speed) << 16 | u32::from(damage),
            landed,
            u32::from(round) << 16 | u32::from(slows),
            u32::from(lights) << 16 | u32::from(burns_out),
        ])
    }
}

/// Fire from `eye`. Every shot has chances of its own, worked out from the raid's seed, who fires
/// it and its number, so nothing else that is random changes them.
pub(crate) fn fire(seed: u64, by: u8, shot: Shot, eye: Vec3, command: &Command) -> (Event, Volley) {
    let own = u64::from(by) << 32 | u64::from(shot.number);
    let mut rng = Rng::new(Rng::new(seed).next_u64() ^ own);
    let yaw = command.yaw.turned(off(&mut rng, shot.spread));
    let pitch = off(&mut rng, shot.spread) + i32::from(shot.above);
    let pitch = command.pitch.turned(pitch);

    let (up, side) = (u32::from(shot.recoil.up), u32::from(shot.recoil.side));
    // Between 7 and 9 eighths of it.
    let up = up * 7 / 8 + rng.below(up / 4 + 1);
    let right = rng.below(side * 2 + 1) as i32 - side as i32;
    let fired = Event::Fired {
        weapon: shot.weapon,
        kick: Kick {
            up: up as i32,
            right,
        },
        last: shot.last,
        noise: shot.round.noise,
        muffled: shot.round.muffled,
    };
    let volley = Volley {
        from: eye,
        yaw,
        pitch,
        rng,
        pellets: shot.round.pellets.min(32),
        pattern: shot.round.pattern,
        damage: shot.round.damage,
        penetration: shot.round.penetration,
        flight: Flight {
            speed: shot.round.speed,
            slows: shot.round.slows,
        },
        round: shot.round.kind,
        traces: shot.round.traces,
        zero: shot.zero,
        flown: 0.0,
        landed: 0,
    };
    (fired, volley)
}

/// Put a shot on its way. There is room, but if there were none, the oldest of the same player
/// would give way. Returns its place.
pub fn launch(flying: &mut [Option<Volley>; FLYING], by: u8, volley: Volley) -> Option<usize> {
    let first = usize::from(by) * FLYING_OF_EACH;
    let flying = &mut flying[first..first + FLYING_OF_EACH];
    let free = flying.iter().position(Option::is_none);
    let oldest = || {
        let flown = |i: &usize| flying[*i].map_or(0.0, |volley| volley.flown);
        (0..FLYING_OF_EACH).max_by(|a, b| flown(a).total_cmp(&flown(b)))
    };
    let i = free.or_else(oldest)?;
    flying[i] = Some(volley);
    Some(first + i)
}

/// Whom something meets on its way.
#[derive(Clone, Copy)]
enum Met {
    Nobody,
    /// Which part of whom, and which way it faces.
    Enemy(usize, HitBox, Turn),
    Player(u8, Limb),
}

/// Let what is on its way fly for one step, and hit the level, an enemy or another player. With a past,
/// enemies are hit where whoever fired it saw them, if the last step that is over is this one.
pub(super) fn fly(
    level: &Level,
    past: Option<(&Past, u64)>,
    flying: &mut [Option<Volley>; FLYING],
    enemies: &mut [Option<Enemy>],
    players: &mut Party,
    events: &mut Events,
) {
    let mut wounds = vec![Vec::new(); enemies.len()];
    // Who has hit each of them, and killed them if somebody has.
    let mut hit_by = [0; MOST_ENEMIES];
    for (i, place) in flying.iter_mut().enumerate() {
        let Some(volley) = place else { continue };
        let by = Volley::by(i);
        let reach = volley.flight.next(volley.flown);
        let seen = past.map_or(Seen::Now, |(past, step)| past.seen_from(i, step));
        let mut rng = volley.rng;
        for pellet in 0..volley.pellets {
            let [aside, high] = volley.pattern;
            let yaw = volley.yaw.turned(off(&mut rng, aside));
            let pitch = volley.pitch.turned(off(&mut rng, high));
            if volley.landed & 1 << pellet != 0 {
                continue;
            }
            // Over so short a way it is as good as straight.
            let direction = ahead(yaw, pitch);
            let from = volley.at(direction, volley.flown);
            let way = volley.at(direction, reach) - from;
            let direction = way.normalized();
            let hit = level.first_hit(from, direction);
            let mut nearest = ((hit.at - from).length(), Met::Nobody);
            let behind = BEHIND.min(volley.flown);
            for (who, enemy) in enemies.iter().enumerate() {
                let start = from - direction * behind;
                let met = enemy.as_ref().and_then(|enemy| {
                    let (feet, facing) = seen.place(who, enemy)?;
                    let (near, part) = enemy.first_hit_at(feet, facing, start, direction)?;
                    Some((near - behind, *part, facing))
                });
                if let Some((near, part, facing)) = met.filter(|met| met.0 < nearest.0) {
                    nearest = (near, Met::Enemy(who, part, facing));
                }
            }
            for (who, other) in players.living().filter(|(who, _)| *who != by) {
                let start = from - direction * behind;
                let met = other.player.first_hit(other.wants.yaw, start, direction);
                let met = met.map(|(near, limb)| (near - behind, limb));
                if let Some((near, limb)) = met.filter(|(near, _)| *near < nearest.0) {
                    nearest = (near, Met::Player(who, limb));
                }
            }
            let (near, whom) = nearest;
            let ends = volley.flown + near.min(way.length());
            if let Some([lights, ends]) = volley.glows(volley.flown, ends) {
                let line = [lights, ends].map(|metres| from + direction * (metres - volley.flown));
                for enemy in enemies.iter_mut().flatten() {
                    if enemy.is_near_line(level, line, SEES_LINE) {
                        enemy.learns_from_line(by, volley.from, events);
                    }
                }
            }
            if near > way.length() + NO_GAP {
                continue;
            }
            volley.landed |= 1 << pellet;
            let [hurts, pierces] = volley.flight.left(volley.flown + near);
            let damage = (f32::from(volley.damage) * hurts).round() as u16;
            let penetration = (f32::from(volley.penetration) * pierces).round() as u8;
            match whom {
                Met::Enemy(who, part, facing) => {
                    let Some(enemy) = &mut enemies[who] else {
                        continue;
                    };
                    let side = Side::hit(direction, facing);
                    let was_dead = enemy.health.is_dead();
                    let wound = enemy.is_hurt(&part, side, damage, Some(penetration), events);
                    wounds[who].push(wound);
                    if !was_dead {
                        hit_by[who] = by;
                    }
                    let (who, at) = (who as u8, from + direction * near);
                    let event = Event::Wounded {
                        who,
                        at,
                        wound,
                        weak: part.is_weak(),
                        how: Harm::Shot,
                    };
                    events.tell(by, event);
                }
                Met::Player(who, limb) => {
                    let Some(other) = players.get_mut(who) else {
                        continue;
                    };
                    let side = Side::hit(direction, other.wants.yaw);
                    let health = &mut other.player.health;
                    let event = Event::Hurt {
                        by: By::Player(by),
                        from: volley.from,
                        how: Harm::Shot,
                        wound: health.hurt(limb, side, damage, penetration),
                    };
                    events.tell(who, event);
                }
                // Or it is gone into the sky.
                Met::Nobody if hit.block.is_solid() => events.tell(by, Event::Struck { hit }),
                Met::Nobody => {}
            }
        }
        volley.flown = reach;
        if volley.is_done() {
            *place = None;
        }
    }
    for (who, (enemy, wounds)) in (0..).zip(enemies.iter_mut().zip(&wounds)) {
        let Some(enemy) = enemy else { continue };
        if wounds.iter().any(|wound| wound.killed) {
            events.push(Event::Enemy {
                who,
                at: enemy.position,
                did: Did::Died,
            });
        }
        enemy.feel(wounds, Foe::Player(hit_by[usize::from(who)]));
    }
}

/// Off to either side by at most this much. It is two draws, so that most go near the middle.
fn off(rng: &mut Rng, most: u16) -> i32 {
    let range = u32::from(most) + 1;
    rng.below(range) as i32 + rng.below(range) as i32 - i32::from(most)
}

/// The direction that somebody looks in, one long.
pub fn ahead(yaw: Turn, pitch: Turn) -> Vec3 {
    let ((sin, cos), (up, flat)) = (yaw.sin_cos(), pitch.sin_cos());
    Vec3::new(sin * flat, up, -cos * flat)
}

wire!(struct Volley { from, yaw, pitch, rng, pellets, pattern, damage, penetration, flight, round, traces, zero, flown, landed });
wire!(struct Flight { speed, slows });

#[cfg(test)]
mod tests {
    use super::*;

    const INCH: f32 = 0.0254;
    const YARDS: f32 = 91.44;

    /// A match round of 7.62 from a barrel of 24 inches, 2580 feet a second. The sheet is that of the
    /// M118LR, with the sights set at 600 yards.
    #[test]
    fn it_flies_as_the_tables_of_real_rounds_say() {
        let flight = Flight {
            speed: 786,
            slows: 1_047,
        };
        let set = flight.above_line(ZERO, 6.0 * YARDS) / 6.0;
        let sheet = [
            17.4, 30.4, 36.3, 34.2, 22.6, 0.0, -35.7, -86.8, -156.1, -246.7,
        ];
        for (yards, inches) in (1u8..).zip(sheet) {
            let hundreds = f32::from(yards);
            let above = flight.above_line(ZERO, hundreds * YARDS) - set * hundreds;
            let above = above / INCH;
            // Their sights are above the barrel, and these are not.
            let sights = 1.5 * (hundreds / 6.0 - 1.0);
            let off = above + sights - inches;
            assert!(off.abs() < 0.5 + inches.abs() * 0.03, "{hundreds}: {above}");
        }
        for (hundreds, feet) in [(1.0, 2424.0), (3.0, 2094.0), (5.0, 1791.0)] {
            let flight = Flight {
                speed: 792,
                ..flight
            };
            let feet_now = flight.speed_at(hundreds * YARDS) / 0.3048;
            assert!((feet_now - feet).abs() < 12.0, "{hundreds}: {feet_now}");
        }
    }

    #[test]
    fn step_by_step_it_comes_as_far_as_at_once() {
        let flight = Flight {
            speed: 910,
            slows: 2_137,
        };
        let mut metres = 0.0;
        for _ in 0..60 {
            metres = flight.next(metres);
        }
        assert!((flight.seconds(metres) - 1.0).abs() < 0.01, "{metres}");
        // One that is not slowed goes as far every step.
        let plain = Flight { slows: 0, ..flight };
        assert!((plain.next(100.0) - 100.0 - 910.0 * STEP).abs() < 1e-3);
        assert_eq!(plain.speed_at(900.0).round(), 910.0);
    }

    #[test]
    fn it_does_less_far_away_and_as_much_as_ever_near() {
        let flight = Flight {
            speed: 838,
            slows: 1_321,
        };
        assert_eq!(flight.left(0.0), [1.0; 2]);
        assert_eq!(flight.left(ZERO), [1.0; 2]);
        let [hurts, pierces] = flight.left(500.0);
        assert!((0.75..0.85).contains(&hurts), "{hurts}");
        assert!((0.55..0.70).contains(&pierces), "{pierces}");
        // However far, something is left, and it never gets faster.
        let slow = Flight {
            speed: 200,
            slows: 60_000,
        };
        assert_eq!(slow.speed_at(1000.0).round(), 200.0);
    }
}
