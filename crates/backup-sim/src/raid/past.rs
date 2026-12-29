//! How enemies were a moment ago. Whoever plays far away sees them later than they are, and shoots at
//! what they see. So what they fire is held against where each enemy was for them, for as long as it
//! flies. Walls do not move, and other players are where they are.

use std::collections::VecDeque;

use super::shooting::FLYING;
use crate::enemies::Enemy;
use crate::party::MOST_PLAYERS;
use crate::protocol::MOST_ENEMIES;
use crate::utils::angle::Turn;
use crate::utils::vec3::Vec3;

/// Nobody shoots at what was longer ago than this, in steps: 0.3 seconds. Whoever sees even later than
/// that has to aim ahead of it for the rest. More would only be good for shooting at those who are
/// long behind a wall.
pub const MOST_LATE: f32 = 18.0;
/// It is kept every so many steps, and between two of those everybody goes straight on.
const EVERY: u64 = 2;
/// Whoever is further from where they were than this, in metres, did not walk there.
const JUMPS: f32 = 3.0;

/// Where one of them was.
#[derive(Clone, Copy, Debug)]
struct Was {
    /// How many had its place before it.
    before: u16,
    feet: Vec3,
    facing: Turn,
}

/// All of them by their numbers after one step, without the dead.
#[derive(Clone, Debug)]
pub(super) struct Moment {
    step: u64,
    all: Vec<Option<Was>>,
}

#[derive(Clone, Debug)]
pub(super) struct Past {
    /// The oldest first.
    kept: VecDeque<Moment>,
    /// How many steps late each player sees everybody else now.
    late: [f32; MOST_PLAYERS],
    /// The same for each shot on its way, when it was fired.
    fired: [f32; FLYING],
}

/// How all of them are for one player.
#[derive(Clone, Copy)]
pub(super) enum Seen<'a> {
    /// As they are.
    Now,
    /// So far on the way from one moment to the next, or to now if there is no next.
    Then(&'a Moment, Option<&'a Moment>, f32),
}

impl Was {
    fn of(enemy: &Enemy) -> Self {
        Self {
            before: enemy.before(),
            feet: enemy.feet(),
            facing: enemy.facing,
        }
    }
}

impl Past {
    pub(super) fn new() -> Self {
        Self {
            kept: VecDeque::new(),
            late: [0.0; MOST_PLAYERS],
            fired: [0.0; FLYING],
        }
    }

    /// How late somebody sees from now on. Anything that makes no sense is not late at all.
    pub(super) fn set_late(&mut self, who: u8, steps: f32) {
        if let Some(late) = self.late.get_mut(usize::from(who)) {
            *late = if steps.is_finite() {
                steps.clamp(0.0, MOST_LATE)
            } else {
                0.0
            };
        }
    }

    /// This one was fired just now, by this player.
    pub(super) fn fired(&mut self, place: usize, who: u8) {
        self.fired[place] = self.late[usize::from(who)];
    }

    /// Keep how they are after this step.
    pub(super) fn keep(&mut self, step: u64, enemies: &[Option<Enemy>; MOST_ENEMIES]) {
        if step % EVERY != 0 {
            return;
        }
        let used = enemies.iter().rposition(Option::is_some);
        let used = &enemies[..used.map_or(0, |last| last + 1)];
        let alive = |one: &Option<Enemy>| one.as_ref().filter(|one| !one.is_dead()).map(Was::of);
        // One before the oldest that anybody needs, to come from.
        let oldest = step.saturating_sub(MOST_LATE as u64 + EVERY);
        let mut all = Vec::new();
        while self.kept.front().is_some_and(|one| one.step < oldest) {
            all = self.kept.pop_front().map_or(all, |one| one.all);
        }
        all.clear();
        all.extend(used.iter().map(alive));
        self.kept.push_back(Moment { step, all });
    }

    /// What this player sees, if the last step that is over is this one.
    pub(super) fn seen_by(&self, who: u8, step: u64) -> Seen<'_> {
        self.seen(self.late[usize::from(who)], step)
    }

    /// What there is to hit for this shot.
    pub(super) fn seen_from(&self, place: usize, step: u64) -> Seen<'_> {
        self.seen(self.fired[place], step)
    }

    fn seen(&self, late: f32, step: u64) -> Seen<'_> {
        if late <= 0.0 {
            return Seen::Now;
        }
        let ago = |one: &Moment| step.saturating_sub(one.step) as f32;
        let Some(first) = self.kept.iter().rposition(|one| ago(one) >= late) else {
            // It has not gone on for so long yet.
            return self.kept.front().map_or(Seen::Now, |oldest| {
                Seen::Then(oldest, self.kept.get(1), 0.0)
            });
        };
        let (before, after) = (&self.kept[first], self.kept.get(first + 1));
        let long = ago(before) - after.map_or(0.0, ago);
        let part = (ago(before) - late) / long.max(1.0);
        Seen::Then(before, after, part)
    }
}

impl Seen<'_> {
    /// Where the feet of this one are, and which way it faces. None if there was nobody yet, or somebody
    /// else in its place.
    pub(super) fn place(self, number: usize, enemy: &Enemy) -> Option<(Vec3, Turn)> {
        let now = Was::of(enemy);
        let (before, after, part) = match self {
            Self::Now => return Some((now.feet, now.facing)),
            Self::Then(before, after, part) => (before, after, part),
        };
        let of = |moment: &Moment| {
            let was = moment.all.get(number).copied().flatten();
            was.filter(|was| was.before == now.before)
        };
        let was = of(before)?;
        let next = after.map_or(Some(now), of).unwrap_or(was);
        if (next.feet - was.feet).length() > JUMPS {
            return Some((was.feet, was.facing));
        }
        let turned = next.facing.0.wrapping_sub(was.facing.0) as i16;
        let facing = was.facing.turned((f32::from(turned) * part) as i32);
        Some((was.feet.lerp(next.feet, part), facing))
    }
}
