//! A mark for a grenade that lies so near that it would hurt: which way it is, and that there is one.

use backup_sim::explosives::Live;
use backup_sim::utils::vec3::Vec3;
use beam::Color;

use super::wide;
use crate::config::constants::PICTURE_HEIGHT;
use crate::menus::{Area, Boxes};

/// The most boxes of it: three grenades at once are more than enough.
pub const BOXES: usize = MOST * PARTS.len();
const MOST: usize = 3;
/// How far from the middle of the picture it is, in its pixels.
const AWAY: f32 = 46.0;
/// It is marked this many times as far off as its blast gets, and at least from so many metres.
const TIMES: f32 = 1.8;
const LEAST: f32 = 6.0;
/// A little grenade, from its middle, with a lever on top. The first is dark around it.
const PARTS: [([f32; 4], bool); 4] = [
    ([-6.0, -7.0, 12.0, 14.0], false),
    ([-4.0, -3.0, 8.0, 8.0], true),
    ([-2.0, -5.0, 4.0, 2.0], true),
    ([2.0, -5.0, 2.0, 5.0], true),
];
const DARK: Color = Color::new(14, 12, 10, 170);
const BRIGHT: [Color; 2] = [
    Color::new(236, 120, 52, 240),
    Color::new(248, 214, 150, 240),
];

/// Those that lie near enough, and how far to the right of where one looks each is, in degrees.
fn near(live: impl Iterator<Item = Live>, eye: Vec3, yaw: f32) -> Vec<f32> {
    let marked = live.filter(|one| {
        let far = (wide(one.what) * TIMES).max(LEAST);
        (one.at - eye).length() < far
    });
    let turned = marked.map(|one| {
        let to = one.at - eye;
        to.x.atan2(-to.z).to_degrees() - yaw
    });
    turned.take(MOST).collect()
}

/// Show it for what is live now. It blinks with `time`, in seconds.
pub fn show(
    live: impl Iterator<Item = Live>,
    (eye, yaw): (Vec3, f32),
    time: f32,
    boxes: &mut Boxes,
    width: f32,
) {
    boxes.clear();
    let middle = (width / 2.0, PICTURE_HEIGHT as f32 / 2.0);
    let bright = BRIGHT[usize::from((time * 5.0).fract() < 0.5)];
    for turned in near(live, eye, yaw) {
        let (side, up) = turned.to_radians().sin_cos();
        let at = (middle.0 + side * AWAY, middle.1 - up * AWAY);
        for ([x, y, wide, high], is_bright) in PARTS {
            let area = Area {
                x: (at.0 + x).round(),
                y: (at.1 + y).round(),
                wide,
                high,
            };
            boxes.fill(area, if is_bright { bright } else { DARK });
        }
    }
}
