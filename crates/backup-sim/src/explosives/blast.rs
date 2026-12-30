//! What a burst does. The blast is strongest in the middle and gets weaker further out, and what is
//! between it and somebody keeps it off them. Splinters fly out of it on all sides like the pellets of a
//! shot, so that whatever stops those stops them too.

use super::live::Explosive;
use crate::enemies::{Enemy, Foe, HitBox};
use crate::health::{Limb, Side, Wound};
use crate::level::Level;
use crate::party::{MOST_PLAYERS, Party};
use crate::protocol::{By, Did, Event, Events, Harm};
use crate::utils::angle::Turn;
use crate::utils::rng::Rng;
use crate::utils::vec3::Vec3;
use crate::wire::wire;

/// How something bursts. Lengths are in decimetres.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Burst {
    /// What the blast does to all of somebody together who is right beside it, and how far it gets.
    pub damage: u16,
    pub wide: u16,
    pub splinters: Splinters,
}

/// What flies out of it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Splinters {
    pub count: u16,
    /// What each does, and what it gets through armour with.
    pub damage: u16,
    pub penetration: u8,
    /// How far they do any harm.
    pub reach: u16,
}

/// How much of the way out the blast is as strong as in the middle.
const MIDDLE: f32 = 0.2;
/// It is worse where it cannot get away: with walls and a roof on all sides, this much more.
const SHUT_IN: f32 = 1.0;
/// Walls are close if they are nearer than this, in metres.
const CLOSE: f32 = 4.0;
/// How much of it each limb takes, in percent.
const SHARES: [(Limb, u32); Limb::COUNT] = [
    (Limb::Torso, 54),
    (Limb::Head, 14),
    (Limb::LeftLeg, 10),
    (Limb::RightLeg, 10),
    (Limb::LeftArm, 6),
    (Limb::RightArm, 6),
];
/// Splinters are as good as new on this part of their way, and at the end of it this much is left.
const FRESH: f32 = 0.3;
const SPENT: f32 = 0.35;
/// So many of ten fly out flat, where somebody can be, and those go up or down no further than this.
const FLAT: u32 = 8;
const LOW: f32 = 0.25;
/// It is told of so many of them where they hit a wall. More than that nobody sees.
const SEEN: usize = 14;
/// How far above what it lies on it bursts, in metres.
const ABOVE: f32 = 0.12;

impl Burst {
    /// What is left of the blast so far from the middle, in metres.
    pub fn hurts(&self, far: f32) -> f32 {
        let wide = f32::from(self.wide) / 10.0;
        if wide <= 0.0 || far >= wide {
            return 0.0;
        }
        let part = 1.0 - (far / wide - MIDDLE).max(0.0) / (1.0 - MIDDLE);
        f32::from(self.damage) * part * part
    }

    /// How far off one had better be, in metres.
    pub fn fears(&self) -> f32 {
        let reach = f32::from(self.splinters.reach) * 0.6;
        (f32::from(self.wide) * 1.3).max(reach) / 10.0
    }

    pub(crate) fn numbers(&self) -> [u32; 3] {
        let Self {
            damage,
            wide,
            splinters:
                Splinters {
                    count,
                    damage: each,
                    penetration,
                    reach,
                },
        } = *self;
        [
            u32::from(damage) << 16 | u32::from(wide),
            u32::from(count) << 16 | u32::from(each),
            u32::from(penetration) << 16 | u32::from(reach),
        ]
    }
}

impl Splinters {
    /// What one does after so many metres.
    fn hurts(&self, far: f32) -> [f32; 2] {
        let part = far * 10.0 / f32::from(self.reach.max(1));
        let left = 1.0 - ((part - FRESH).max(0.0) / (1.0 - FRESH)).min(1.0) * (1.0 - SPENT);
        [
            f32::from(self.damage) * left,
            f32::from(self.penetration) * left,
        ]
    }
}

/// Everybody whom it can hurt.
pub(super) struct Near<'a> {
    pub enemies: &'a mut [Option<Enemy>],
    pub players: &'a mut Party,
}

/// So many splinters of one burst count for the same limb of an enemy. The rest go where others already
/// are, so that whoever stands right on it is no worse off than somebody a step away.
fn most_in(limb: Limb) -> u8 {
    match limb {
        Limb::Head => 3,
        Limb::Torso => 8,
        _ => 4,
    }
}

/// What each limb of somebody took, all together, and where.
type Wounds = [Option<(Wound, Vec3, bool, Harm)>; Limb::COUNT];

fn add(wounds: &mut Wounds, wound: Wound, at: Vec3, is_weak: bool, how: Harm) {
    let place = &mut wounds[wound.limb as usize];
    let Some((all, first, weak, by)) = place else {
        *place = Some((wound, at, is_weak, how));
        return;
    };
    *first = if wound.damage > all.damage {
        at
    } else {
        *first
    };
    *weak |= is_weak;
    // What kills is what is told of.
    if wound.killed || wound.damage > all.damage {
        *by = how;
    }
    all.damage = all.damage.saturating_add(wound.damage);
    all.stopped = all.stopped.saturating_add(wound.stopped);
    all.broke |= wound.broke;
    all.killed |= wound.killed;
}

/// Twelve ways that are about as far from each other.
fn ways() -> impl Iterator<Item = Vec3> {
    let flat = (0..8u16).map(|i| {
        let (sin, cos) = Turn(i * 8192).sin_cos();
        Vec3::new(sin, 0.15, -cos)
    });
    let up = (0..4u16).map(|i| {
        let (sin, cos) = Turn(i * 16384 + 8192).sin_cos();
        Vec3::new(sin * 0.6, 0.8, -cos * 0.6)
    });
    flat.chain(up).map(Vec3::normalized)
}

/// How many times as strong it is there as under the open sky.
fn shut_in(level: &Level, at: Vec3) -> f32 {
    let closed = ways().map(|way| {
        let hit = level.first_hit_within(at, way, CLOSE);
        let far = (hit.at - at).length();
        match hit.block.is_solid() {
            true => (1.0 - (far - 1.0).max(0.0) / (CLOSE - 1.0)).max(0.0),
            false => 0.0,
        }
    });
    1.0 + SHUT_IN * closed.sum::<f32>() / 12.0
}

/// Whether nothing that stops a shot is between them.
fn is_free(level: &Level, from: Vec3, to: Vec3) -> bool {
    let way = to - from;
    let far = way.length();
    far < 0.05
        || (level.first_hit_within(from, way.normalized(), far).at - from).length() >= far - 0.02
}

/// How much of somebody the blast gets to, whose feet are there and who is so high, from 0 to 1.
pub fn open(level: &Level, at: Vec3, feet: Vec3, high: f32) -> f32 {
    let parts = [0.15, 0.55, 0.9].map(|part| feet + Vec3::new(0.0, high * part, 0.0));
    let free = parts.into_iter().filter(|part| is_free(level, at, *part));
    free.count() as f32 / 3.0
}

/// The way that a splinter flies.
fn way(rng: &mut Rng) -> Vec3 {
    let is_flat = rng.below(10) < FLAT;
    let up = rng.below(2001) as f32 / 1000.0 - 1.0;
    let up = if is_flat { up * LOW } else { up };
    let (sin, cos) = Turn(rng.below(65536) as u16).sin_cos();
    let flat = (1.0 - up * up).max(0.0).sqrt();
    Vec3::new(sin * flat, up, -cos * flat)
}

/// Let something burst there. `by` is whoever has thrown or fired it.
pub(super) fn go_off(
    level: &Level,
    at: Vec3,
    (what, burst): (Explosive, &Burst),
    by: Foe,
    rng: &mut Rng,
    Near { enemies, players }: Near,
    events: &mut Events,
) {
    let above = at + Vec3::new(0.0, ABOVE, 0.0);
    let at = if is_free(level, at, above) { above } else { at };
    let who = match by {
        Foe::Player(who) => By::Player(who),
        Foe::Enemy { who, .. } => By::Enemy(who),
    };
    events.push(Event::Exploded { by: who, what, at });
    let mut hurt: Vec<(usize, Wounds)> = Vec::new();
    let mut own: [Wounds; MOST_PLAYERS] = Default::default();

    let stronger = if burst.damage > 0 {
        shut_in(level, at)
    } else {
        1.0
    };
    let share = |all: f32, part: u32| (all * part as f32 / 100.0).round() as u16;
    let reach = f32::from(burst.splinters.reach) / 10.0;
    let within = reach.max(f32::from(burst.wide) / 10.0) + 2.0;
    let near = enemies.iter().enumerate();
    let near = near.filter(|(_, one)| {
        one.as_ref()
            .is_some_and(|one| !one.is_dead() && (one.middle() - at).length() < within)
    });
    let near: Vec<usize> = near.map(|(who, _)| who).collect();
    let mut wounds_of = |who: usize, wound, at, weak, how| {
        let known = hurt.iter().position(|(other, _)| *other == who);
        let place = known.unwrap_or_else(|| {
            hurt.push((who, Default::default()));
            hurt.len() - 1
        });
        add(&mut hurt[place].1, wound, at, weak, how);
    };

    for &who in &near {
        let Some(one) = enemies[who].as_mut() else {
            continue;
        };
        let middle = one.middle();
        let all = burst.hurts((middle - at).length()) * stronger;
        let all = all * open(level, at, one.feet(), one.kind().body.height);
        if all < 1.0 {
            continue;
        }
        let side = Side::hit(middle - at, one.facing);
        let boxes = one.kind().boxes;
        for (limb, part) in SHARES {
            let found = boxes.iter().find(|one| one.limb == limb);
            let found = found.copied();
            let part_hit = found.unwrap_or(HitBox::new(Limb::Torso, middle, middle));
            // What is weak to a shot is no weaker to this.
            let part_hit = HitBox {
                times: 1,
                ..part_hit
            };
            let wound = part_hit.club(&mut one.health, side, share(all, part));
            wounds_of(who, wound, middle, false, Harm::Blast);
        }
    }
    for who in 0..MOST_PLAYERS as u8 {
        let Some(one) = players.get_mut(who).filter(|one| one.is_there()) else {
            continue;
        };
        let feet = one.player.position;
        let high = one.player.eye().y - feet.y + 0.12;
        let middle = feet + Vec3::new(0.0, high * 0.6, 0.0);
        let all = burst.hurts((middle - at).length()) * stronger * open(level, at, feet, high);
        if all < 1.0 {
            continue;
        }
        let side = Side::hit(middle - at, one.wants.yaw);
        for (limb, part) in SHARES {
            let wound = one.player.health.club(limb, side, share(all, part));
            add(
                &mut own[usize::from(who)],
                wound,
                middle,
                false,
                Harm::Blast,
            );
        }
    }

    let mut seen = 0;
    // How many have hit which limb of whom.
    let mut taken = vec![[0u8; Limb::COUNT]; near.len()];
    for i in 0..burst.splinters.count {
        let way = way(rng);
        let hit = level.first_hit_within(at, way, reach);
        let wall = (hit.at - at).length();
        let mut nearest = (wall.min(reach), None);
        for &who in &near {
            let Some(one) = &enemies[who] else { continue };
            if let Some((far, part)) = one.first_hit(at, way).filter(|met| met.0 < nearest.0) {
                nearest = (far, Some((Ok(who), *part)));
            }
        }
        for (who, one) in players.living() {
            let met = one.player.first_hit(one.wants.yaw, at, way);
            if let Some((far, limb)) = met.filter(|met| met.0 < nearest.0) {
                nearest = (far, Some((Err(who), HitBox::new(limb, at, at))));
            }
        }
        let (far, whom) = nearest;
        let [damage, penetration] = burst.splinters.hurts(far).map(f32::round);
        let (damage, penetration) = (damage as u16, penetration as u8);
        let there = at + way * far;
        match whom {
            Some((Ok(who), part)) => {
                let Some(one) = enemies[who].as_mut() else {
                    continue;
                };
                let place = near.iter().position(|other| *other == who);
                let before = place.map(|place| &mut taken[place][part.limb as usize]);
                if let Some(before) = before {
                    if *before >= most_in(part.limb) {
                        continue;
                    }
                    *before += 1;
                }
                let part = HitBox { times: 1, ..part };
                let side = Side::hit(way, one.facing);
                let wound = part.hurt(&mut one.health, side, damage, penetration);
                wounds_of(who, wound, there, false, Harm::Splinter);
            }
            Some((Err(who), part)) => {
                let Some(one) = players.get_mut(who) else {
                    continue;
                };
                let side = Side::hit(way, one.wants.yaw);
                let health = &mut one.player.health;
                let wound = health.hurt(part.limb, side, damage, penetration);
                add(
                    &mut own[usize::from(who)],
                    wound,
                    there,
                    false,
                    Harm::Splinter,
                );
            }
            // Some of all of them, and not only of the first.
            None if hit.block.is_solid() && i % 4 == 0 && seen < SEEN => {
                seen += 1;
                events.push(Event::Struck { hit });
            }
            None => {}
        }
    }

    for (who, wounds) in hurt {
        let Some(one) = enemies[who].as_mut() else {
            continue;
        };
        let killed = wounds.iter().flatten().any(|(wound, ..)| wound.killed);
        for (wound, at, weak, how) in wounds.into_iter().flatten() {
            let who = who as u8;
            match by {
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
                Foe::Enemy { who: by, .. } => events.push(Event::Crossfire { who, by, at, wound }),
            }
        }
        if killed {
            events.push(Event::Enemy {
                who: who as u8,
                at: one.position,
                did: Did::Died,
            });
        }
        let felt: Vec<Wound> = wounds.into_iter().flatten().map(|(w, ..)| w).collect();
        one.feel(&felt, by);
    }
    for (number, wounds) in (0u8..).zip(own) {
        for (wound, _, _, how) in wounds.into_iter().flatten() {
            let event = Event::Hurt {
                by: who,
                from: at,
                how,
                wound,
            };
            events.tell(number, event);
        }
    }
}

wire!(struct Burst { damage, wide, splinters });
wire!(struct Splinters { count, damage, penetration, reach });
