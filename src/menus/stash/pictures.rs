use std::collections::HashMap;

use anyhow::Result;
use backup_sim::stash::Id;
use beam::{Camera3D, Manager, Mesh, Mesh3D, Scene, Vector3};

use super::layout::{Area, TILE};
use crate::config::constants::PICTURE_HEIGHT;
use crate::content::kit::Gun;
use crate::content::{models, placeholders};
use crate::render::shaders::{PictureLook, PictureShader};
use crate::render::voxel::{Fit, boxes};
use crate::stage::Stage;
use crate::storage::stash::Locker;

const FIELD_OF_VIEW: f32 = 50.0;
/// They hang this far from the eye, in metres.
const AWAY: f32 = 1.0;
/// Voxels along the longest side. More than there are pixels would only flicker.
const FINE: i32 = 64;
/// Between a picture and the edge of its tiles, in pixels.
const EDGE: f32 = 2.0;
const LOOK: PictureLook = PictureLook {
    noise: 0.0,
    green: 0.12,
    lean: 0.0,
};

/// Pictures that can be added later, as nodes cannot.
const SPARE: usize = 60;

/// A node that shows a thing, or nothing yet. Its mesh is kept under `key`.
struct Picture {
    node: Mesh3D,
    key: String,
}

/// A layer of models over the tiles, seen from the side.
pub struct Pictures {
    camera: Camera3D,
    _shader: PictureShader,
    /// Each with what it shows.
    shown: HashMap<Id, (Picture, Gun)>,
    spare: Vec<Picture>,
    /// The size of a pixel where they hang, in metres.
    pixel: f32,
}

impl Pictures {
    /// Of everything in the stash that has been modelled. `name` is the layer's own.
    pub fn new(name: &str, scene: &Scene, stage: &Stage, locker: &Locker) -> Result<Self> {
        let ahead = Vector3::new(0.0, 0.0, -1.0);
        let camera = Camera3D::new(name, Vector3::default(), ahead);
        camera.set_fovy(FIELD_OF_VIEW);
        camera.set_clear_depth(true);
        let shader = PictureShader::new(LOOK, FIELD_OF_VIEW)?;
        // All of it at once.
        shader.draw_to(PICTURE_HEIGHT as f32);
        let half = (FIELD_OF_VIEW / 2.0).to_radians().tan() * AWAY;
        let pixel = half * 2.0 / PICTURE_HEIGHT as f32;

        let things = locker
            .stash
            .things()
            .filter(|(id, _)| locker.gun(*id).is_some());
        let mut spare = Vec::new();
        for i in 0..things.count() + SPARE {
            let key = format!("{name} {i}, from the side");
            let nothing = boxes::closed(&[([0; 3], [1; 3], [0; 3])], 0.001).upload()?;
            let node = Mesh3D::new(&stage.manager, &key, &key, nothing, Vector3::default());
            node.set_shader(&shader.shader);
            node.set_active(false);
            camera.add(&node);
            spare.push(Picture { node, key });
        }
        scene.add(&camera);
        let mut pictures = Self {
            camera,
            _shader: shader,
            shown: HashMap::new(),
            spare,
            pixel,
        };
        pictures.refresh(locker, &stage.manager)?;
        Ok(pictures)
    }

    /// Make new pictures of what is new, or has something else on it than before.
    pub fn refresh(&mut self, locker: &Locker, manager: &Manager) -> Result<()> {
        let gone: Vec<Id> = self
            .shown
            .iter()
            .filter(|(id, (_, shown))| locker.gun(**id).as_ref() != Some(shown))
            .map(|(id, _)| *id)
            .collect();
        for (picture, _) in gone.iter().filter_map(|id| self.shown.remove(id)) {
            picture.node.set_active(false);
            self.spare.push(picture);
        }
        for (id, packed) in locker.stash.things() {
            if self.shown.contains_key(&id) {
                continue;
            }
            let Some(thing) = locker.gun(id) else {
                continue;
            };
            // Without one it is shown by its name.
            let Some(picture) = self.spare.pop() else {
                break;
            };
            let mesh = side(&thing, &packed.item.kind, self.pixel)?;
            picture.node.set_mesh(manager, &picture.key, mesh)?;
            self.shown.insert(id, (picture, thing));
        }
        Ok(())
    }

    pub fn clear(&self) {
        self.camera.set_active(false);
        for (picture, _) in self.shown.values() {
            picture.node.set_active(false);
        }
    }

    /// Show a thing in the middle of an area, `scale` times as large as on its tiles, in a
    /// picture this wide. Returns whether there is a picture of it.
    pub fn show(&self, id: Id, area: Area, turned: bool, scale: f32, width: f32) -> bool {
        let Some((Picture { node, .. }, _)) = self.shown.get(&id) else {
            return false;
        };
        let x = area.x + area.wide / 2.0 - width / 2.0;
        let y = area.y + area.high / 2.0 - PICTURE_HEIGHT as f32 / 2.0;
        node.set_position(Vector3::new(x * self.pixel, -y * self.pixel, -AWAY));
        node.set_scale(Vector3::new(scale, scale, scale));
        node.set_euler(0.0, 0.0, if turned { 90.0 } else { 0.0 });
        node.set_active(true);
        self.camera.set_active(true);
        true
    }
}

/// A thing with what is on it, as large as fits on its tiles.
fn side(thing: &Gun, kind: &str, pixel: f32) -> Result<Mesh> {
    let size = placeholders::size(kind);
    let half = |tiles: u8| (f32::from(tiles) * TILE / 2.0 - EDGE) * pixel;
    let room = [half(size.wide), half(size.high)];
    let side = models::with_fitted(thing)?.arrays(room, Fit::Sideways, FINE);
    side.facing_sideways().upload()
}
