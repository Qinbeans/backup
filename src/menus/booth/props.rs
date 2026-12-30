//! What stands in the booth.

use anyhow::{Context, Result};
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Color, Mesh3D};

use crate::render::level::{Lights, to_color};
use crate::render::textures;
use crate::render::view::vector;
use crate::render::voxel::boxes::{self, Part, Shade};
use crate::stage::Stage;

const TEXTURE: &str = "gunmetal";
/// The edge of a voxel, in metres.
const VOXEL: f32 = 0.025;

const DARK: Shade = [40, 42, 44];
const STEEL: Shade = [104, 112, 106];
const PALE: Shade = [160, 158, 140];
const RED: Shade = [170, 44, 30];
const ORANGE: Shade = [214, 130, 40];
const WOOD: Shade = [124, 90, 56];
const PAPER: Shade = [220, 214, 188];
const GLOW: Shade = [255, 255, 255];
const LIT: Shade = [255, 196, 84];

const DESK: &[Part] = &[
    ([-60, 28, 0], [60, 31, 26], STEEL),
    ([-58, 0, 2], [-54, 28, 24], DARK),
    ([54, 0, 2], [58, 28, 24], DARK),
    ([20, 0, 2], [44, 28, 24], STEEL),
    ([22, 16, 24], [42, 26, 25], DARK),
    ([22, 4, 24], [42, 14, 25], DARK),
    // A keyboard, buttons, a mug and papers.
    ([-14, 31, 14], [8, 32, 22], DARK),
    ([-12, 32, 15], [6, 33, 21], PALE),
    ([22, 31, 6], [50, 33, 20], DARK),
    ([25, 33, 9], [28, 34, 12], RED),
    ([31, 33, 9], [34, 34, 12], ORANGE),
    ([37, 33, 9], [40, 34, 12], PALE),
    ([44, 33, 8], [46, 39, 10], RED),
    ([-26, 31, 16], [-22, 36, 20], PAPER),
    ([-50, 31, 8], [-36, 32, 22], PAPER),
];
/// Around the glass, which is a model of its own because it shines.
const MONITOR: &[Part] = &[
    ([-13, 0, -14], [13, 20, 0], PALE),
    ([-13, 0, 0], [13, 2, 2], PALE),
    ([-13, 18, 0], [13, 20, 2], PALE),
    ([-13, 0, 0], [-11, 20, 2], PALE),
    ([11, 0, 0], [13, 20, 2], PALE),
    ([8, 0, 2], [10, 1, 3], RED),
];
const GLASS: &[Part] = &[([-11, 2, 0], [11, 18, 1], [36, 60, 44])];
/// Just in front of the glass.
const GLASS_WORDS: &[Part] = &[
    ([-8, 14, 0], [2, 15, 1], GLOW),
    ([-8, 11, 0], [6, 12, 1], GLOW),
    ([-8, 8, 0], [-1, 9, 1], GLOW),
    ([-8, 5, 0], [-6, 6, 1], GLOW),
];
/// On the left wall: x is along the wall, and it is turned to face the room.
const FUSE_BOX: &[Part] = &[
    ([-14, 0, 0], [14, 36, 5], STEEL),
    ([-12, 2, 5], [12, 34, 6], DARK),
    ([-9, 24, 6], [-5, 30, 9], RED),
    ([-2, 22, 6], [2, 28, 9], PALE),
    ([5, 24, 6], [9, 30, 9], PALE),
    ([-9, 11, 6], [-5, 17, 9], PALE),
    ([-2, 13, 6], [2, 19, 9], ORANGE),
    ([5, 11, 6], [9, 17, 9], PALE),
    ([-10, 4, 6], [10, 7, 7], PAPER),
    ([-3, 36, 1], [-1, 56, 3], DARK),
    ([3, 36, 1], [5, 56, 3], DARK),
];
const LOCKERS: &[Part] = &[
    ([-36, 0, 0], [36, 76, 18], STEEL),
    ([-13, 0, 18], [-11, 76, 19], DARK),
    ([11, 0, 18], [13, 76, 19], DARK),
    ([-30, 62, 18], [-18, 64, 19], DARK),
    ([-30, 66, 18], [-18, 68, 19], DARK),
    ([-6, 62, 18], [6, 64, 19], DARK),
    ([-6, 66, 18], [6, 68, 19], DARK),
    ([18, 62, 18], [30, 64, 19], DARK),
    ([18, 66, 18], [30, 68, 19], DARK),
    ([-17, 36, 18], [-15, 42, 20], PALE),
    ([7, 36, 18], [9, 42, 20], PALE),
    ([31, 36, 18], [33, 42, 20], PALE),
    ([-4, 46, 18], [4, 56, 19], PAPER),
    ([18, 40, 18], [27, 44, 19], ORANGE),
];
const WORKBENCH: &[Part] = &[
    ([-40, 30, 0], [40, 34, 26], WOOD),
    ([-38, 0, 2], [-34, 30, 24], DARK),
    ([34, 0, 2], [38, 30, 24], DARK),
    ([-36, 8, 2], [36, 10, 24], WOOD),
    ([-20, 10, 6], [0, 22, 20], ORANGE),
    // A vice, a wrench, and a board with tools.
    ([22, 34, 12], [32, 42, 24], STEEL),
    ([25, 38, 24], [29, 40, 30], DARK),
    ([-22, 34, 14], [-4, 35, 17], PALE),
    ([-6, 34, 12], [-2, 35, 19], PALE),
    ([-36, 46, 0], [36, 74, 1], WOOD),
    ([-28, 52, 1], [-25, 70, 3], STEEL),
    ([-31, 66, 1], [-22, 71, 3], STEEL),
    ([-12, 52, 1], [-10, 70, 2], RED),
    ([-4, 52, 1], [-2, 70, 2], PALE),
    ([10, 54, 1], [26, 68, 2], PAPER),
];
/// On the desk beside the monitor, once it is made: with its battery, and the antenna on top.
const RADIO: &[Part] = &[
    ([22, 31, 0], [46, 45, 6], STEEL),
    ([23, 32, 6], [45, 44, 7], DARK),
    // The dial, the knobs, and the grille of its speaker.
    ([34, 38, 7], [44, 43, 8], LIT),
    ([38, 38, 8], [39, 43, 9], RED),
    ([35, 33, 7], [38, 36, 9], PALE),
    ([40, 33, 7], [43, 36, 9], PALE),
    ([24, 33, 7], [32, 34, 8], PALE),
    ([24, 35, 7], [32, 36, 8], PALE),
    ([24, 37, 7], [32, 38, 8], PALE),
    ([24, 39, 7], [32, 40, 8], PALE),
    ([24, 41, 7], [32, 42, 8], PALE),
    // The antenna is on a pole, with its bars upright.
    ([33, 45, 2], [35, 56, 4], STEEL),
    ([18, 56, 3], [50, 58, 5], PAPER),
    ([18, 47, 3], [20, 67, 5], PAPER),
    ([24, 48, 3], [26, 66, 5], ORANGE),
    ([29, 48, 3], [31, 66, 5], ORANGE),
    ([26, 48, 3], [29, 50, 5], ORANGE),
    ([26, 64, 3], [29, 66, 5], ORANGE),
    ([37, 50, 3], [39, 64, 5], PAPER),
    ([43, 51, 3], [45, 63, 5], PAPER),
    ([48, 52, 3], [50, 62, 5], PAPER),
    // The battery, and its two wires.
    ([49, 31, 0], [59, 38, 6], DARK),
    ([50, 38, 2], [52, 40, 4], RED),
    ([56, 38, 2], [58, 40, 4], PALE),
    ([46, 34, 2], [49, 35, 3], RED),
    ([46, 32, 2], [49, 33, 3], PAPER),
];

/// Name, model, where its middle stands, and how far it is turned.
const PROPS: [(&str, &[Part], Vec3, f32); 8] = [
    ("desk", DESK, Vec3::new(5.0, 3.0, 8.0), 0.0),
    ("fuse box", FUSE_BOX, Vec3::new(2.5, 3.95, 10.3), 90.0),
    ("lockers", LOCKERS, Vec3::new(5.6, 3.0, 12.0), 180.0),
    ("workbench", WORKBENCH, Vec3::new(7.5, 3.0, 10.3), -90.0),
    ("radio", RADIO, Vec3::new(5.0, 3.0, 8.0), 0.0),
    ("monitor", MONITOR, Vec3::new(4.9, 3.78, 8.36), 0.0),
    ("glass", GLASS, Vec3::new(4.9, 3.78, 8.36), 0.0),
    ("glass words", GLASS_WORDS, Vec3::new(4.9, 3.78, 8.363), 0.0),
];

/// What changes of all that stands there.
pub struct Changing {
    /// The glass of the monitor, and what is on it.
    pub glass: Mesh3D,
    pub words: Mesh3D,
    pub radio: Mesh3D,
}

/// Put everything in its place.
pub fn add(camera: &Camera3D, lights: &Lights, stage: &Stage) -> Result<Changing> {
    let manager = &stage.manager;
    textures::load(manager, TEXTURE)?;
    let mut nodes = Vec::new();
    for (name, parts, position, turned) in PROPS {
        let mesh = boxes::arrays(parts, VOXEL).upload()?;
        let node = Mesh3D::new(manager, name, name, mesh, vector(position));
        node.set_texture(manager, TEXTURE)?;
        node.set_shader(&stage.shader.shader);
        node.set_euler(0.0, turned, 0.0);
        let light = lights.at(position + Vec3::new(0.0, 1.0, 0.0), Vec3::ZERO);
        let [r, g, b] = light.map(|channel| to_color(channel * 2.2));
        node.set_tint(Color::rgb(r, g, b));
        camera.add(&node);
        nodes.push(node);
    }
    let take = |name: &str| {
        let at = PROPS.iter().position(|(other, ..)| *other == name);
        let node = at.and_then(|at| nodes.get(at).cloned());
        node.with_context(|| format!("there is no {name} in the booth"))
    };
    Ok(Changing {
        glass: take("glass")?,
        words: take("glass words")?,
        radio: take("radio")?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_prop_fits_in_a_mesh() {
        for (name, parts, ..) in PROPS {
            // It panics if not.
            assert!(!boxes::arrays(parts, VOXEL).indices.is_empty(), "{name}");
        }
    }
}
