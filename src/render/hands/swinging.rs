//! What is only swung, such as a hammer, in the hands of whoever plays: both fists around its haft. It goes back over
//! the right shoulder, comes down across the view and stays there for a moment, as heavy as it is.

use anyhow::{Context, Result};
use backup_sim::player::Stage;
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Color, Manager, Mesh3D};

use super::arms::Arms;
use super::carry::{Moment, eased};
use super::plan::VOXEL;
use crate::content::kit;
use crate::content::models::Shape;
use crate::render::shaders::WorldShader;
use crate::render::swings::{Held, Key, key};
use crate::render::view::vector;
use crate::utils::rotation::Rotation;

/// A blow lands halfway, as the rules say. All of it is seen from the eye.
const BLOW: [Key; 14] = [
    key(
        0.0,
        [0.12, -0.165, -0.44],
        [0.378, 0.659, -0.65],
        0.24,
        [0.0, -0.8, -0.6],
        [[0.89, -0.45, 0.05], [0.89, -0.24, -0.39]],
    ),
    key(
        0.1,
        [0.152, -0.122, -0.402],
        [0.356, 0.886, -0.296],
        0.24,
        [0.0, -0.51, -0.86],
        [[0.66, -0.75, 0.06], [0.82, -0.51, -0.26]],
    ),
    key(
        0.2,
        [0.199, -0.02, -0.31],
        [0.411, 0.842, 0.35],
        0.24,
        [0.0, 0.3, -0.95],
        [[0.79, -0.59, -0.19], [0.39, -0.92, 0.01]],
    ),
    key(
        0.3,
        [0.209, 0.05, -0.231],
        [0.498, 0.561, 0.661],
        0.24,
        [0.1, 0.86, -0.5],
        [[0.54, -0.71, -0.45], [0.6, -0.8, -0.06]],
    ),
    key(
        0.37,
        [0.209, 0.064, -0.239],
        [0.529, 0.537, 0.657],
        0.24,
        [0.1, 0.86, -0.5],
        [[0.47, -0.77, -0.42], [0.68, -0.73, -0.07]],
    ),
    key(
        0.41,
        [0.169, 0.041, -0.349],
        [0.411, 0.883, 0.227],
        0.22,
        [0.0, 0.3, -0.95],
        [[0.88, -0.46, -0.12], [0.92, -0.39, -0.01]],
    ),
    key(
        0.455,
        [0.121, -0.045, -0.407],
        [0.234, 0.817, -0.527],
        0.19,
        [-0.2, -0.61, -0.76],
        [[1.0, -0.01, -0.02], [0.96, -0.28, -0.01]],
    ),
    key(
        0.5,
        [0.067, -0.15, -0.398],
        [0.008, 0.289, -0.957],
        0.16,
        [-0.35, -0.93, -0.1],
        [[0.98, -0.1, 0.16], [0.97, -0.24, -0.07]],
    ),
    key(
        0.54,
        [0.043, -0.155, -0.407],
        [-0.038, 0.01, -0.999],
        0.16,
        [-0.75, -0.6, 0.3],
        [[0.86, -0.5, -0.02], [0.99, -0.14, 0.09]],
    ),
    key(
        0.6,
        [0.032, -0.167, -0.416],
        [-0.101, -0.124, -0.987],
        0.16,
        [-0.72, -0.58, 0.38],
        [[0.68, -0.73, -0.01], [0.99, 0.04, 0.1]],
    ),
    key(
        0.72,
        [0.029, -0.173, -0.42],
        [-0.119, -0.159, -0.98],
        0.17,
        [-0.72, -0.58, 0.38],
        [[0.76, -0.65, -0.01], [0.99, 0.05, 0.15]],
    ),
    key(
        0.8,
        [0.042, -0.173, -0.413],
        [0.11, 0.106, -0.988],
        0.19,
        [-0.55, -0.81, 0.2],
        [[0.93, -0.36, 0.0], [0.95, -0.3, 0.04]],
    ),
    key(
        0.9,
        [0.078, -0.17, -0.412],
        [0.15, 0.508, -0.848],
        0.23,
        [-0.1, -0.91, -0.4],
        [[0.98, -0.21, 0.05], [0.82, -0.5, -0.28]],
    ),
    key(
        1.0,
        [0.12, -0.165, -0.44],
        [0.378, 0.659, -0.65],
        0.24,
        [0.0, -0.8, -0.6],
        [[0.89, -0.45, 0.05], [0.89, -0.24, -0.39]],
    ),
];
/// Over the shoulder, to sprint.
const LOWERED: Held = Held {
    at: Vec3::new(0.13, -0.19, -0.36),
    haft: Vec3::new(0.42, 0.886, 0.199),
    face: Vec3::new(0.0, 0.165, -0.983),
    apart: 0.24,
    elbows: [
        Vec3::new(0.557, -0.809, -0.18),
        Vec3::new(0.697, -0.715, 0.0),
    ],
    torso: [0.0; 2],
};
/// How far below the view it is before it is taken out, and how far its head is tipped forward there, in
/// degrees: the arms hang down then, and a wrist does not bend.
const AWAY: Vec3 = Vec3::new(0.04, -0.62, 0.06);
const TIPPED: f32 = -25.0;

/// Where it is at a moment.
fn now(moment: &Moment) -> Held {
    let part = match moment.doing {
        Some((Stage::Strike, part)) => part,
        _ => 0.0,
    };
    let held = Held::during(&BLOW, part).towards(&LOWERED, eased(moment.lowered));
    let [up, right] = moment.off;
    let turn = Rotation::about(0, up).then(Rotation::about(1, -right));
    let away = 1.0 - eased(moment.raised);
    let tipped = Rotation::about(0, TIPPED * away);
    Held {
        at: turn.turn(held.at + moment.moved) + AWAY * away,
        haft: turn.turn(tipped.turn(held.haft)),
        face: turn.turn(tipped.turn(held.face)),
        ..held
    }
}

/// Something that is only swung, as it is seen by the one who holds it.
pub struct Swung {
    /// The origin of all is the grip. Nothing on it moves by itself.
    parts: Vec<Mesh3D>,
}

impl Swung {
    /// `number` tells it from the other weapon, which may be of the same kind.
    pub fn new(
        number: usize,
        gun: &kit::Gun,
        camera: &Camera3D,
        shader: &WorldShader,
        manager: &Manager,
    ) -> Result<Self> {
        let shape = Shape::load(gun.folder)?;
        let grip = shape.point("grip");
        let grip = grip.with_context(|| format!("{} has no point grip", gun.folder))?;
        let mut parts = Vec::new();
        for of in &shape.pieces {
            let origin = std::array::from_fn(|n| grip[n] - of.at[n] as f32);
            for (i, arrays) in of.model.whole(VOXEL, origin).iter().enumerate() {
                let name = format!("{} on {number} {} {i}", of.name, gun.folder);
                let mesh = crate::render::voxel::node(&name, arrays.upload()?, manager)?;
                mesh.set_shader(&shader.shader);
                mesh.set_active(false);
                camera.add(&mesh);
                parts.push(mesh);
            }
        }
        Ok(Self { parts })
    }

    pub fn show(&self, moment: &Moment, tint: Color, arms: &mut Arms) {
        let held = now(moment);
        arms.swing(held.fists(), held.haft, held.elbows, tint);
        let whole = held.whole(1.0);
        let [x, y, z] = whole.turn.euler();
        for mesh in &self.parts {
            mesh.set_position(vector(whole.by));
            mesh.set_euler(x, y, z);
            mesh.set_tint(tint);
            mesh.set_active(true);
        }
    }

    pub fn hide(&self) {
        self.parts.iter().for_each(|mesh| mesh.set_active(false));
    }

    /// Nothing of it is drawn any more.
    pub fn leave(self, camera: &Camera3D) {
        for mesh in &self.parts {
            camera.remove(mesh);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::arms::{reach, wrists};
    use super::super::motion::Motion;
    use super::*;
    use reach::Side;

    /// A blow in 96 steps of the rules.
    const STEPS: usize = 96;
    /// How far a wrist may be bent, in degrees.
    const BENT: f32 = 28.0;

    fn moment(doing: Option<f32>, raised: f32, lowered: f32) -> Moment {
        Moment {
            aimed: 0.0,
            canted: 0.0,
            aside: 0.0,
            setting: 0,
            aiming: false,
            goggled: 0.0,
            moved: Vec3::ZERO,
            off: [0.0; 2],
            raised,
            lowered,
            crowded: 0.0,
            thrown: 0.0,
            above: 0.0,
            nudged: 0.0,
            doing: doing.map(|part| (Stage::Strike, part)),
            motion: Motion::default(),
            under: false,
        }
    }

    /// A blow, taking it out, and lowering it to sprint, each in as many steps as it is shown in at least.
    fn ways() -> [(&'static str, Vec<Held>); 3] {
        let part = |n: usize| n as f32 / STEPS as f32;
        let all = |of: &dyn Fn(f32) -> Moment| (0..=STEPS).map(|n| now(&of(part(n)))).collect();
        [
            ("blow", all(&|part| moment(Some(part), 1.0, 0.0))),
            ("raised", all(&|part| moment(None, part, 0.0))),
            ("lowered", all(&|part| moment(None, 1.0, part))),
        ]
    }

    #[test]
    fn a_blow_begins_and_ends_where_it_is_held() {
        let [first, last] = [&BLOW[0], &BLOW[BLOW.len() - 1]];
        assert_eq!((first.part, last.part), (0.0, 1.0));
        assert_eq!(first.held, last.held);
        assert!(BLOW.is_sorted_by(|a, b| a.part < b.part));
    }

    #[test]
    fn wrists_stay_straight_all_the_way() {
        let wrists = wrists().unwrap();
        for (name, way) in ways() {
            for (step, held) in way.iter().enumerate() {
                let hands = [(Side::Right, wrists[11]), (Side::Left, wrists[12])];
                for (i, (side, wrist)) in hands.into_iter().enumerate() {
                    let (rather, at) = (held.elbows[i], held.fists()[i]);
                    let turn = reach::around(side, wrist, held.haft, |wrist| {
                        reach::forearm(side, rather, at + wrist)
                    });
                    let bent = reach::bends(side, rather, wrist, at, turn);
                    assert!(bent < BENT, "{name} {step}: {side:?} is bent by {bent}");
                }
            }
        }
    }

    #[test]
    fn nothing_jumps_on_the_way() {
        let wrists = wrists().unwrap();
        for (name, way) in ways() {
            let joints: Vec<Vec<Vec3>> = way
                .iter()
                .map(|held| {
                    let head = held.at + held.haft * 0.5;
                    let hands = [(Side::Right, wrists[11]), (Side::Left, wrists[12])];
                    let arms = hands
                        .into_iter()
                        .enumerate()
                        .flat_map(|(i, (side, wrist))| {
                            let (rather, at) = (held.elbows[i], held.fists()[i]);
                            let turn = reach::around(side, wrist, held.haft, |wrist| {
                                reach::forearm(side, rather, at + wrist)
                            });
                            let wrist = at + turn.turn(wrist);
                            reach::arm(side, rather, wrist).map(|arm| arm.by)
                        });
                    arms.chain([head]).collect()
                })
                .collect();
            for (step, two) in joints.windows(2).enumerate() {
                for (i, (before, after)) in two[0].iter().zip(&two[1]).enumerate() {
                    // The head of it is much faster than any joint.
                    let most = if i == 4 { 0.16 } else { 0.06 };
                    let way = (*after - *before).length();
                    assert!(way < most, "{name} {step}: {i} goes {way}");
                }
            }
        }
    }

    #[test]
    fn it_comes_down_ahead_when_it_lands() {
        let head = |part: f32| {
            let held = Held::during(&BLOW, part);
            held.at + held.haft * 0.5
        };
        let (back, lands, after) = (head(0.34), head(0.5), head(0.6));
        assert!(back.z > 0.0 && back.y > 0.2, "over the shoulder: {back:?}");
        assert!(lands.z < -0.8 && lands.x.abs() < 0.15, "ahead: {lands:?}");
        assert!(after.y < lands.y - 0.1, "and on: {after:?}");
        let held = Held::during(&BLOW, 0.5);
        let [_, up, back] = [0, 1, 2].map(|i| {
            let mut axis = Vec3::ZERO;
            axis[i] = 1.0;
            held.whole(1.0).turn.turn(axis)
        });
        assert!((back + held.haft).length() < 1e-3);
        assert!(up.dot(held.face) > 0.5, "with its face");
    }
}
