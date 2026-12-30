//! The control booth above the pump hall. Each screen has its place in it, and the camera
//! moves from one to the next.

mod map;
mod props;
mod room;

use std::cell::Cell;
use std::rc::Rc;

use anyhow::Result;
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Color, Mesh3D, Vector3};

use super::screens::Screen;
use crate::content::pack::Air;
use crate::render::level::{self, Lights};
use crate::render::view::{self, Head};
use crate::stage::Stage;

pub const FIELD_OF_VIEW: f32 = 55.0;
/// Where the eye is before the computer: so near that its glass is 212 pixels high.
pub const COMPUTER: Vec3 = Vec3::new(4.9, 4.03, 8.797);
/// How fast the camera gets where it is going: the share of the way left after a second.
const LEFT_AFTER_A_SECOND: f32 = 0.02;
/// To the computer it hurries, because its text waits for that, and to the map, whose names
/// are there at once.
const LEFT_TO_COMPUTER: f32 = 0.0002;

/// Where the camera is, and where it looks, in degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Place {
    eye: Vec3,
    yaw: f32,
    pitch: f32,
    /// How much it moves with breathing. Words would not stay on the glass.
    sway: f32,
}

/// The place a screen is seen from. Words are on the left, so what matters is on the right.
fn place(screen: Screen) -> Place {
    let (x, y, z, yaw, pitch) = match screen {
        Screen::Title => (4.75, 4.35, 9.7, -12.0, -6.0),
        Screen::Main
        | Screen::Paused
        | Screen::RangePaused
        | Screen::RangeRounds
        | Screen::RangeGuns
        | Screen::GiveUp
        | Screen::Died
        | Screen::Escaped => (5.0, 4.75, 11.3, -4.0, -9.0),
        Screen::Play => (5.0, 4.8, 9.4, 3.0, -14.0),
        Screen::Maps(_) => (map::BEFORE.x, map::BEFORE.y, map::BEFORE.z, 180.0, 0.0),
        Screen::Lounge(..) | Screen::Loading(..) => (4.3, 4.6, 9.3, 152.0, -6.0),
        Screen::Stash => (5.4, 4.5, 10.2, 178.0, -6.0),
        Screen::Settings | Screen::Interface | Screen::Sound | Screen::Keys | Screen::Binds(_) => {
            (4.6, 4.55, 9.9, -108.0, -3.0)
        }
        Screen::Terminal(_)
        | Screen::Buy(_)
        | Screen::Sell(_)
        | Screen::Market(_)
        | Screen::Records
        | Screen::Looks(_) => (COMPUTER.x, COMPUTER.y, COMPUTER.z, 0.0, 0.0),
        Screen::Workshop
        | Screen::RangeLoading
        | Screen::Workbench
        | Screen::Gunbench
        | Screen::Wip(_)
        | Screen::Apart(_) => (5.2, 4.6, 10.4, 68.0, -12.0),
    };
    Place {
        eye: Vec3::new(x, y, z),
        yaw,
        pitch,
        sway: match screen {
            // Dots and names would not stay on it.
            Screen::Maps(_) => 0.0,
            screen if screen.in_terminal() => 0.0,
            _ => 1.0,
        },
    }
}

#[derive(Clone)]
pub struct Booth {
    camera: Camera3D,
    screen_glow: Mesh3D,
    /// What is on the monitor when it is seen from afar.
    screen_words: Mesh3D,
    /// On the desk, once somebody has made it.
    radio: Mesh3D,
    /// The picture of the region on the wall.
    map: Mesh3D,
    place: Rc<Cell<Place>>,
}

impl Booth {
    pub fn new(stage: &Stage) -> Result<Self> {
        let room = room::room();
        let lights = Lights::of(&room, &Air::default());
        let camera = Camera3D::new("booth", Vector3::default(), Vector3::default());
        camera.set_fovy(FIELD_OF_VIEW);
        level::show(
            "booth",
            &room,
            &lights,
            &camera,
            &stage.shader,
            &stage.manager,
        )?;
        let props = props::add(&camera, &lights, stage)?;
        props.radio.set_active(false);
        let map = map::add(&camera, stage)?;
        Ok(Self {
            camera,
            screen_glow: props.glass,
            screen_words: props.words,
            radio: props.radio,
            map,
            place: Rc::new(Cell::new(place(Screen::Title))),
        })
    }

    pub fn camera(&self) -> &Camera3D {
        &self.camera
    }

    /// Be there at once.
    pub fn look_from(&self, screen: Screen) {
        self.place.set(place(screen));
    }

    /// Whether the radio is on the desk.
    pub fn stand_radio(&self, is_made: bool) {
        self.radio.set_active(is_made);
    }

    pub fn update(&self, screen: Screen, time: f32, delta: f32) {
        let (from, to) = (self.place.get(), place(screen));
        let left = match screen.in_terminal() {
            true => LEFT_TO_COMPUTER,
            false if matches!(screen, Screen::Maps(_)) => LEFT_TO_COMPUTER,
            false => LEFT_AFTER_A_SECOND,
        };
        let part = 1.0 - left.powf(delta.min(1.0));
        // The shorter way round.
        let turn = (to.yaw - from.yaw + 180.0).rem_euclid(360.0) - 180.0;
        let now = Place {
            eye: from.eye.lerp(to.eye, part),
            yaw: from.yaw + turn * part,
            pitch: from.pitch + (to.pitch - from.pitch) * part,
            sway: from.sway + (to.sway - from.sway) * part,
        };
        self.place.set(now);
        // Somebody is breathing here.
        let breath = (time * 0.9).sin() * now.sway;
        let eye = now.eye + Vec3::new(0.0, breath * 0.008, 0.0);
        let head = Head {
            eye,
            yaw: now.yaw,
            pitch: now.pitch + breath * 0.15,
            roll: 0.0,
        };
        view::aim(&self.camera, head);

        map::light(&self.map, now.eye);
        let glow = flicker(time);
        for part in [&self.screen_glow, &self.screen_words] {
            part.set_tint(Color::rgb(glow / 2, glow, glow / 3 * 2));
        }
        self.screen_words.set_active(!screen.in_terminal());
    }
}

/// How bright the old monitor is: humming, with a stumble now and then.
fn flicker(time: f32) -> u8 {
    let hum = (time * 47.0).sin() * 6.0;
    let stumbles = (time * 1.3).sin() * (time * 3.1).sin() > 0.86;
    let stumble = if stumbles && (time * 19.0).fract() < 0.5 {
        110.0
    } else {
        0.0
    };
    (225.0 + hum - stumble) as u8
}
