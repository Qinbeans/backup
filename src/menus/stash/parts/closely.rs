//! The gun in the window of its parts seen closely: what smart placement on the gunbench needs of it.

use backup_sim::stash::Stash;
use backup_sim::utils::vec3::Vec3;

use super::marks::marks;
use super::rails::Rails;
use super::{NEAR, Parts, closeness};
use crate::menus::boxes::Area;
use crate::menus::input::Input;
use crate::menus::turning::Turning;
use crate::storage::stash::Locker;

/// How high what is below the gun is then: two lines and the buttons.
pub const FOOT: f32 = 36.0;
/// How much closer one is at least then, and at most at first.
const CLOSER: (f32, f32) = (1.5, 5.0);
/// Between the ends of what is looked at and the edges, in pixels.
const MARGIN: f32 = 14.0;

impl Parts {
    /// Have nearly all of the window for the gun, without any list, or go back.
    pub fn look_closely(&mut self, is_closely: bool) {
        self.choose(None);
        self.is_closely = is_closely;
        (self.known, self.pressed, self.asks) = (None, None, None);
    }

    pub fn is_closely(&self) -> bool {
        self.is_closely
    }

    fn rest(&self) -> f32 {
        closeness(self.shape, self.width)
    }

    /// How many times as large the gun goes to be seen as at first.
    pub fn nearer(&self) -> f32 {
        self.turning.goes().0 / self.rest()
    }

    /// The wheel, with the pointer on the gun. On the gunbench it goes to what is pointed at.
    pub(super) fn zoom(&mut self, input: &Input, wheel: f32) {
        if wheel == 0.0 {
            return;
        }
        if !self.shape.is_bench {
            return self.turning.get_closer(wheel);
        }
        let (room, (x, y)) = (self.room(), input.pointer);
        let middle = (room.x + room.wide / 2.0, room.y + room.high / 2.0);
        let (beside, rest) = ((x - middle.0, y - middle.1), self.rest());
        self.turning.get_closer_at(wheel, beside, rest);
    }

    /// Only turn, move and get closer to the gun. `is_busy` is whether the mouse holds something else.
    pub fn turn(&mut self, input: &Input, is_busy: bool, delta: f32) {
        self.is_as_wide_as(input.width);
        let room = self.room();
        if room.holds(input.pointer) {
            self.zoom(input, input.wheel);
        }
        let nothing = Input {
            pointer: input.pointer,
            width: input.width,
            ..Input::default()
        };
        let input = if is_busy { &nothing } else { input };
        self.turning.update(input, room, 0.0, delta);
    }

    /// Look at what is between two points from this side.
    pub fn face(&mut self, from: (f32, f32), ends: [Vec3; 2]) {
        let [one, other] = ends;
        let room = self.room();
        let (rest, pixels) = (self.rest(), room.wide - 2.0 * MARGIN);
        let middle = (one + other) * 0.5;
        let between = (rest * CLOSER.0, rest * CLOSER.1);
        let long = (one - other).length();
        self.turning.face(from, middle, (long, pixels), between);
    }

    /// Look at all of the gun again, as at first.
    pub fn look_from_afar(&mut self) {
        let first = Turning::from_afar(self.first, self.rest());
        self.turning.go_back(&first);
    }

    /// Mark what is for a rail on it, from the next look on.
    pub fn mark_on(&mut self, locker: &Locker, rails: &Rails) {
        let is_known = |known: &(Option<u8>, bool, Stash)| known.2 == locker.stash;
        if !self.known.as_ref().is_some_and(is_known) {
            self.marks_on = marks(locker, self.gun, rails, self.apart());
        }
    }

    /// Where the mark of a place is seen.
    #[cfg(test)]
    pub fn marked_at(&self, at: u8) -> Option<(f32, f32)> {
        let mut marks = self.marks().into_iter();
        marks.find(|mark| mark.0 == at).map(|(_, seen)| seen)
    }

    /// How far apart marks have to be to be told apart as the gun is seen first, in metres.
    pub fn apart(&self) -> f32 {
        let first = Turning::from_afar(self.first, self.rest());
        let by = (NEAR * 1.1, 0.0);
        first.moved(by, self.room(), self.width).length()
    }

    /// From which side it will be seen, in degrees.
    pub fn yaw(&self) -> f32 {
        self.turning.goes().1
    }

    /// Where a point of the gun is seen, in metres from its middle.
    pub fn seen_at(&self, point: Vec3) -> (f32, f32) {
        self.turning.seen_at(point, self.room(), self.width)
    }

    /// As far as so many pixels to the right and down, in metres.
    pub fn moved(&self, by: (f32, f32)) -> Vec3 {
        self.turning.moved(by, self.room(), self.width)
    }

    /// Where the eye is, in metres from the middle of the gun.
    pub fn eye(&self) -> Vec3 {
        self.turning.eye(self.room(), self.width)
    }

    /// The place of the part that is seen at a point.
    pub fn part_under(&self, point: (f32, f32)) -> Option<u8> {
        self.room().holds(point).then(|| self.part_at(point))?
    }

    /// What is below the gun then.
    pub fn foot(&self) -> Area {
        let (room, all) = (self.room(), self.middle());
        let y = room.y + room.high;
        Area {
            y,
            high: all.y + all.high - y,
            ..room
        }
    }

    /// Have a camera see what is beside the gun as the gun is seen.
    pub fn aim(&self, camera: &beam::Camera3D, shader: &crate::render::shaders::CloseShader) {
        self.turning.aim(camera, shader, self.room(), self.width);
    }
}
