//! Tells whoever aims with a sight that can be set how that is done, until they have seen it a
//! few times.

/// How many times it is shown in all.
const TIMES: u8 = 3;
/// Seconds after which it has been seen, and for which it stays at most.
const SEEN: f32 = 1.0;
const STAYS: f32 = 5.0;

#[derive(Clone, Copy, Debug, Default)]
pub struct SightHint {
    /// Seconds since the eye came to the sight.
    since: f32,
    /// It is one of the first times, and has been counted.
    is_counted: bool,
}

impl SightHint {
    /// Let `delta` seconds pass. `aims` is whether the eye is at a sight that can be set, and
    /// `times` how often this was shown before. Returns whether that is one more now.
    pub fn update(&mut self, aims: bool, times: u8, delta: f32) -> bool {
        if !aims {
            *self = Self::default();
            return false;
        }
        self.since += delta;
        let is_new = !self.is_counted && times < TIMES && self.since >= SEEN;
        self.is_counted |= is_new;
        is_new
    }

    /// Whether it is to be seen now.
    pub fn is_shown(&self, times: u8) -> bool {
        self.since > 0.0 && self.since < STAYS && (self.is_counted || times < TIMES)
    }
}

/// What it says, with the name of the key still in brackets. `sets` is what is changed.
pub fn words(sets: &str, has_key: bool) -> String {
    match has_key {
        true => format!("Wheel or [Set sight]: {sets}"),
        false => format!("Wheel: {sets}"),
    }
}

/// The same about a magnifier, wherever it is now.
pub fn magnifier(is_aside: bool) -> &'static str {
    match is_aside {
        true => "[Magnifier]: magnifier back",
        false => "[Magnifier]: magnifier aside",
    }
}

/// The same about a second sight, for whoever looks through the one or the other.
pub fn other(is_canted: bool) -> &'static str {
    match is_canted {
        true => "[Canted sight]: back to the main sight",
        false => "[Canted sight]: second sight",
    }
}

/// The same about the distance that a scope is set for.
pub const RANGES: &str = "[Range up], [Range down]: distance";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_shown_the_first_three_times() {
        let (mut hint, mut times) = (SightHint::default(), 0);
        let mut aim = |seconds: f32| {
            let mut shown = 0;
            for _ in 0..(seconds * 60.0) as u32 {
                times += u8::from(hint.update(true, times, 1.0 / 60.0));
                shown += u32::from(hint.is_shown(times));
            }
            hint.update(false, times, 1.0 / 60.0);
            assert!(!hint.is_shown(times));
            (shown, times)
        };
        // A glance does not count, as nobody can read that fast.
        let (shown, times) = aim(0.5);
        assert!(shown > 20 && times == 0);
        for n in 1..=3 {
            let (shown, times) = aim(8.0);
            assert!((290..=300).contains(&shown), "{shown}");
            assert_eq!(times, n);
        }
        assert_eq!(aim(8.0), (0, 3));
    }

    #[test]
    fn it_names_the_key_if_there_is_one() {
        use crate::config::bindings::Bindings;
        let keys = Bindings::default();
        assert_eq!(keys.fill(&words("zoom", true)), "Wheel or X: zoom");
        assert_eq!(keys.fill(&words("ring", false)), "Wheel: ring");
        assert_eq!(keys.fill(RANGES), "Page Up, Page Down: distance");
    }
}
