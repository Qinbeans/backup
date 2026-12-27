use backup_sim::protocol::Kick;
use backup_sim::utils::angle::Turn;

use super::input::Aim;

/// Seconds in which most of a kick has reached the view.
const REACHES: f32 = 0.022;

/// Throws the view up after a shot: fast, but not in one jump. It is never brought down
/// again, which the player has to do.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Recoil {
    /// Degrees up and to the right that are still to come.
    left: [f32; 2],
}

impl Recoil {
    pub fn add(&mut self, kick: Kick) {
        self.left[0] += Turn::degrees(kick.up);
        self.left[1] += Turn::degrees(kick.right);
    }

    /// Move `aim` by as much as `delta` seconds do.
    pub fn push(&mut self, aim: &mut Aim, delta: f32) {
        let part = 1.0 - (-delta / REACHES).exp();
        let [up, right] = self.left.map(|left| left * part);
        *aim = Aim::new(aim.yaw + right, aim.pitch + up);
        self.left = [self.left[0] - up, self.left[1] - right];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn climbs_as_far_at_every_frame_rate_and_stays_there() {
        for rate in [30, 120] {
            let (mut recoil, mut aim) = (Recoil::default(), Aim::new(0.0, 0.0));
            for _ in 0..5 {
                recoil.add(Kick { up: 182, right: 91 });
                for _ in 0..rate {
                    recoil.push(&mut aim, 1.0 / rate as f32);
                }
            }
            let off = (aim.pitch - 5.0).abs().max((aim.yaw - 2.5).abs());
            assert!(off < 0.01, "{aim:?}");
        }
    }
}
