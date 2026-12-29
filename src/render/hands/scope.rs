//! The glass of a scope or a magnifier: a second and narrower picture of the world, which lies on the
//! gun where its glass is. Everything around it stays as it is.

use std::cell::Cell;
use std::rc::Rc;

use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Color, Manager, Rectangle, Vector2, Vector3, View3D};

use super::dot::Through;
use crate::config::constants::PICTURE_HEIGHT;
use crate::render::level::Sky;
use crate::render::shaders::{Look, WorldShader};
use crate::render::view::{Head, vector};
use crate::render::vision::{Round, Vision};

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

/// How the world is seen: through what, how far, and the colour where there is nothing.
#[derive(Clone, Copy)]
struct Seen {
    vision: Vision,
    look: Look,
    furthest: [u8; 3],
    /// Seconds.
    time: f32,
}

/// The shaders of the world, which are told how it is seen.
struct Shaders {
    world: Rc<WorldShader>,
    sky: Option<Rc<Sky>>,
}

impl Shaders {
    fn tell(&self, seen: Option<Seen>, manager: &Manager) {
        let Some(seen) = seen else { return };
        self.world.apply(&seen.look, manager);
        self.world.see(&seen.vision, seen.time);
        if let Some(sky) = &self.sky {
            sky.see(&seen.vision, seen.time);
        }
        let [r, g, b] = seen.furthest;
        manager.set_background_color(Color::rgb(r, g, b));
    }
}

pub struct Glass {
    view: View3D,
    /// How the world is seen in it, and around it.
    seen: Rc<Cell<[Option<Seen>; 2]>>,
}

impl Glass {
    /// To be added to the scene after the hands.
    pub fn new(world: &Camera3D, shader: &Rc<WorldShader>, sky: Option<Rc<Sky>>) -> Self {
        let ahead = Vector3::new(0.0, 0.0, -1.0);
        let view = View3D::new("glass", Vector3::default(), ahead, PIXELS, PIXELS);
        view.show(world);
        view.set_fine(true);
        view.set_active(false);
        let seen: Rc<Cell<[Option<Seen>; 2]>> = Rc::default();
        let shaders = Rc::new(Shaders {
            world: Rc::clone(shader),
            sky,
        });
        let (told, now) = (Rc::clone(&shaders), Rc::clone(&seen));
        view.on_begin(move |_, manager| {
            told.tell(now.get()[0], manager);
            // Corners snap to its own pixels.
            let pixels = PICTURE_HEIGHT as f32 * RADIUS;
            told.world.picture(pixels, pixels);
        });
        let now = Rc::clone(&seen);
        view.on_end(move |_, manager| shaders.tell(now.get()[1], manager));
        Self { view, seen }
    }

    /// How the world is seen from now on, in the glass and around it: through what, how far, and the
    /// colour where there is nothing.
    pub fn see(&self, both: [(Vision, Look, [u8; 3]); 2], time: f32) {
        let [mut inside, around] = both.map(|(vision, look, furthest)| Seen {
            vision,
            look,
            furthest,
            time,
        });
        // All of the glass is seen through goggles, and not only what is in their round pictures.
        inside.vision.round = Round::one(3.0, [PIXELS as f32; 2]);
        self.seen.set([Some(inside), Some(around)]);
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
