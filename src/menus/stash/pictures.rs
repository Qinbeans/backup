use std::collections::HashMap;

use anyhow::Result;
use backup_sim::stash::Id;
use beam::{Camera3D, Manager, Mesh, Mesh3D, Scene, Vector3};

use super::layout::{Area, TILE};
use crate::config::constants::PICTURE_HEIGHT;
use crate::content::kit::Gun;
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
    name: String,
    camera: Camera3D,
    _shader: PictureShader,
    /// Each with what it shows.
    nodes: HashMap<Id, (Mesh3D, Gun)>,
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
            let Some(thing) = locker.gun(id) else {
                continue;
            };
            let key = key(name, id);
            let mesh = side(&thing, &packed.item.kind, pixel)?;
            let node = Mesh3D::new(&stage.manager, &key, &key, mesh, Vector3::default());
            node.set_shader(&shader.shader);
            node.set_active(false);
            camera.add(&node);
            nodes.insert(id, (node, thing));
        }
        scene.add(&camera);
        Ok(Self {
            name: name.into(),
            camera,
            _shader: shader,
            nodes,
            pixel,
        })
    }

    /// Make new pictures of what has something else on it than before.
    pub fn refresh(&mut self, locker: &Locker, manager: &Manager) -> Result<()> {
        for (id, (node, shown)) in &mut self.nodes {
            let (Some(thing), Some(packed)) = (locker.gun(*id), locker.stash.get(*id)) else {
                continue;
            };
            if thing != *shown {
                let mesh = side(&thing, &packed.item.kind, self.pixel)?;
                node.set_mesh(manager, &key(&self.name, *id), mesh)?;
                *shown = thing;
            }
        }
        Ok(())
    }

    pub fn clear(&self) {
        self.camera.set_active(false);
        for (node, _) in self.nodes.values() {
            node.set_active(false);
        }
    }

    /// Show a thing in the middle of an area, `scale` times as large as on its tiles, in a
    /// picture this wide. Returns whether there is a picture of it.
    pub fn show(&self, id: Id, area: Area, turned: bool, scale: f32, width: f32) -> bool {
        let Some((node, _)) = self.nodes.get(&id) else {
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

fn key(layer: &str, id: Id) -> String {
    format!("{id} among {layer}, from the side")
}

/// A thing with what is on it, as large as fits on its tiles.
fn side(thing: &Gun, kind: &str, pixel: f32) -> Result<Mesh> {
    let size = placeholders::size(kind);
    let half = |tiles: u8| (f32::from(tiles) * TILE / 2.0 - EDGE) * pixel;
    let room = [half(size.wide), half(size.high)];
    let side = models::with_fitted(thing)?.arrays(room, Fit::Sideways, FINE);
    side.facing_sideways().upload()
}
