use super::{Sway, nearer, share};
use crate::utils::angle::Turn;
use crate::wire::wire;

/// Waves on top of each other: how much of a turn each makes in a step, where it begins, and
/// how far it goes in degrees. They are as good as never together again, at about one, two and a
/// half, and five in a second.
const UP: [(u16, u16, f32); 3] = [(983, 0, 0.60), (2621, 9000, 0.38), (5680, 21000, 0.20)];
const RIGHT: [(u16, u16, f32); 3] = [(1201, 30000, 0.60), (3168, 0, 0.38), (5024, 14000, 0.20)];

/// How much of its strength comes or goes in a step, in percent.
const CHANGES: u8 = 4;

/// Hands that cannot be held still.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Shaking {
    /// In percent. With both arms broken it is more than 100.
    much: u8,
    /// Steps since it began. The waves go on over its end.
    at: u16,
}

impl Shaking {
    pub(super) fn step(&mut self, wanted: u8) {
        self.much = nearer(self.much, wanted, CHANGES);
        self.at = match self.much {
            0 => 0,
            _ => self.at.wrapping_add(1),
        };
    }

    /// As it was at the last of every so many steps, for whoever does not move smoothly.
    pub fn at_every(self, steps: u16) -> Self {
        let at = self.at - self.at % steps.max(1);
        Self { at, ..self }
    }

    pub fn sway(&self) -> Sway {
        let sum = |waves: [(u16, u16, f32); 3]| {
            let wave = |(speed, begins, far): (u16, u16, f32)| {
                let turn = Turn(self.at.wrapping_mul(speed).wrapping_add(begins));
                turn.sin_cos().0 * far
            };
            waves.into_iter().fold(0.0, |sum, one| sum + wave(one))
        };
        Sway {
            up: sum(UP),
            right: sum(RIGHT),
        }
        .times(share(self.much))
    }

    pub(super) fn number(&self) -> u32 {
        u32::from(self.at) << 8 | u32::from(self.much)
    }
}

wire!(struct Shaking { much, at });

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_wanders_quickly_and_a_little_and_never_jumps() {
        let (mut shaking, mut before) = (Shaking::default(), Sway::default());
        let (mut far, mut turns, mut rose) = (0.0f32, 0, false);
        let seconds = 1200;
        for step in 0..60 * seconds {
            shaking.step(100);
            let sway = shaking.sway();
            let moved = (sway.up - before.up, sway.right - before.right);
            assert!(
                moved.0.abs().max(moved.1.abs()) < 0.29,
                "{moved:?} at step {step}"
            );
            far = far.max(sway.up.abs()).max(sway.right.abs());
            turns += u32::from((moved.0 > 0.0) != rose);
            rose = moved.0 > 0.0;
            before = sway;
        }
        assert!((0.9..1.2).contains(&far), "{far} degrees");
        assert!(turns / seconds >= 4, "{turns} in {seconds} s");
        for _ in 0..50 {
            shaking.step(0);
        }
        assert_eq!(shaking, Shaking::default());
    }
}
