//! What a machine on tracks shows beside its clips: tracks that turn as far as it goes, a frame that sinks to the side
//! of a broken one, a lamp, and smoke when it is done for.

use anyhow::Result;
use backup_sim::STEP_RATE;
use backup_sim::enemies::{Enemy, Mood};
use backup_sim::health::Limb;
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Color, Manager, Mesh3D};

use crate::content::models::{Placed, Shape};
use crate::content::pack::{Shine, Shines};
use crate::render::friend::Shining;
use crate::render::shaders::WorldShader;
use crate::render::view::vector;
use crate::render::voxel::boxes::{self, Part};
use crate::utils::rotation::Rotation;

/// Of each track the model has so many pictures, `track_left_0` and so on, and each is as much further round.
const PICTURES: i32 = 3;
const TRACKS: [&str; 2] = ["track_left_", "track_right_"];
/// So many of them come with every step. More would seem to go backwards.
const A_STEP: f32 = 3.0;
/// How far it leans to a broken track, in degrees.
const SINKS: f32 = 6.0;
/// The part that all others are on, and the points of its lamp and of where it smokes.
const HULL: &str = "hull";
const LAMP: &str = "lamp";
const SMOKE: &str = "smoke";
/// How large the light in the lamp is, in metres.
const LARGE: f32 = 0.045;
const BULB: [Part; 1] = [([-1, -1, -1], [1, 1, 1], [255; 3])];
/// The shader sees by the last one that something shines by itself.
const GLOWS: Color = Color::new(128, 116, 84, 250);
/// What it throws ahead of it: less than a torch.
const SHINES: Shines = Shines {
    kind: Shine::Torch,
    light: [180, 158, 112],
    seen: 1.0,
    infrared: false,
};
/// No player has this number, so its light stops at every one of them.
const NOBODY: u8 = u8::MAX;
/// How long it smokes, in steps.
const SMOKES: u16 = 25 * STEP_RATE as u16;
/// While it is about to call others its lamp goes off and on again, once in so many steps.
const BLINKS: u16 = 24;

/// Of an enemy that is one.
pub struct Machine {
    /// The piece that each is on, and where, in voxels of the whole.
    pub lamp: Option<(usize, Vec3)>,
    pub smoke: Option<(usize, Vec3)>,
    bulb: Mesh3D,
}

/// Whether this is a picture of a track, and which: that of its left one, and its number.
fn picture(part: &str) -> Option<(bool, i32)> {
    let (side, number) = (0..).zip(TRACKS).find_map(|(side, track)| {
        let number = part.strip_prefix(track)?.parse().ok()?;
        Some((side, number))
    })?;
    Some((side == 0, number))
}

fn is_stuck(enemy: &Enemy, is_left: bool) -> bool {
    let [left, right] = Limb::LEGS;
    enemy.health.is_broken(if is_left { left } else { right })
}

/// Whether this part is seen now: of the pictures of a track only one is. One that is broken does not turn.
pub fn has(part: &str, enemy: &Enemy) -> bool {
    let Some((is_left, number)) = picture(part) else {
        return true;
    };
    let turned = match is_stuck(enemy, is_left) {
        true => 0,
        false => (enemy.steps * A_STEP).floor() as i32,
    };
    turned.rem_euclid(PICTURES) == number
}

/// Whether its lamp is on.
pub fn is_lit(enemy: &Enemy) -> bool {
    let is_off = enemy.mood == Mood::Calling && enemy.since % BLINKS >= BLINKS / 2;
    !enemy.is_dead() && !is_off
}

/// Change where the pieces are `moved` to.
pub fn show(shape: &Shape, enemy: &Enemy, moved: &mut [Placed]) {
    let [left, right] = [true, false].map(|is_left| f32::from(u8::from(is_stuck(enemy, is_left))));
    let sinks = Rotation::about(2, SINKS * (left - right));
    for (piece, moved) in shape.pieces.iter().zip(moved) {
        if piece.name == HULL {
            moved.turn = sinks.then(moved.turn);
        }
    }
}

impl Machine {
    pub fn new(
        who: &str,
        shape: &Shape,
        camera: &Camera3D,
        shader: &WorldShader,
        manager: &Manager,
    ) -> Result<Self> {
        let spot = |name| {
            let [x, y, z] = shape.point(name)?;
            Some((shape.piece_with(name)?, Vec3::new(x, y, z)))
        };
        let name = format!("the lamp of {who}");
        let mesh = boxes::closed(&BULB, 0.5).upload()?;
        let bulb = Mesh3D::new(manager, &name, "bulb", mesh, vector(Vec3::ZERO));
        bulb.set_shader(&shader.shader);
        bulb.set_scale(vector(Vec3::new(LARGE, LARGE, LARGE)));
        bulb.set_tint(GLOWS);
        bulb.set_active(false);
        camera.add(&bulb);
        Ok(Self {
            lamp: spot(LAMP),
            smoke: spot(SMOKE),
            bulb,
        })
    }

    /// Show the light in the lamp there, if it is on.
    pub fn glow(&self, lamp: Option<Placed>) {
        self.bulb.set_active(lamp.is_some());
        if let Some(lamp) = lamp {
            self.bulb.set_position(vector(lamp.by));
        }
    }

    pub fn smokes(enemy: &Enemy) -> bool {
        enemy.is_dead() && enemy.since < SMOKES
    }
}

/// What a lamp there throws ahead of it.
pub fn shining(lamp: Placed) -> Shining {
    let ahead = lamp.turn.turn(Vec3::new(0.0, 0.0, -1.0));
    Shining {
        who: NOBODY,
        shines: SHINES,
        at: lamp.by + ahead * LARGE,
        ahead,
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

    const ALL: [&str; 3] = ["ugv_saw", "ugv_ram", "ugv_mast"];

    #[test]
    fn each_has_a_lamp_smoke_and_all_pictures_of_its_tracks() {
        for id in ALL {
            let npc = Npc::load(id).unwrap();
            let shape = npc.shape().unwrap();
            assert!(npc.is_machine(), "{id}");
            assert!(shape.point(LAMP).is_some() && shape.point(SMOKE).is_some());
            let pictures = shape.pieces.iter().filter_map(|one| picture(&one.name));
            assert_eq!(pictures.count(), 6, "{id}");
            assert!(shape.pieces.iter().all(|one| npc.shows(&one.name)), "{id}");
        }
    }

    #[test]
    fn a_track_turns_while_it_drives_and_not_when_it_is_broken() {
        let npc = Npc::load("ugv_saw").unwrap();
        let kind = npc.rules(&npc.shape().unwrap()).unwrap();
        let mut raid = Raid::new(test_room(1), 1, &Loadout::default())
            .with_enemy(kind)
            .with_hurt_enemies(Limb::LeftLeg, 0);
        let mut seen = [[false; 3]; 2];
        for _ in 0..600 {
            raid.step(&Command::default());
            let enemy = raid.snapshot().enemies[0].unwrap();
            for (track, seen) in TRACKS.iter().zip(&mut seen) {
                let now = (0..3).filter(|i| has(&format!("{track}{i}"), &enemy));
                let now: Vec<_> = now.collect();
                assert_eq!(now.len(), 1);
                seen[now[0]] = true;
            }
        }
        assert_eq!(seen, [[true, false, false], [true; 3]]);
    }
}
