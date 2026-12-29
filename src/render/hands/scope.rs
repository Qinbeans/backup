//! The glass of a scope or a magnifier: a second and narrower picture of the world, which lies on the
//! gun where its glass is. Everything around it stays as it is.

use std::rc::Rc;

use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Rectangle, Vector2, Vector3, View3D};

use super::dot::Through;
use crate::config::constants::PICTURE_HEIGHT;
use crate::render::shaders::WorldShader;
use crate::render::view::{Head, vector};

/// How large the glass looks when it is wholly at the eye, in halves of the picture's height.
pub const RADIUS: f32 = 0.66;
/// Pixels of the second picture, about as many as the glass has in the finer picture.
const PIXELS: i32 = 320;
/// How much of it is darkened from its rim, once the eye is there.
const RIM: f32 = 0.12;

/// Where the glass is on the screen, in halves of the picture's height from its middle.
#[derive(Clone, Copy, Debug)]
pub struct Lens {
    pub middle: [f32; 2],
    pub radius: f32,
    /// What the gun points at, on the screen and seen from the eye.
    pub at: [f32; 2],
    pub ahead: Vec3,
}

pub struct Glass {
    view: View3D,
}

impl Glass {
    /// To be added to the scene after the hands.
    pub fn new(world: &Camera3D, shader: &Rc<WorldShader>) -> Self {
        let ahead = Vector3::new(0.0, 0.0, -1.0);
        let view = View3D::new("glass", Vector3::default(), ahead, PIXELS, PIXELS);
        view.show(world);
        view.set_fine(true);
        view.set_active(false);
        let of_glass = Rc::clone(shader);
        view.on_begin(move |_, _| {
            let pixels = PICTURE_HEIGHT as f32 * RADIUS;
            of_glass.picture(pixels, pixels);
        });
        let of_all = Rc::clone(shader);
        view.on_end(move |_, manager| {
            let [wide, high] = [manager.get_screen_width(), manager.get_screen_height()];
            of_all.picture(wide as f32, high as f32);
        });
        Self { view }
    }

    pub fn node(&self) -> &View3D {
        &self.view
    }

    /// `half` is half of the height of the world's picture a metre away, and `wide` how many pixels wide
    /// the picture is.
    pub fn show(&self, lens: Option<Lens>, through: Through, head: Head, half: f32, wide: f32) {
        let lens = lens.filter(|_| through.scoped > 0.01);
        self.view.set_active(lens.is_some());
        let Some(lens) = lens else {
            return;
        };
        let to = head.eye + head.turn(lens.ahead);
        self.view.set_position(vector(head.eye));
        self.view.set_target(vector(to));
        self.view
            .set_up(vector(head.turn(Vec3::new(0.0, 1.0, 0.0))));
        let narrow = (lens.radius * half / through.zoomed()).atan();
        self.view.set_fovy(narrow.to_degrees() * 2.0);
        let size = PICTURE_HEIGHT as f32 / 2.0;
        let [x, y] = lens.middle;
        let radius = lens.radius * size;
        let area = Rectangle::new(
            wide / 2.0 + x * size - radius,
            size - y * size - radius,
            radius * 2.0,
            radius * 2.0,
        );
        self.view.set_area(area, 1.0);
        // It is dark until the eye is there.
        self.view
            .set_rim(RIM + (1.0 - RIM) * (1.0 - through.scoped));
        let [right, up] = [0, 1].map(|i| (lens.at[i] - lens.middle[i]) / (lens.radius * 2.0));
        self.view.set_shift(Vector2::new(right, up));
    }
}
