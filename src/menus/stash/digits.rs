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
const fn shape(digit: u8) -> &'static [[u8; 4]] {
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

/// Write a number of at most two digits in the middle of an area.
pub fn write(boxes: &mut Boxes, area: Area, number: u16, color: Color) {
    let number = number.min(99) as u8;
    let digits = [number / 10, number % 10];
    let digits = if number < 10 { &digits[1..] } else { &digits };
    let all = digits.len() as u8;
    let wide = f32::from(all * WIDE + (all - 1) * GAP);
    let left = (area.x + (area.wide - wide) / 2.0).floor();
    let top = (area.y + (area.high - f32::from(HIGH)) / 2.0).floor();
    for (at, digit) in (0..).zip(digits) {
        let left = left + f32::from(at * (WIDE + GAP));
        draw(boxes, (left, top), shape(*digit), color);
    }
}

/// A question mark instead of a number.
pub fn write_unknown(boxes: &mut Boxes, area: Area, color: Color) {
    const MARK: [[u8; 4]; 4] = [[0, 0, 3, 1], [2, 1, 1, 1], [1, 2, 2, 1], [1, 4, 1, 1]];
    let left = (area.x + (area.wide - f32::from(WIDE)) / 2.0).floor();
    let top = (area.y + (area.high - f32::from(HIGH)) / 2.0).floor();
    draw(boxes, (left, top), &MARK, color);
}

fn draw(boxes: &mut Boxes, (left, top): (f32, f32), shape: &[[u8; 4]], color: Color) {
    for [x, y, wide, high] in shape.iter().map(|part| part.map(f32::from)) {
        let part = Area {
            x: left + x,
            y: top + y,
            wide,
            high,
        };
        boxes.fill(part, color);
    }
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
