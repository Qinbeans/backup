use std::collections::HashMap;

use anyhow::Result;
use backup_sim::stash::Id;
use beam::{Camera3D, Mesh3D, Scene, Vector3};

use super::layout::{Area, TILE};
use crate::config::constants::PICTURE_HEIGHT;
use crate::content::{models, placeholders};
use crate::render::shaders::{PictureLook, PictureShader};
use crate::render::voxel::Fit;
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

/// A layer of models over the tiles, seen from the side.
pub struct Pictures {
    camera: Camera3D,
    _shader: PictureShader,
    nodes: HashMap<Id, Mesh3D>,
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

        let mut nodes = HashMap::new();
        for (id, packed) in locker.stash.things() {
            let kind = &packed.item.kind;
            let Some(folder) = placeholders::looks(kind).model else {
                continue;
            };
            let size = placeholders::size(kind);
            let half = |tiles: u8| (f32::from(tiles) * TILE / 2.0 - EDGE) * pixel;
            let room = [half(size.wide), half(size.high)];
            let side = models::load(folder)?.arrays(room, Fit::Sideways, FINE);
            let mesh = side.facing_sideways().upload()?;
            let key = format!("{folder} from the side");
            let node = Mesh3D::new(&stage.manager, &key, &key, mesh, Vector3::default());
            node.set_shader(&shader.shader);
            node.set_active(false);
            camera.add(&node);
            nodes.insert(id, node);
        }
        scene.add(&camera);
        Ok(Self {
            camera,
            _shader: shader,
            nodes,
            pixel,
        })
    }

    pub fn clear(&self) {
        self.camera.set_active(false);
        for node in self.nodes.values() {
            node.set_active(false);
        }
    }

    /// Show a thing in the middle of an area, in a picture this wide. Returns whether
    /// there is a picture of it.
    pub fn show(&self, id: Id, area: Area, turned: bool, width: f32) -> bool {
        let Some(node) = self.nodes.get(&id) else {
            return false;
        };
        let x = area.x + area.wide / 2.0 - width / 2.0;
        let y = area.y + area.high / 2.0 - PICTURE_HEIGHT as f32 / 2.0;
        node.set_position(Vector3::new(x * self.pixel, -y * self.pixel, -AWAY));
        node.set_euler(0.0, 0.0, if turned { 90.0 } else { 0.0 });
        node.set_active(true);
        self.camera.set_active(true);
        true
    }
}
