//! Small letters, for the panel with the details: six pixels high where the usual ones are ten, and
//! drawn for that size, so that they are as sharp.

use std::sync::LazyLock;

use beam::Color;

use crate::menus::boxes::{Area, Fill};

/// From one line to the next.
pub const LINE: f32 = 8.0;
const SPACE: f32 = 2.0;
const GAP: f32 = 1.0;
/// Shown for a letter that there is none of.
const OTHER: char = '?';

/// The parts of a letter, and how wide it is.
#[derive(Default)]
struct Letter {
    parts: Vec<Area>,
    wide: f32,
}

/// Each line of the file is a letter and its rows from the top, with a slash between them.
static LETTERS: LazyLock<Vec<(char, Letter)>> = LazyLock::new(|| {
    let lines = include_str!("small.txt").lines();
    let letters = lines.filter_map(|line| {
        let mut chars = line.chars();
        let letter = chars.next()?;
        Some((letter, read(chars.as_str().trim_start())))
    });
    letters.collect()
});

fn read(rows: &str) -> Letter {
    let mut letter = Letter::default();
    for (down, row) in rows.split('/').enumerate() {
        letter.wide = row.len() as f32;
        let mut x = 0;
        for run in row.split_inclusive('.') {
            let wide = run.trim_end_matches('.').len();
            if wide > 0 {
                letter.parts.push(Area {
                    x: x as f32,
                    y: down as f32,
                    wide: wide as f32,
                    high: 1.0,
                });
            }
            x += run.len();
        }
    }
    letter
}

fn letter(of: char) -> Option<&'static Letter> {
    let find = |of| LETTERS.iter().find(|(letter, _)| *letter == of);
    find(of).or_else(|| find(OTHER)).map(|(_, letter)| letter)
}

pub fn width(words: &str) -> f32 {
    let wide = |of: char| match of {
        ' ' => SPACE,
        of => letter(of).map_or(0.0, |letter| letter.wide),
    };
    (words.chars().map(|of| wide(of) + GAP).sum::<f32>() - GAP).max(0.0)
}

/// Lines of whole words that are no wider than that. Only a single word may be.
pub fn lines(words: &str, room: f32) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in words.split_whitespace() {
        let longer = lines.last().map(|line| format!("{line} {word}"));
        match (lines.last_mut(), longer) {
            (Some(line), Some(longer)) if width(&longer) <= room => *line = longer,
            _ => lines.push(word.into()),
        }
    }
    lines
}

/// Write words with their top left corner at a point.
pub fn write(on: &mut impl Fill, (x, y): (f32, f32), words: &str, color: Color) {
    let mut x = x.round();
    for of in words.chars() {
        let Some(letter) = letter(of).filter(|_| of != ' ') else {
            x += SPACE + GAP;
            continue;
        };
        for part in &letter.parts {
            let (x, y) = (x + part.x, y.round() + part.y);
            on.fill(Area { x, y, ..*part }, color);
        }
        x += letter.wide + GAP;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_letter_is_there_and_looks_like_no_other() {
        for of in ' '..='~' {
            if of.is_ascii_alphanumeric() || " .,:;'!?-+/%<>()=\"&_".contains(of) {
                let is_there = LETTERS.iter().any(|(letter, _)| *letter == of);
                assert!(is_there || of == ' ', "{of}");
            }
        }
        for (i, (a, first)) in LETTERS.iter().enumerate() {
            assert!(!first.parts.is_empty(), "{a}");
            for (b, second) in &LETTERS[i + 1..] {
                assert!(first.parts != second.parts, "{a} looks like {b}");
            }
        }
    }

    #[test]
    fn numbers_are_as_wide_as_each_other_but_for_the_one() {
        for of in "023456789".chars() {
            assert_eq!(letter(of).unwrap().wide, 4.0, "{of}");
        }
        assert_eq!(width("20 g"), 17.0);
        assert_eq!(
            lines("one two three", width("one two")),
            ["one two", "three"]
        );
    }
}
