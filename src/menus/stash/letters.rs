//! Small capitals, for the names of places that are as large as tiles. As high as the
//! [`digits`](super::digits) that are on those.

use beam::Color;

use crate::menus::boxes::{Area, Boxes};

/// The most rectangles that a letter is made of.
pub const MOST: usize = 10;
pub const HIGH: f32 = 5.0;
const WIDE: usize = 3;
const GAP: usize = 1;

/// The rows of a letter from the top, each with its left pixel in the highest of three bits.
const fn rows(letter: char) -> [u8; 5] {
    match letter {
        'A' => [0b010, 0b101, 0b111, 0b101, 0b101],
        'B' => [0b110, 0b101, 0b110, 0b101, 0b110],
        'C' => [0b011, 0b100, 0b100, 0b100, 0b011],
        'D' => [0b110, 0b101, 0b101, 0b101, 0b110],
        'E' => [0b111, 0b100, 0b110, 0b100, 0b111],
        'F' => [0b111, 0b100, 0b110, 0b100, 0b100],
        'G' => [0b011, 0b100, 0b101, 0b101, 0b011],
        'H' => [0b101, 0b101, 0b111, 0b101, 0b101],
        'I' => [0b111, 0b010, 0b010, 0b010, 0b111],
        'J' => [0b001, 0b001, 0b001, 0b101, 0b010],
        'K' => [0b101, 0b101, 0b110, 0b101, 0b101],
        'L' => [0b100, 0b100, 0b100, 0b100, 0b111],
        'M' => [0b101, 0b111, 0b111, 0b101, 0b101],
        'N' => [0b110, 0b101, 0b101, 0b101, 0b101],
        'O' => [0b111, 0b101, 0b101, 0b101, 0b111],
        'P' => [0b111, 0b101, 0b111, 0b100, 0b100],
        'Q' => [0b111, 0b101, 0b101, 0b111, 0b001],
        'R' => [0b111, 0b101, 0b110, 0b101, 0b101],
        'S' => [0b111, 0b100, 0b111, 0b001, 0b111],
        'T' => [0b111, 0b010, 0b010, 0b010, 0b010],
        'U' => [0b101, 0b101, 0b101, 0b101, 0b111],
        'V' => [0b101, 0b101, 0b101, 0b101, 0b010],
        'W' => [0b101, 0b101, 0b111, 0b111, 0b101],
        'X' => [0b101, 0b101, 0b010, 0b101, 0b101],
        'Y' => [0b101, 0b101, 0b010, 0b010, 0b010],
        'Z' => [0b111, 0b001, 0b010, 0b100, 0b111],
        _ => [0; 5],
    }
}

/// The parts of a row that are next to each other, as where they begin and how wide they are.
fn runs(row: u8) -> impl Iterator<Item = (usize, usize)> {
    let is_on = move |x: usize| x < WIDE && row >> (WIDE - 1 - x) & 1 == 1;
    (0..WIDE)
        .filter(move |&x| is_on(x) && (x == 0 || !is_on(x - 1)))
        .map(move |x| (x, (x..WIDE).take_while(|&x| is_on(x)).count()))
}

/// Write words with their top left corner at a point.
pub fn write(boxes: &mut Boxes, (x, y): (f32, f32), words: &str, color: Color) {
    for (at, letter) in words.chars().enumerate() {
        let left = x + (at * (WIDE + GAP)) as f32;
        for (down, row) in rows(letter.to_ascii_uppercase()).into_iter().enumerate() {
            for (start, wide) in runs(row) {
                let part = Area {
                    x: left + start as f32,
                    y: y + down as f32,
                    wide: wide as f32,
                    high: 1.0,
                };
                boxes.fill(part, color);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    #[test]
    fn every_letter_is_there_and_looks_like_no_other() {
        let all: BTreeSet<_> = ('A'..='Z').map(rows).collect();
        assert_eq!(all.len(), 26);
        assert!(!all.contains(&rows(' ')));
        for rows in all {
            assert!(rows.into_iter().flat_map(runs).count() <= MOST);
        }
        assert_eq!(runs(0b101).collect::<Vec<_>>(), [(0, 1), (2, 1)]);
        assert_eq!(runs(0b011).collect::<Vec<_>>(), [(1, 2)]);
    }
}
