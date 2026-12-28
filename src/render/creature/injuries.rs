//! What injuries do to how an enemy stands and moves, on top of any clip: it bends over and its
//! shoulders go up and down with every breath, and its arms tremble.

use backup_sim::STEP_RATE;
use backup_sim::injuries::{Injuries, Sway};
use backup_sim::utils::vec3::Vec3;

use super::pose::POSES;
use crate::content::models::{Placed, Shape};
use crate::utils::rotation::Rotation;

/// Steps from one pose to the next.
const EVERY: u16 = (STEP_RATE as f32 / POSES) as u16;
/// How far a heaving body bends over with its chest up, and how much further with it down, in
/// degrees; and how far its shoulders go up, in voxels.
const BENT: f32 = 5.0;
const HEAVES: f32 = 9.0;
const SHOULDERS: f32 = 1.0;
/// How much further arms go than the shots, so that it is seen.
const SHAKES: f32 = 3.0;
/// The part that bends, and those on it that stay as they are turned.
const TORSO: &str = "torso";
const ARMS: [&str; 2] = ["arm_left", "arm_right"];
const OTHERS: [&str; 3] = ["head", "leg_left", "leg_right"];

/// Change where the pieces are `moved` to. A model without such parts is left as it is.
pub fn show(shape: &Shape, injuries: &Injuries, moved: &mut [Placed]) {
    let heaving = injuries.heaving.at_every(EVERY);
    let much = heaving.much();
    let bent = (BENT + HEAVES * (1.0 - heaving.risen())) * much;
    let shoulders = Vec3::new(0.0, SHOULDERS * heaving.risen() * much, 0.0);
    let Sway { up, right } = injuries.shaking.at_every(EVERY).sway();
    let shakes = Rotation::about(0, up * SHAKES).then(Rotation::about(1, -right * SHAKES));
    for (piece, moved) in shape.pieces.iter().zip(moved) {
        let name = piece.name.as_str();
        if name == TORSO {
            moved.turn = Rotation::about(0, -bent).then(moved.turn);
        }
        // Whoever goes on hands and feet has the arms on something else, and the hands stay down.
        let is_on_it = piece
            .parent
            .is_some_and(|parent| shape.pieces[parent].name == TORSO);
        if ARMS.contains(&name) {
            moved.turn = moved.turn.then(shakes);
        }
        if ARMS.contains(&name) && is_on_it {
            moved.by += shoulders;
        }
        if is_on_it && (ARMS.contains(&name) || OTHERS.contains(&name)) {
            moved.turn = moved.turn.then(Rotation::about(0, bent));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::pack::Npc;

    fn placed(shape: &Shape, injuries: &Injuries) -> Vec<Placed> {
        let mut moved = vec![Placed::AT_REST; shape.pieces.len()];
        show(shape, injuries, &mut moved);
        shape.placed(&moved)
    }

    #[test]
    fn nothing_changes_for_the_unhurt_and_legs_stay_where_they_are() {
        use backup_sim::health::Limb;
        use backup_sim::level::rooms::test_room;
        use backup_sim::player::Loadout;
        use backup_sim::protocol::Command;
        use backup_sim::raid::Raid;

        for id in ["bandit_a", "raider_a"] {
            let npc = Npc::load(id).unwrap();
            let shape = npc.shape().unwrap();
            let rest = placed(&shape, &Injuries::default());
            let unmoved = vec![Placed::AT_REST; shape.pieces.len()];
            let still = shape.placed(&unmoved);
            let kind = npc.rules(&shape).unwrap();
            let raid = Raid::new(test_room(1), 1, &Loadout::default()).with_enemy(kind);
            let mut raid = raid
                .with_hurt_enemies(Limb::Torso, 10)
                .with_hurt_enemies(Limb::Arms, 0);
            for _ in 0..60 {
                raid.step(&Command::default());
            }
            let hurt = placed(&shape, &raid.snapshot().enemies[0].unwrap().injuries);
            for (i, piece) in shape.pieces.iter().enumerate() {
                let off = |placed: &[Placed]| {
                    let [x, y, z] = piece.at.map(|at| at as f32);
                    let at = Vec3::new(x, y, z);
                    (placed[i].put(at) - still[i].put(at)).length()
                };
                assert!(off(&rest) < 1e-3, "{id}: {}", piece.name);
                match piece.name.as_str() {
                    "leg_left" | "leg_right" | "shin_left" | "shin_right" => {
                        assert!(off(&hurt) < 1e-2, "{id}: {}", piece.name);
                    }
                    "arm_left" | "arm_right" | "head" => {
                        assert!(off(&hurt) > 0.5, "{id}: {}", piece.name);
                    }
                    _ => {}
                }
            }
        }
    }
}
