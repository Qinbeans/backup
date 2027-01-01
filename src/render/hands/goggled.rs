//! Whether goggles that are down before the eyes have room behind a sight. With them the head stays back at the
//! shoulder, also behind a scope, so that one further ahead on its rail leaves room for them.

use backup_sim::utils::vec3::Vec3;

/// How far ahead of the eye a tube of them ends, and how far its rim is from its middle, in metres.
const LONG: f32 = 0.13;
const WIDE: f32 = 0.024;
/// What is further down than this is no sight, but the stock at the cheek.
const LOW: f32 = -0.01;

/// How much further back than at the shoulder a head can be for them, in metres.
pub const LEANS: f32 = 0.03;
/// Between them and what is behind a sight.
const CLEAR: f32 = 0.002;

/// How much further ahead something would have to be, so that it is not where the tube is. In metres from the
/// eye. None if it is not there.
pub fn further(at: Vec3) -> Option<f32> {
    let is_there = (0.0..LONG).contains(&-at.z) && at.y > LOW && at.x.hypot(at.y) < WIDE;
    is_there.then_some(LONG + CLEAR + at.z)
}

#[cfg(test)]
mod tests {
    use crate::content::kit::Gun;
    use crate::content::placeholders;
    use crate::render::hands::plan::tests::put_together;
    use crate::render::hands::plan::{LooksAt, Plan};
    use crate::storage::stash::Locker;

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

    fn scoped(scope: &'static str, slot: u8) -> Gun {
        let gun = Gun::new("weapons/novacain").with("sight", "items/spurr_mount");
        gun.with("scope", scope).in_slot("sight", slot)
    }

    /// The usual slot is the tenth one on most rifles.
    #[test]
    fn a_short_scope_leaves_room_where_it_usually_is_and_a_long_one_further_ahead() {
        let short = |slot| room(&scoped("items/maelstrom_hit_eagle", slot), LooksAt::First);
        assert!(short(9));
        assert!(!short(5));
        let long = |slot| room(&scoped("items/nightfarce_attacker", slot), LooksAt::First);
        assert!(!long(9));
        assert!(long(12));
        for at in [&short as &dyn Fn(u8) -> bool, &long] {
            let first = (4..30).find(|slot| at(*slot)).unwrap();
            assert!((first..30).all(at), "further ahead is never worse");
        }
    }

    #[test]
    fn behind_a_scope_the_head_only_stays_back_with_goggles() {
        let plan = |slot| Plan::new(&scoped("items/maelstrom_hit_eagle", slot)).unwrap();
        let (near, far) = (plan(12), plan(20));
        assert!(
            (near.eye - far.eye).abs() < 0.001,
            "without them it gets as close as ever"
        );
        for plan in [near, far] {
            let ahead = plan.for_goggles(0.0, 0.0);
            assert!((0.03..0.08).contains(&ahead), "{ahead}");
        }
    }

    /// With a short scope that is where it usually is, and with the long one never far from there. Only the Mk4 and
    /// the Mk16 have no room for that one before the handguard begins.
    #[test]
    fn goggles_fit_behind_a_scope_on_every_gun() {
        let scopes = [
            "items/maelstrom_hit_eagle",
            "items/maelstrom_rasor",
            "items/nightfarce_attacker",
        ];
        let try_all = |scope: &'static str| {
            let mut locker = Locker::unsaved().unwrap();
            let mut all = Vec::new();
            for kind in placeholders::weapons() {
                let folder = placeholders::looks(kind).model.unwrap();
                let gun = Gun::new(folder).with("sight", "items/spurr_mount");
                let gun = gun.with("scope", scope);
                let Some(usual) = put_together(&gun, &mut locker) else {
                    continue;
                };
                let Some(slot) = usual.slots.get("sight").copied() else {
                    continue;
                };
                let lacks = super::super::plan::room(&usual).unwrap().lacks[0];
                let wanted = slot + (lacks / 0.01).ceil() as u8;
                let there = put_together(&usual.in_slot("sight", wanted), &mut locker).unwrap();
                let is_there = there.slots.get("sight") == Some(&wanted);
                let fits = is_there && room(&there, LooksAt::First);
                all.push((folder, scope, wanted - slot, fits));
            }
            all
        };
        let all: Vec<_> = std::thread::scope(|threads| {
            let all = scopes.map(|scope| threads.spawn(move || try_all(scope)));
            all.into_iter()
                .flat_map(|one| one.join().unwrap())
                .collect()
        });
        assert!(all.len() > 30);
        for (gun, scope, more, fits) in all {
            let is_long = scope == "items/nightfarce_attacker";
            let is_short_rail = ["weapons/mk4", "weapons/mk16"].contains(&gun);
            assert_eq!(fits, !(is_long && is_short_rail), "{scope} on {gun}");
            assert!(more == 0 || is_long, "{scope} on {gun}: {more}");
        }
    }
}
