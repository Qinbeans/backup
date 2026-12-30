//! Turning something around with the mouse, moving it aside and getting closer to it: a thing that
//! is inspected, or the player's own figure.

use backup_sim::utils::vec3::Vec3;
use beam::Camera3D;

use super::boxes::Area;
use super::input::Input;
use crate::config::constants::PICTURE_HEIGHT;
use crate::render::shaders::CloseShader;
use crate::render::view::{self, Head};

/// Of the eye, from top to bottom in degrees, before one gets any closer.
const FIELD_OF_VIEW: f32 = 50.0;
/// Half of what a model may be long, and high, in metres. The eye is 1 m from its middle.
pub const ROOM: [f32; 2] = [0.46, 0.22];
/// Degrees for each pixel that the mouse is dragged.
const TURNS: f32 = 1.1;
/// Degrees in a second, until it is taken hold of.
const BY_ITSELF: f32 = 16.0;
const STEEPEST: f32 = 89.0;
/// How much closer a notch of the wheel gets, and how close one can be.
const NOTCH: f32 = 1.2;
const CLOSENESS: (f32, f32) = (0.7, 8.0);
/// How quickly it follows the mouse. More is quicker.
const FOLLOWS: f32 = 20.0;

/// How one looks at it.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Look {
    /// As those of a head, in degrees.
    yaw: f32,
    pitch: f32,
    closeness: f32,
    /// How far the eye is beside its middle, and above it, in metres.
    aside: (f32, f32),
}

impl Look {
    /// What a pixel of the small picture covers where the thing is, in metres.
    fn pixel(&self) -> f32 {
        let half = (FIELD_OF_VIEW / 2.0).to_radians().tan();
        half * 2.0 / PICTURE_HEIGHT as f32 / self.closeness
    }

    /// From so many metres away.
    fn field_of_view(&self, away: f32) -> f32 {
        let half = (FIELD_OF_VIEW / 2.0).to_radians().tan() / self.closeness / away;
        half.atan().to_degrees() * 2.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Turning {
    /// Where it is, on its way to where it `goes`.
    look: Look,
    goes: Look,
    /// Where the pointer took hold of it, or was a frame ago since then.
    held: Option<(f32, f32)>,
    /// Whether it goes round until it is taken hold of.
    by_itself: bool,
    /// How little of its size it can have.
    least: f32,
    /// How far the eye is from it, in metres.
    away: f32,
}

impl Turning {
    /// Seen from there first, in degrees to the side and up.
    pub fn new((yaw, pitch): (f32, f32), by_itself: bool) -> Self {
        let look = Look {
            yaw,
            pitch,
            closeness: 1.0,
            aside: (0.0, 0.0),
        };
        Self {
            look,
            goes: look,
            held: None,
            by_itself,
            least: CLOSENESS.0,
            away: 1.0,
        }
    }

    /// The same at rest and smaller, for where there is less room. It is seen from far away, as
    /// beside the middle of the picture it would be askew.
    pub fn from_afar(from: (f32, f32), closeness: f32) -> Self {
        let mut turning = Self::new(from, false);
        turning.look.closeness = closeness;
        turning.goes.closeness = closeness;
        turning.least = CLOSENESS.0 / 2.0;
        turning.away = 6.0;
        turning
    }

    /// The same as it is seen from another side.
    pub fn seen_from(&self, (yaw, pitch): (f32, f32)) -> Self {
        let look = Look {
            yaw,
            pitch,
            ..self.look
        };
        Self { look, ..*self }
    }

    /// Go so close to what is that far above the middle, in metres, and leave it turned as it is.
    pub fn go_to(&mut self, closeness: f32, above: f32) {
        (self.goes.closeness, self.goes.aside) = (closeness, (0.0, above));
    }

    /// By so many notches of the wheel, as far as one can.
    pub fn get_closer(&mut self, notches: f32) {
        let closer = self.goes.closeness * NOTCH.powf(notches);
        self.goes.closeness = closer.clamp(self.least, CLOSENESS.1);
    }

    /// It is taken hold of with a click in this area, wherever the pointer goes from there.
    /// `closer` are notches of the wheel.
    pub fn update(&mut self, input: &Input, area: Area, closer: f32, delta: f32) {
        let goes = &mut self.goes;
        let begins = (input.click || input.context) && area.holds(input.pointer);
        if let Some(from) = self.held {
            let by = (input.pointer.0 - from.0, input.pointer.1 - from.1);
            if input.shoving {
                let pixel = goes.pixel();
                let [aside, above] = ROOM;
                goes.aside.0 = (goes.aside.0 - by.0 * pixel).clamp(-aside, aside);
                goes.aside.1 = (goes.aside.1 + by.1 * pixel).clamp(-above, above);
            } else if input.holding {
                // The eye goes round it, against the way that it is turned.
                goes.yaw += by.0 * TURNS;
                goes.pitch = (goes.pitch - by.1 * TURNS).clamp(-STEEPEST, STEEPEST);
            }
        }
        self.get_closer(closer);
        let goes = &mut self.goes;
        let is_dragged = input.holding || input.shoving;
        let is_held = is_dragged && (begins || self.held.is_some());
        self.held = is_held.then_some(input.pointer);
        self.by_itself &= !is_held;
        if self.by_itself {
            goes.yaw += BY_ITSELF * delta;
        }
        let part = 1.0 - (-FOLLOWS * delta).exp();
        let near = |from: f32, to: f32| from + (to - from) * part;
        self.look = Look {
            yaw: near(self.look.yaw, goes.yaw),
            pitch: near(self.look.pitch, goes.pitch),
            closeness: near(self.look.closeness, goes.closeness),
            aside: (
                near(self.look.aside.0, goes.aside.0),
                near(self.look.aside.1, goes.aside.1),
            ),
        };
    }

    /// Whether it is held now.
    #[cfg(test)]
    pub fn is_held(&self) -> bool {
        self.held.is_some()
    }

    /// The eye that sees what is around the origin in the middle of this area.
    fn head(&self, area: Area, width: f32) -> Head {
        let look = self.look;
        let middle = (
            area.x + area.wide / 2.0 - width / 2.0,
            area.y + area.high / 2.0 - PICTURE_HEIGHT as f32 / 2.0,
        );
        let pixel = look.pixel();
        // What is beside the middle of the picture would be seen from the side.
        let beside = (middle.0 * pixel / self.away).atan().to_degrees();
        let mut head = Head {
            eye: Vec3::ZERO,
            yaw: look.yaw - beside,
            pitch: look.pitch,
            roll: 0.0,
        };
        head.eye = head.turn(Vec3::new(
            look.aside.0 - middle.0 * pixel,
            look.aside.1 + middle.1 * pixel,
            self.away,
        ));
        head
    }

    /// Where on the picture a point beside the origin is seen, in metres from there.
    pub fn seen_at(&self, point: Vec3, area: Area, width: f32) -> (f32, f32) {
        let head = self.head(area, width);
        let from = point - head.eye;
        let along = |side: Vec3| {
            let side = head.turn(side);
            from.x * side.x + from.y * side.y + from.z * side.z
        };
        let away = -along(Vec3::new(0.0, 0.0, 1.0)) / self.away * self.look.pixel();
        let x = along(Vec3::new(1.0, 0.0, 0.0)) / away;
        let y = along(Vec3::new(0.0, 1.0, 0.0)) / away;
        (width / 2.0 + x, PICTURE_HEIGHT as f32 / 2.0 - y)
    }

    /// The line from the eye through a point of the picture: where it begins, in metres from the
    /// origin, and which way it goes.
    pub fn line_at(&self, (x, y): (f32, f32), area: Area, width: f32) -> (Vec3, Vec3) {
        let head = self.head(area, width);
        let pixel = self.look.pixel() / self.away;
        let beside = (x - width / 2.0) * pixel;
        let above = (PICTURE_HEIGHT as f32 / 2.0 - y) * pixel;
        (head.eye, head.turn(Vec3::new(beside, above, -1.0)))
    }

    /// Have a camera see what is around the origin like this, in the middle of an area of a picture
    /// this wide and nowhere else.
    pub fn aim(&self, camera: &Camera3D, shader: &CloseShader, area: Area, width: f32) {
        let head = self.head(area, width);
        view::aim(camera, head);
        camera.set_fovy(self.look.field_of_view(self.away));
        shader.within(area.x, area.y, area.x + area.wide, area.y + area.high);
        shader.light_from(head.turn(Vec3::new(-0.5, 0.7, 0.8)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AREA: Area = Area {
        x: 100.0,
        y: 100.0,
        wide: 100.0,
        high: 100.0,
    };
    const FIRST: (f32, f32) = (-112.0, -14.0);

    fn middle() -> Input {
        Input {
            pointer: (160.0, 120.0),
            width: 320.0,
            ..Input::default()
        }
    }

    /// Long enough for it to get to where it goes.
    fn settle(turning: &mut Turning, input: &Input, closer: f32) {
        turning.update(input, AREA, closer, 2.0);
    }

    #[test]
    fn it_turns_by_itself_until_it_is_taken_hold_of() {
        let mut turning = Turning::new(FIRST, true);
        settle(&mut turning, &middle(), 0.0);
        assert!(turning.look.yaw > FIRST.0 + BY_ITSELF);
        let mut input = middle();
        (input.click, input.holding) = (true, true);
        settle(&mut turning, &input, 0.0);
        let before = turning.goes;
        input.click = false;
        input.pointer = (170.0, 220.0);
        settle(&mut turning, &input, 0.0);
        assert!((turning.goes.yaw - before.yaw - 10.0 * TURNS).abs() < 1e-3);
        assert_eq!(turning.goes.pitch, -STEEPEST, "no further than from above");
        settle(&mut turning, &middle(), 0.0);
        let goes = turning.goes;
        settle(&mut turning, &middle(), 0.0);
        assert_eq!(turning.goes, goes, "it stays as it was let go of");
    }

    #[test]
    fn it_is_moved_as_far_as_the_pointer_and_never_out_of_sight() {
        let mut turning = Turning::new(FIRST, true);
        for _ in 0..3 {
            settle(&mut turning, &middle(), 1.0);
        }
        assert!((turning.goes.closeness - NOTCH.powi(3)).abs() < 1e-3);
        let mut input = Input {
            shoving: true,
            context: true,
            ..middle()
        };
        settle(&mut turning, &input, 0.0);
        let yaw = turning.goes.yaw;
        input.context = false;
        input.pointer = (150.0, 120.0);
        settle(&mut turning, &input, 0.0);
        let moved = turning.goes.aside.0 / turning.goes.pixel();
        assert!((moved - 10.0).abs() < 1e-3, "{moved}");
        assert_eq!(turning.goes.yaw, yaw);
        input.pointer = (-9000.0, 9000.0);
        settle(&mut turning, &input, 0.0);
        assert_eq!(turning.goes.aside, (ROOM[0], ROOM[1]));
        for wheel in [90.0, -90.0] {
            settle(&mut turning, &middle(), wheel);
            let goes = turning.goes.closeness;
            assert!(goes == CLOSENESS.0 || goes == CLOSENESS.1);
        }
    }

    #[test]
    fn only_a_click_on_it_takes_hold_of_it() {
        let mut turning = Turning::new(FIRST, false);
        let first = turning.goes;
        let mut input = middle();
        (input.click, input.holding, input.pointer) = (true, true, (20.0, 120.0));
        for x in [20.0, 150.0, 190.0] {
            input.pointer.0 = x;
            settle(&mut turning, &input, 0.0);
            input.click = false;
            assert!(!turning.is_held());
        }
        assert_eq!(turning.goes, first, "it does not turn by itself either");
    }
}
