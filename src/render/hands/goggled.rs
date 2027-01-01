//! Whether goggles that are down before the eyes have room behind a sight.

use backup_sim::utils::vec3::Vec3;

/// How far ahead of the eye a tube of them ends, and how far its rim is from its middle, in metres.
const LONG: f32 = 0.13;
const WIDE: f32 = 0.024;
/// What is further down than this is no sight, but the stock at the cheek.
const LOW: f32 = -0.01;

/// Whether something of a sight is where the tube is, this far from the eye.
pub fn is_in_tube(at: Vec3) -> bool {
    (0.0..LONG).contains(&-at.z) && at.y > LOW && at.x.hypot(at.y) < WIDE
}

#[cfg(test)]
mod tests {
    use crate::content::kit::Gun;
    use crate::render::hands::plan::{LooksAt, Plan};

    fn room(gun: &Gun, looks: LooksAt) -> bool {
        Plan::new(gun).unwrap().has_room(looks)
    }

    #[test]
    fn a_sight_further_ahead_leaves_room_and_one_by_the_eye_does_not() {
        let gun = Gun::new("weapons/mk7").with("sight", "items/eyeotek_holo");
        let at = |slot| gun.clone().in_slot("sight", slot);
        let room = |slot| room(&at(slot), LooksAt::First);
        assert!(!room(0), "it touches them");
        assert!(room(20));
        let first = (0..20).find(|slot| room(*slot)).unwrap();
        assert!((first..30).all(room), "further ahead is never worse");
    }

    #[test]
    fn a_sight_is_as_far_from_the_eye_as_it_is_ahead_on_the_rail() {
        let gun = Gun::new("weapons/mk7").with("sight", "items/red_dot");
        let plan = |slot| Plan::new(&gun.clone().in_slot("sight", slot)).unwrap();
        let (near, far) = (plan(10), plan(20));
        assert!(
            (far.eye - near.eye - 0.1).abs() < 0.001,
            "ten slots are 10 cm"
        );
        // The gun stays at the shoulder.
        assert!((far.at_eye.z - near.at_eye.z).abs() < 0.001);
    }

    #[test]
    fn a_scope_is_looked_through_from_close_by_wherever_it_is() {
        let gun = Gun::new("weapons/mk7").with("sight", "items/spurr_mount");
        let gun = gun.with("scope", "items/nightfarce_attacker");
        for slot in [0, 12, 24] {
            let gun = gun.clone().in_slot("sight", slot);
            assert!(!room(&gun, LooksAt::First), "in slot {slot}");
        }
    }
}
