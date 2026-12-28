//! How fast time goes in the game while a raid goes on at the server. Two clocks are never quite
//! the same, and the way between them gets longer and shorter.
//!
//! The player themselves are ahead of the raid, by so much that what they want is there just before it
//! is needed. Everybody else is seen a little late, so that there is always something that they are on
//! their way to. Both are kept by going a little faster or slower, which nobody sees.

use std::collections::VecDeque;

/// So many answers are looked at, of a second.
const LOOKS_AT: usize = 30;
/// Commands are there for so many steps before they are needed, but for the worst of these answers: one
/// of so many. What is on the way for much longer only now and then is not waited for.
const EARLY: i16 = 2;
const WORST: usize = 5;
/// If they are not there again and again, it is one step more each time, up to so many. Once in so many
/// answers is not worth it, and after as many without that it is one less.
const MOST_CUSHION: i16 = 4;
const CALM: u32 = 120;
/// Further off than this, in steps, one does not go faster but goes there. At first nothing has been
/// done yet, so that is of no harm: for so many answers, after the first few.
const JUMPS: i32 = 12;
const FIRST: std::ops::Range<u32> = 3..20;
/// How much faster or slower for each step that one is off, and at most.
const PULLS: f32 = 0.008;
const MOST_PULL: f32 = 0.05;
/// Whoever is further ahead than [`JUMPS`] is late with everything they do, and loses that sooner.
const MOST_BRAKE: f32 = 0.2;

/// For the player themselves.
#[derive(Debug, Default)]
pub struct Pace {
    margins: VecDeque<i16>,
    cushion: i16,
    missed: u32,
    calm: u32,
    answers: u32,
    /// Answers about a step before this one are from before the last jump.
    since: u32,
}

impl Pace {
    /// `margin` and `missed` are as the server says them with a view of this step.
    pub fn hear(&mut self, step: u32, margin: Option<i16>, missed: u32) {
        let has_missed = missed > std::mem::replace(&mut self.missed, missed);
        if step < self.since {
            return;
        }
        self.answers += 1;
        self.calm += 1;
        if has_missed && self.answers > FIRST.end {
            if self.calm < CALM {
                self.cushion = (self.cushion + 1).min(MOST_CUSHION);
            }
            self.calm = 0;
        } else if self.calm > CALM {
            (self.calm, self.cushion) = (0, (self.cushion - 1).max(0));
        }
        if let Some(margin) = margin {
            if self.margins.len() == LOOKS_AT {
                self.margins.pop_front();
            }
            self.margins.push_back(margin);
        }
    }

    /// How many steps further ahead one has to be.
    fn lacks(&self) -> i32 {
        let mut all: Vec<i16> = self.margins.iter().copied().collect();
        if all.is_empty() {
            return 0;
        }
        all.sort_unstable();
        let worst = all[all.len() / WORST];
        i32::from(EARLY + self.cushion) - i32::from(worst)
    }

    /// How many steps to do at once, beside the one after `step`.
    pub fn jumps(&mut self, step: u32) -> u32 {
        let lacks = self.lacks();
        let least = if FIRST.contains(&self.answers) {
            0
        } else {
            JUMPS
        };
        if lacks <= least {
            return 0;
        }
        self.margins.clear();
        self.since = step + lacks as u32;
        lacks as u32
    }

    /// How fast time goes, where 1 is as it always does.
    pub fn rate(&self) -> f32 {
        let lacks = self.lacks();
        let least = if lacks < -JUMPS {
            MOST_BRAKE
        } else {
            MOST_PULL
        };
        1.0 + (lacks as f32 * PULLS).clamp(-least, MOST_PULL)
    }
}

/// Everybody else is seen as they were so many steps ago, a tenth of a second. If there is too little
/// to show for that, it becomes more for a while.
const BEHIND: u32 = 6;
const MOST_BEHIND: u32 = 9;
/// So many views are looked at, of two seconds.
const VIEWS: usize = 60;
/// Further off than this, in steps, everybody just is where they are now.
const FAR: f64 = 30.0;

/// For everybody else.
#[derive(Debug)]
pub struct Shown {
    /// The step that is shown, and somewhere on the way to the next one.
    pub at: f64,
    /// How far the raid was ahead of the steps done here, each time that a view came.
    ahead: VecDeque<f64>,
    behind: u32,
    calm: u32,
    is_short: bool,
}

impl Default for Shown {
    fn default() -> Self {
        Self {
            at: 0.0,
            ahead: VecDeque::new(),
            behind: BEHIND,
            calm: 0,
            is_short: false,
        }
    }
}

impl Shown {
    /// A view of this step has come, after `now` steps were done here.
    pub fn hear(&mut self, step: u64, now: u64) {
        if self.ahead.len() == VIEWS {
            self.ahead.pop_front();
        }
        self.ahead.push_back(step as f64 - now as f64);
    }

    /// One step here. `newest` is that of the last view.
    pub fn step(&mut self, now: u64, newest: u64) {
        // Those that came the soonest say best how far the raid is.
        let Some(ahead) = self.ahead.iter().copied().max_by(f64::total_cmp) else {
            return;
        };
        let wanted = now as f64 + ahead - f64::from(self.behind);
        let off = wanted - self.at;
        if off.abs() > FAR {
            self.at = wanted;
        } else {
            self.at += 1.0 + (off * 0.05).clamp(-0.1, 0.1);
        }
        let is_short = self.at > newest as f64;
        self.calm += 1;
        if is_short && !std::mem::replace(&mut self.is_short, is_short) {
            (self.calm, self.behind) = (0, (self.behind + 1).min(MOST_BEHIND));
        } else if self.calm > CALM * 2 {
            (self.calm, self.behind) = (0, (self.behind - 1).max(BEHIND));
        }
        self.is_short = is_short;
        self.at = self.at.min(newest as f64);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A game and a server with `way` steps from one to the other, whose clocks differ by one part of
    /// so many. Returns the margins of the last seconds.
    fn play(way: u32, differs: f64) -> (Vec<i16>, u32) {
        let mut pace = Pace::default();
        let (mut own, mut owed) = (0u32, 0.0);
        let mut said: VecDeque<(u32, u32)> = VecDeque::new();
        let mut told: VecDeque<(u32, u32, i16)> = VecDeque::new();
        let (mut last, mut jumps) = (Vec::new(), 0);
        for step in 1..20_000u32 {
            owed += f64::from(pace.rate()) * (1.0 + differs);
            while owed >= 1.0 {
                owed -= 1.0;
                let more = pace.jumps(own);
                jumps += u32::from(more > 0);
                own += 1 + more;
                if own % 2 == 0 {
                    said.push_back((step + way, own));
                }
            }
            while said.front().is_some_and(|(at, _)| *at <= step) {
                let (_, newest) = said.pop_front().unwrap();
                let margin = (i64::from(newest) - i64::from(step)) as i16;
                told.push_back((step + way, step, margin));
                if step > 15_000 {
                    last.push(margin);
                }
            }
            while told.front().is_some_and(|(at, ..)| *at <= step) {
                let (_, of, margin) = told.pop_front().unwrap();
                pace.hear(of, Some(margin), 0);
            }
        }
        (last, jumps)
    }

    #[test]
    fn whoever_is_far_too_early_is_not_for_long() {
        let (mut pace, mut margin) = (Pace::default(), 60.0);
        let mut steps = 0;
        while margin > 12.0 {
            steps += 1;
            pace.hear(steps, Some(margin as i16), 0);
            assert_eq!(pace.jumps(steps), 0, "never forward");
            margin -= 1.0 - pace.rate();
        }
        assert!(steps < 6 * 60, "{steps}");
    }

    #[test]
    fn commands_are_there_just_in_time() {
        for way in [0, 2, 5, 12] {
            for differs in [0.0, 0.002, -0.002] {
                let (last, jumps) = play(way, differs);
                let is_good = |margin: &i16| (0..=6).contains(margin);
                assert!(last.iter().all(is_good), "{way} {differs}: {last:?}");
                assert!(jumps <= 3, "{way} {differs}: {jumps}");
            }
        }
    }

    #[test]
    fn others_are_a_tenth_of_a_second_behind_and_never_go_back() {
        let mut shown = Shown::default();
        let mut newest = 0;
        for now in 0..2000u64 {
            // Nothing comes for 13 steps now and then.
            if now % 2 == 0 && now % 100 > 10 {
                newest = 500 + now;
                shown.hear(newest, now);
            }
            let before = shown.at;
            shown.step(now, newest);
            assert!(shown.at >= before, "{now}");
            if now > 500 {
                let behind = (500 + now) as f64 - shown.at;
                assert!((5.0..=13.0).contains(&behind), "{now}: {behind}");
            }
        }
    }
}
