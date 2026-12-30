//! What was between two moments, for whoever only hears of a raid every now and then and still
//! wants to see everybody move.

use super::Snapshot;
use crate::enemies::Enemy;
use crate::party::Member;
use crate::utils::angle::Turn;

/// Whoever is further from where they were than this, in metres, did not walk there.
const JUMPS: f32 = 3.0;

fn between(before: f32, after: f32, part: f32) -> f32 {
    before + (after - before) * part
}

fn turned(before: Turn, after: Turn, part: f32) -> Turn {
    let steps = after.0.wrapping_sub(before.0) as i16;
    before.turned((f32::from(steps) * part) as i32)
}

/// So many steps later, for what is only counted.
fn counted(before: u16, after: u16, steps: u16) -> u16 {
    if after > before {
        before.saturating_add(steps).min(after)
    } else {
        before
    }
}

impl Snapshot {
    /// How it was at `part` of the way from this one to a later one, from 0 to 1. Everybody is where
    /// they must have been about then, and does what they did at the beginning of it. It is only good
    /// to look at.
    pub fn between(&self, after: &Self, part: f32) -> Self {
        if part >= 1.0 || after.step <= self.step {
            return *after;
        }
        let part = part.max(0.0);
        let steps = ((after.step - self.step) as f32 * part) as u32;
        let few = u16::try_from(steps).unwrap_or(u16::MAX);
        let mut now = *self;
        now.step += u64::from(steps);
        now.wave_since = now.wave_since.saturating_add(steps);
        for (one, after) in now.enemies.iter_mut().zip(&after.enemies) {
            if let (Some(one), Some(after)) = (one.as_mut(), after) {
                walk(one, after, part, few);
            }
        }
        for who in 0..crate::party::MOST_PLAYERS as u8 {
            if let (Some(one), Some(after)) = (now.players.get_mut(who), after.players.get(who)) {
                go(one, after, part);
            }
        }
        for (one, after) in now.live.iter_mut().zip(&after.live) {
            if let (Some(one), Some(after)) = (one.as_mut(), after)
                && one.is_same(after)
            {
                one.at = one.at.lerp(after.at, part);
                one.velocity = one.velocity.lerp(after.velocity, part);
                one.flown = between(one.flown, after.flown, part);
            }
        }
        for portal in now.portals.iter_mut().flatten() {
            portal.since = portal.since.saturating_add(steps);
            portal.left = portal.left.saturating_sub(steps);
        }
        now
    }
}

fn walk(one: &mut Enemy, after: &Enemy, part: f32, steps: u16) {
    let is_other = one.before() != after.before();
    if is_other || (after.position - one.position).length() > JUMPS {
        return;
    }
    one.position = one.position.lerp(after.position, part);
    one.lifted = between(one.lifted, after.lifted, part);
    one.facing = turned(one.facing, after.facing, part);
    one.steps = between(one.steps, after.steps, part);
    if one.mood == after.mood {
        one.since = counted(one.since, after.since, steps);
    } else {
        one.since = one.since.saturating_add(steps);
    }
    one.since_shot = counted(one.since_shot, after.since_shot, steps);
}

fn go(one: &mut Member, after: &Member, part: f32) {
    let (now, then) = (&mut one.player, &after.player);
    if (then.position - now.position).length() > JUMPS {
        return;
    }
    now.position = now.position.lerp(then.position, part);
    now.velocity = now.velocity.lerp(then.velocity, part);
    now.eyes = between(now.eyes, then.eyes, part);
    now.lifted = between(now.lifted, then.lifted, part);
    now.walked = between(now.walked, then.walked, part);
    now.leaning = now.leaning.between(then.leaning, part);
    one.wants.yaw = turned(one.wants.yaw, after.wants.yaw, part);
    one.wants.pitch = turned(one.wants.pitch, after.wants.pitch, part);
}
