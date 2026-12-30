//! Rectangles of a panel as one mesh, so that hundreds of small letters are drawn at once. It is
//! only made anew when something else stands there.

use anyhow::Result;
use beam::{Camera3D, Color, Manager, Mesh3D, Scene, Vector3};

use crate::config::constants::PICTURE_HEIGHT;
use crate::menus::boxes::{Area, Fill};
use crate::render::shaders::flat;
use crate::render::voxel::{MeshArrays, boxes};
use crate::stage::Stage;

/// What is drawn, later ones over earlier ones.
#[derive(Default, PartialEq)]
pub struct Sketch(Vec<(Area, Color)>);

impl Fill for Sketch {
    fn fill(&mut self, area: Area, color: Color) {
        self.0.push((area, color));
    }
}

impl Sketch {
    /// How far down it goes.
    #[cfg(test)]
    pub fn ends(&self) -> (f32, f32) {
        let ends = self.0.iter().map(|(a, _)| (a.x + a.wide, a.y + a.high));
        ends.fold((0.0, 0.0), |a: (f32, f32), b| (a.0.max(b.0), a.1.max(b.1)))
    }

    /// Where its corners are on a picture this wide, from -1 to 1.
    fn arrays(&self, width: f32) -> MeshArrays {
        let mut arrays = MeshArrays::default();
        for (area, color) in &self.0 {
            if arrays.is_full() {
                break;
            }
            let across = |x: f32| x / width * 2.0 - 1.0;
            let up = |y: f32| 1.0 - y / PICTURE_HEIGHT as f32 * 2.0;
            let (left, right) = (across(area.x), across(area.x + area.wide));
            let (top, bottom) = (up(area.y), up(area.y + area.high));
            let at = [[left, bottom], [right, bottom], [right, top], [left, top]];
            let at = at.map(|[x, y]| [x, y, 0.0]);
            arrays.square(at, [[0.0; 2]; 4], [[color.r, color.g, color.b]; 4]);
        }
        arrays
    }
}

pub struct Canvas {
    camera: Camera3D,
    node: Mesh3D,
    key: String,
    manager: Manager,
}

impl Canvas {
    /// `name` tells it from others.
    pub fn new(name: &str, scene: &Scene, stage: &Stage) -> Result<Self> {
        let ahead = Vector3::new(0.0, 0.0, -1.0);
        let camera = Camera3D::new(name, Vector3::default(), ahead);
        camera.set_clear_depth(true);
        camera.set_active(false);
        let key = format!("{name}, flat");
        let nothing = boxes::closed(&[([0; 3], [1; 3], [0; 3])], 0.001).upload()?;
        // In front of the camera, or it would be left out as something that is not seen.
        let node = Mesh3D::new(&stage.manager, &key, &key, nothing, ahead);
        node.set_shader(&flat()?);
        camera.add(&node);
        scene.add(&camera);
        Ok(Self {
            camera,
            node,
            key,
            manager: stage.manager.clone(),
        })
    }

    pub fn put(&self, sketch: &Sketch, width: f32) -> Result<()> {
        let mesh = sketch.arrays(width).upload()?;
        self.node.set_mesh(&self.manager, &self.key, mesh)?;
        Ok(())
    }

    pub fn show(&self, is_there: bool) {
        self.camera.set_active(is_there);
    }
}
