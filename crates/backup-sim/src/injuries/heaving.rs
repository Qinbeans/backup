use super::{Sway, nearer, share};
use crate::utils::angle::Turn;
use crate::wire::wire;

/// Steps for one breath, and those in which it goes in and out. The rest is a pause.
const BREATH: u16 = 130;
const IN: u16 = 50;
const OUT: u16 = 65;
/// How far up the view goes from the bottom of a breath to its top, and how far to either side,
/// in degrees.
const UP: f32 = 1.2;
const ASIDE: f32 = 0.12;

/// How much of its strength comes or goes in a step, in percent.
const CHANGES: u8 = 2;

/// Laboured breathing that moves the whole upper body.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Heaving {
    /// In percent.
    much: u8,
    /// Steps since the breath began.
    at: u16,
}

impl Heaving {
    pub(super) fn step(&mut self, wanted: u8) {
        self.much = nearer(self.much, wanted, CHANGES);
        self.at = match self.much {
            0 => 0,
            _ => (self.at + 1) % BREATH,
        };
    }

    /// Whether a breath begins in this step.
    pub fn begins(&self) -> bool {
        self.much > 0 && self.at == 1
    }

    /// How strong it is, from 0 to 1.
    pub fn much(&self) -> f32 {
        share(self.much)
    }

    /// How far the chest is up, from 0 to 1.
    pub fn risen(&self) -> f32 {
        let part = |at: u16, of: u16| f32::from(at.min(of)) / f32::from(of);
        let eased = |part: f32| part * part * (3.0 - 2.0 * part);
        eased(part(self.at, IN)) - eased(part(self.at.saturating_sub(IN), OUT))
    }

    /// As it was at the last of every so many steps, for whoever does not move smoothly.
    pub fn at_every(self, steps: u16) -> Self {
        let at = self.at - self.at % steps.max(1);
        Self { at, ..self }
    }

    pub(crate) fn sway(&self) -> Sway {
        let around = u32::from(self.at) * 65536 / u32::from(BREATH);
        let (aside, _) = Turn(around as u16).sin_cos();
        Sway {
            up: (self.risen() - 0.5) * UP,
            right: aside * ASIDE,
        }
        .times(self.much())
    }

    pub(super) fn number(&self) -> u32 {
        u32::from(self.at) << 8 | u32::from(self.much)
    }
}

wire!(struct Heaving { much, at });

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_begins_breathes_and_ends_without_a_jump() {
        let (mut heaving, mut breaths, mut before) = (Heaving::default(), 0, Sway::default());
        let (mut low, mut high) = (0.0f32, 0.0f32);
        for step in 0..BREATH * 6 {
            let wanted = if step < BREATH * 4 { 100 } else { 0 };
            heaving.step(wanted);
            breaths += u32::from(heaving.begins());
            let sway = heaving.sway();
            let off = (sway.up - before.up).abs() + (sway.right - before.right).abs();
            assert!(off < 0.06, "{off} degrees at step {step}");
            (low, high) = (low.min(sway.up), high.max(sway.up));
            before = sway;
        }
        assert!((5..=6).contains(&breaths), "{breaths}");
        assert!(high > UP * 0.49 && low < -UP * 0.49, "{low} {high}");
        assert_eq!(heaving, Heaving::default());
    }
}
