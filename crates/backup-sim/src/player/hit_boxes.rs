//! What of a player a shot can hit. Enemies do without it for whom they aim at, but not for whoever
//! gets in between.

use super::{EYE_HEIGHT, Player};
use crate::enemies::{HitBox, HitBoxes};
use crate::health::Limb;
use crate::utils::angle::Turn;
use crate::utils::vec3::Vec3;

/// How far each reaches to the side, up and back, from the first number to the second, in metres:
/// for somebody who stands, and for somebody who lies.
type Reaches = [[f32; 2]; 3];
const ON_FEET: [(Limb, Reaches); 6] = [
    (Limb::Head, [[-0.13, 0.13], [1.5, 1.8], [-0.15, 0.13]]),
    (Limb::Torso, [[-0.22, 0.22], [0.85, 1.5], [-0.15, 0.15]]),
    (Limb::LeftArm, [[-0.34, -0.22], [0.85, 1.5], [-0.2, 0.1]]),
    (Limb::RightArm, [[0.22, 0.34], [0.85, 1.5], [-0.2, 0.1]]),
    (Limb::LeftLeg, [[-0.2, 0.0], [0.0, 0.85], [-0.13, 0.13]]),
    (Limb::RightLeg, [[0.0, 0.2], [0.0, 0.85], [-0.13, 0.13]]),
];
const LYING: [(Limb, Reaches); 6] = [
    (Limb::Head, [[-0.13, 0.13], [0.15, 0.48], [-0.15, 0.15]]),
    (Limb::Torso, [[-0.22, 0.22], [0.0, 0.35], [0.15, 0.8]]),
    (Limb::LeftArm, [[-0.4, -0.22], [0.0, 0.3], [-0.3, 0.35]]),
    (Limb::RightArm, [[0.22, 0.4], [0.0, 0.3], [-0.3, 0.35]]),
    (Limb::LeftLeg, [[-0.2, 0.0], [0.0, 0.25], [0.8, 1.6]]),
    (Limb::RightLeg, [[0.0, 0.2], [0.0, 0.25], [0.8, 1.6]]),
];

impl Player {
    /// How far away what flies along `direction` hits them, and where, if they look to `yaw`. The dead
    /// are in nobody's way.
    pub(crate) fn first_hit(&self, yaw: Turn, from: Vec3, direction: Vec3) -> Option<(f32, Limb)> {
        if self.health.is_dead() {
            return None;
        }
        let (boxes, high) = match self.is_on_feet() {
            true => (ON_FEET, self.eyes / EYE_HEIGHT),
            false => (LYING, 1.0),
        };
        let boxes = boxes.map(|(limb, [x, y, z])| {
            let corner = |i: usize| Vec3::new(x[i], y[i] * high, z[i]);
            HitBox::new(limb, corner(0), corner(1))
        });
        let feet = self.position + Vec3::new(0.0, self.lifted, 0.0);
        HitBoxes::new(boxes).first_hit(feet, yaw, from, direction)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::rooms::test_room;
    use crate::player::Loadout;

    #[test]
    fn whoever_is_low_is_shot_over() {
        let mut player = Player::new(&test_room(0), &Loadout::default());
        let hit = |player: &Player, height: f32| {
            let from = player.position + Vec3::new(0.0, height, -5.0);
            let met = player.first_hit(Turn::default(), from, Vec3::new(0.0, 0.0, 1.0));
            met.map(|(_, limb)| limb)
        };
        assert_eq!(hit(&player, 1.65), Some(Limb::Head));
        assert_eq!(hit(&player, 1.1), Some(Limb::Torso));
        assert_eq!(hit(&player, 1.9), None);
        player.eyes = 1.1;
        assert_eq!(hit(&player, 1.65), None);
        assert_eq!(hit(&player, 1.1), Some(Limb::Head));
        player.eyes = 0.35;
        assert_eq!(hit(&player, 1.1), None);
        assert_eq!(hit(&player, 0.3), Some(Limb::Head));
    }
}
