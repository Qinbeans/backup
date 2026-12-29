//! What one sees around the glass of a scope: its rim, and the dark, which is all the darker the
//! more it magnifies. In rows of the small picture, so that it is as coarse as the HUD.

use beam::Color;

use super::dot::Through;
use crate::config::constants::PICTURE_HEIGHT;
use crate::menus::{Area, Boxes};

/// How large the glass looks, in halves of the picture's height.
pub const RADIUS: f32 = 0.84;
/// Where the rim ends.
const RIM: f32 = 0.97;
/// Pixels.
const ROW: usize = 2;
/// How much of the light around it is gone at no zoom at all, and at most.
const DARK: (f32, f32) = (0.45, 0.985);
/// One box for the moment in which the eye finds the glass, and four for each row.
pub const BOXES: usize = 1 + 4 * (PICTURE_HEIGHT as usize).div_ceil(ROW);

const BLACK: [u8; 3] = [3, 4, 5];
const TUBE: [u8; 3] = [15, 16, 18];

fn shade([r, g, b]: [u8; 3], much: f32) -> Color {
    Color::new(r, g, b, (much.clamp(0.0, 1.0) * 255.0) as u8)
}

/// Half as wide as a circle of this size is, so far above its middle.
fn half(radius: f32, up: f32) -> f32 {
    (radius * radius - up * up).max(0.0).sqrt()
}

/// `wide` is how wide the picture is, in its pixels.
pub fn show(through: Through, boxes: &mut Boxes, wide: f32) {
    boxes.clear();
    let Through {
        scoped, zoom, view, ..
    } = through;
    if scoped <= 0.01 {
        return;
    }
    let high = PICTURE_HEIGHT as f32;
    // For a moment there is nothing but the inside of the tube.
    let lost = (scoped * std::f32::consts::PI).sin();
    let all = Area {
        x: 0.0,
        y: 0.0,
        wide,
        high,
    };
    boxes.fill(all, shade(BLACK, lost * 0.8));
    let dark = DARK.0 + (DARK.1 - DARK.0) * ((zoom - 1.0) / 1.5).clamp(0.0, 1.0);
    let (middle, size) = (wide / 2.0, high / 2.0);
    for y in (0..PICTURE_HEIGHT as usize).step_by(ROW) {
        let up = (y as f32 + ROW as f32 / 2.0) / size - 1.0;
        let [glass, rim] = [RADIUS, RIM].map(|radius| (half(radius * view, up) * size).round());
        let mut row = |from: f32, to: f32, color| {
            if to > from {
                let area = Area {
                    x: from,
                    y: y as f32,
                    wide: to - from,
                    high: ROW as f32,
                };
                boxes.fill(area, color);
            }
        };
        let (dark, tube) = (shade(BLACK, dark * scoped), shade(TUBE, scoped));
        row(0.0, middle - rim, dark);
        row(middle + rim, wide, dark);
        row(middle - rim, middle - glass, tube);
        row(middle + glass, middle + rim, tube);
    }
}
