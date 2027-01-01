//! The ring of a scope, which goes from one step to the next and does not jump.

use super::carry::eased;
use crate::content::pack::Dot;

/// Seconds to turn it from one step to another.
const TURNS_IN: f32 = 0.14;

/// How far a scope is turned when it is set in this way, from its least to its most.
pub fn zoomed(dot: Option<&Dot>, setting: u8) -> f32 {
    let steps = dot.map_or(0, |dot| dot.zoom.len());
    let last = steps.saturating_sub(1);
    match last {
        0 => 0.0,
        _ => usize::from(setting).min(last) as f32 / last as f32,
    }
}

/// Where the ring is shown.
#[derive(Clone, Copy, Debug, Default)]
pub struct Dial {
    /// Where it comes from and where it goes, if it was seen.
    way: Option<[f32; 2]>,
    /// Seconds since it set out.
    since: f32,
}

impl Dial {
    fn at(&self) -> f32 {
        let [from, to] = self.way.unwrap_or_default();
        from + (to - from) * eased(self.since / TURNS_IN)
    }

    /// Where it is `delta` seconds after the last time, on its way to `to`.
    pub fn follow(&mut self, to: f32, delta: f32) -> f32 {
        if self.way.is_none_or(|[_, wanted]| wanted != to) {
            let from = if self.way.is_some() { self.at() } else { to };
            *self = Self {
                way: Some([from, to]),
                since: 0.0,
            };
        } else {
            self.since += delta;
        }
        self.at()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ring_takes_a_moment_and_does_not_jump() {
        let mut dial = Dial::default();
        assert_eq!(dial.follow(0.5, 0.1), 0.5);
        let mut last = 0.5;
        assert_eq!(dial.follow(1.0, 0.0), 0.5);
        for _ in 0..12 {
            let now = dial.follow(1.0, 1.0 / 60.0);
            assert!(now >= last && now - last < 0.1, "{last} {now}");
            last = now;
        }
        assert_eq!(last, 1.0);
    }
}
