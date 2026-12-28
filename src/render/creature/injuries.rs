//! What injuries do to how an enemy stands and moves, on top of any clip: it bends over and its
//! shoulders go up and down with every breath, an arm that is broken trembles, and over a broken
//! leg, which it drags stiffly, it lurches to that side.

use backup_sim::STEP_RATE;
use backup_sim::enemies::{Enemy, Mood};
use backup_sim::health::Limb;
use backup_sim::injuries::Sway;
use backup_sim::utils::vec3::Vec3;

use crate::content::models::{Placed, Shape};
use crate::render::body::POSES;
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
/// How far it leans to a broken leg, and how much further while that carries it, in degrees; how
/// far it bends over with both of them, and how much of a step such a leg still makes.
const LEANS: f32 = 4.0;
const LURCHES: f32 = 13.0;
const CROUCHES: f32 = 10.0;
const DRAGS: f32 = 0.35;
/// The part that bends, and those on it that stay as they are turned.
const TORSO: &str = "torso";
const ARMS: [&str; 2] = ["arm_left", "arm_right"];
const LEGS: [[&str; 2]; 2] = [["leg_left", "shin_left"], ["leg_right", "shin_right"]];
const HEAD: &str = "head";

/// How far it leans to its left on broken legs, in degrees, and whether it walks.
fn limping(enemy: &Enemy) -> (f32, bool) {
    let walks = matches!(enemy.mood, Mood::Roaming | Mood::Hunting | Mood::Charging)
        && !enemy.is_flinching();
    if enemy.is_dead() || !enemy.limps() {
        return (0.0, false);
    }
    let [left, right] = Limb::LEGS.map(|leg| enemy.health.is_broken(leg));
    let stands = LEANS * (f32::from(u8::from(left)) - f32::from(u8::from(right)));
    if !walks || !enemy.grunts() {
        return (stands, walks);
    }
    // Up and down again while that foot is on the floor, in as many poses as the clip has.
    let part = (enemy.steps.fract() * POSES / 2.0).floor() / (POSES / 2.0);
    let lurches = LURCHES * (part * std::f32::consts::PI).sin();
    let side = if enemy.foot() == Limb::LeftLeg {
        1.0
    } else {
        -1.0
    };
    (stands + side * lurches, walks)
}

/// Change where the pieces are `moved` to. A model without such parts is left as it is.
pub fn show(shape: &Shape, enemy: &Enemy, moved: &mut [Placed]) {
    let injuries = &enemy.injuries;
    let (leans, walks) = limping(enemy);
    let broken = |limb: Limb| enemy.health.is_broken(limb);
    let heaving = injuries.heaving.at_every(EVERY);
    let much = heaving.much();
    let is_down = !enemy.is_dead() && enemy.health.broken(Limb::LEGS) == Limb::LEGS.len();
    let bent = (BENT + HEAVES * (1.0 - heaving.risen())) * much;
    let bent = bent + if is_down { CROUCHES } else { 0.0 };
    let bends = Rotation::about(0, -bent).then(Rotation::about(2, leans));
    let shoulders = Vec3::new(0.0, SHOULDERS * heaving.risen() * much, 0.0);
    let Sway { up, right } = injuries.shaking.at_every(EVERY).sway();
    let shakes = Rotation::about(0, up * SHAKES).then(Rotation::about(1, -right * SHAKES));
    for (piece, moved) in shape.pieces.iter().zip(moved) {
        let name = piece.name.as_str();
        if name == TORSO {
            moved.turn = bends.then(moved.turn);
        }
        for (names, leg) in LEGS.iter().zip(Limb::LEGS) {
            if walks && broken(leg) && names.contains(&name) {
                moved.turn = Rotation::of_one(moved.turn.as_one() * DRAGS);
            }
        }
        // Whoever goes on hands and feet has the arms on something else, and the hands stay down.
        let is_on_it = piece
            .parent
            .is_some_and(|parent| shape.pieces[parent].name == TORSO);
        let arm = ARMS.iter().position(|arm| *arm == name);
        // Until it has stopped, also one that is no longer broken.
        let is_steady = |side: usize| !broken(Limb::ARMS[side]) && enemy.shakes();
        if arm.is_some_and(|side| !is_steady(side)) {
            moved.turn = moved.turn.then(shakes);
        }
        if arm.is_some() && is_on_it {
            moved.by += shoulders;
        }
        let is_leg = LEGS.iter().flatten().any(|leg| *leg == name);
        if is_on_it && (arm.is_some() || is_leg || name == HEAD) {
            moved.turn = moved.turn.then(bends.back());
        }
    }
}

#[cfg(test)]
mod tests {
    use backup_sim::level::rooms::test_room;
    use backup_sim::player::Loadout;
    use backup_sim::protocol::Command;
    use backup_sim::raid::Raid;

    use super::*;
    use crate::content::pack::Npc;

    /// Its pieces a second after it was hurt like this, and what it looks like without that.
    fn hurt(id: &str, limbs: &[(Limb, u16)]) -> (Shape, Vec<Placed>, Vec<Placed>) {
        let npc = Npc::load(id).unwrap();
        let shape = npc.shape().unwrap();
        let kind = npc.rules(&shape).unwrap();
        let raid = Raid::new(test_room(1), 1, &Loadout::default()).with_enemy(kind);
        let mut raid = limbs.iter().fold(raid, |raid, (limb, left)| {
            raid.with_hurt_enemies(*limb, *left)
        });
        for _ in 0..60 {
            raid.step(&Command::default());
        }
        let still = vec![Placed::AT_REST; shape.pieces.len()];
        let mut moved = still.clone();
        show(&shape, &raid.snapshot().enemies[0].unwrap(), &mut moved);
        let (hurt, still) = (shape.placed(&moved), shape.placed(&still));
        (shape, hurt, still)
    }

    /// How far a piece is from where it would be.
    fn off(id: &str, limbs: &[(Limb, u16)]) -> impl Fn(&str) -> f32 {
        let (shape, hurt, still) = hurt(id, limbs);
        move |name| {
            let i = shape.pieces.iter().position(|piece| piece.name == name);
            let i = i.unwrap();
            let at = Vec3::new(0.0, 0.0, 0.0);
            let far = |at| (hurt[i].put(at) - still[i].put(at)).length();
            far(at).max(far(Vec3::new(3.0, 3.0, 12.0)))
        }
    }

    const LEGS: [&str; 4] = ["leg_left", "leg_right", "shin_left", "shin_right"];

    #[test]
    fn nothing_changes_for_the_unhurt_and_legs_stay_where_they_are() {
        for id in ["bandit_a", "raider_a"] {
            let whole = off(id, &[]);
            let both = Limb::ARMS.map(|arm| (arm, 0));
            let limbs = [both[0], both[1], (Limb::Torso, 10)];
            let hurt = off(id, &limbs);
            for name in ["arm_left", "arm_right", "head"] {
                assert!(whole(name) < 1e-3, "{id}: {name}");
                assert!(hurt(name) > 0.5, "{id}: {name}");
            }
            for name in LEGS {
                assert!(whole(name) < 1e-3, "{id}: {name}");
                assert!(hurt(name) < 1e-2, "{id}: {name}");
            }
        }
    }

    #[test]
    fn only_the_arm_that_is_broken_trembles() {
        let hurt = off("bandit_a", &[(Limb::RightArm, 0)]);
        assert!(hurt("arm_right") > 0.2, "{}", hurt("arm_right"));
        assert!(hurt("arm_left") < 1e-3 && hurt("head") < 1e-3);
    }

    #[test]
    fn it_leans_to_the_leg_that_is_broken() {
        let head = |limbs: &[(Limb, u16)]| {
            let (shape, hurt, still) = hurt("bandit_a", limbs);
            let i = shape.pieces.iter().position(|piece| piece.name == "head");
            let i = i.unwrap();
            hurt[i].put(Vec3::ZERO).x - still[i].put(Vec3::ZERO).x
        };
        assert!(head(&[(Limb::LeftLeg, 0)]) < -0.5);
        assert!(head(&[(Limb::RightLeg, 0)]) > 0.5);
    }
}
