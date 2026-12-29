//! Small numbers, for on a tile. The letters that everything else is written in are too broad for
//! two on one tile, and cannot be made smaller without losing some of their lines.

use beam::Color;

use crate::menus::boxes::{Area, Boxes};

/// The most rectangles that a digit is made of.
pub const MOST: usize = 5;
/// The size of each, and what is left between two of them.
const WIDE: u8 = 3;
const HIGH: u8 = 5;
const GAP: u8 = 1;

/// The rectangles of a digit, as x, y, width and height in pixels.
pub const fn shape(digit: u8) -> &'static [[u8; 4]] {
    match digit {
        0 => &[[0, 0, 1, 5], [2, 0, 1, 5], [1, 0, 1, 1], [1, 4, 1, 1]],
        1 => &[[1, 0, 1, 4], [0, 1, 1, 1], [0, 4, 3, 1]],
        2 => &[
            [0, 0, 3, 1],
            [2, 1, 1, 1],
            [0, 2, 3, 1],
            [0, 3, 1, 1],
            [0, 4, 3, 1],
        ],
        3 => &[[2, 0, 1, 5], [0, 0, 2, 1], [1, 2, 1, 1], [0, 4, 2, 1]],
        4 => &[[0, 0, 1, 3], [1, 2, 1, 1], [2, 0, 1, 5]],
        5 => &[
            [0, 0, 3, 1],
            [0, 1, 1, 1],
            [0, 2, 3, 1],
            [2, 3, 1, 1],
            [0, 4, 3, 1],
        ],
        6 => &[
            [0, 0, 1, 5],
            [1, 0, 2, 1],
            [1, 2, 2, 1],
            [2, 3, 1, 1],
            [1, 4, 2, 1],
        ],
        7 => &[[0, 0, 3, 1], [2, 1, 1, 4]],
        8 => &[
            [0, 0, 1, 5],
            [2, 0, 1, 5],
            [1, 0, 1, 1],
            [1, 2, 1, 1],
            [1, 4, 1, 1],
        ],
        _ => &[
            [2, 0, 1, 5],
            [0, 0, 1, 3],
            [1, 0, 1, 1],
            [1, 2, 1, 1],
            [0, 4, 2, 1],
        ],
    }
}

/// The rectangles of a number of at most two digits in the middle of an area.
fn parts(area: Area, number: u16) -> impl Iterator<Item = Area> {
    let number = number.min(99) as u8;
    let digits = [number / 10, number % 10];
    let all = if number < 10 { 1 } else { 2 };
    let wide = f32::from(all * WIDE + (all - 1) * GAP);
    let left = (area.x + (area.wide - wide) / 2.0).floor();
    let top = (area.y + (area.high - f32::from(HIGH)) / 2.0).floor();
    let digits = digits.into_iter().skip(usize::from(2 - all));
    (0..).zip(digits).flat_map(move |(at, digit): (u8, u8)| {
        let left = left + f32::from(at * (WIDE + GAP));
        glyph((left, top), 1.0, digit)
    })
}

/// The boxes of one digit with its top left corner at a point, so many times as large.
fn glyph((left, top): (f32, f32), large: f32, digit: u8) -> impl Iterator<Item = Area> {
    shape(digit).iter().map(move |part| {
        let [x, y, wide, high] = part.map(|n| f32::from(n) * large);
        Area {
            x: left + x,
            y: top + y,
            wide,
            high,
        }
    })
}

/// One digit with its top left corner at a point, so many times as large.
pub fn digit(boxes: &mut Boxes, at: (f32, f32), large: f32, digit: u8, color: Color) {
    for part in glyph(at, large, digit) {
        boxes.fill(part, color);
    }
}

/// Write a number of at most two digits in the middle of an area.
pub fn write(boxes: &mut Boxes, area: Area, number: u16, color: Color) {
    for part in parts(area, number) {
        boxes.fill(part, color);
    }
}

/// A question mark instead of a number.
pub fn write_unknown(boxes: &mut Boxes, area: Area, color: Color) {
    const MARK: [[f32; 4]; 4] = [
        [0.0, 0.0, 3.0, 1.0],
        [2.0, 1.0, 1.0, 1.0],
        [1.0, 2.0, 2.0, 1.0],
        [1.0, 4.0, 1.0, 1.0],
    ];
    let left = (area.x + (area.wide - f32::from(WIDE)) / 2.0).floor();
    let top = (area.y + (area.high - f32::from(HIGH)) / 2.0).floor();
    for [x, y, wide, high] in MARK {
        let (x, y) = (left + x, top + y);
        boxes.fill(Area { x, y, wide, high }, color);
    }
}

/// Write one into the lower right corner of an area, over a picture. What is around the digits gets
/// darker, and all else is still seen.
pub fn write_corner(boxes: &mut Boxes, area: Area, number: u16, [color, shade]: [Color; 2]) {
    let wide = f32::from(if number < 10 { WIDE } else { 2 * WIDE + GAP });
    let high = f32::from(HIGH);
    let corner = Area {
        x: area.x + area.wide - wide,
        y: area.y + area.high - high,
        wide,
        high,
    };
    for part in parts(corner, number) {
        let around = Area {
            x: part.x - 1.0,
            y: part.y - 1.0,
            wide: part.wide + 2.0,
            high: part.high + 2.0,
        };
        boxes.fill(around, shade);
    }
    write(boxes, corner, number, color);
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    #[test]
    fn no_two_digits_look_alike() {
        let mut seen = BTreeSet::new();
        for digit in 0..10 {
            let parts = shape(digit);
            assert!(parts.len() <= MOST);
            let mut pixels = BTreeSet::new();
            for [x, y, wide, high] in parts {
                assert!(x + wide <= WIDE && y + high <= HIGH, "{digit}");
                for pixel in 0..wide * high {
                    let pixel = (x + pixel % wide, y + pixel / wide);
                    assert!(pixels.insert(pixel), "{digit} has {pixel:?} twice");
                }
            }
            assert!(seen.insert(pixels), "{digit}");
        }
    }
}
