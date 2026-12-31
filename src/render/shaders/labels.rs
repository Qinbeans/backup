//! Small labels on what lies on one tile. They are finer than the small picture, so the last step to the
//! screen writes them. The picture only has marks in their place, in every other column, and their
//! colour tells which label goes there: whatever lies over the marks also covers what is written on
//! them. In the last step they get back what lies beside them, so that nothing is seen of them.

use std::cell::Cell;
use std::fmt::Write;

use beam::{Color, Shader};

/// The most at once.
pub const LABELS: usize = 160;
/// How many letters go on a line. There are two lines.
pub const LETTERS: usize = 6;
/// The size of a letter with what is around it, in pixels of the small picture.
pub const LETTER: (f32, f32) = (1.85, 3.5);

/// What can be written, each from the top down and with its left pixel in the highest of five bits.
const FONT: [(char, [u8; 7]); 40] = [
    (' ', [0; 7]),
    (
        '0',
        [
            0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110,
        ],
    ),
    (
        '1',
        [
            0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110,
        ],
    ),
    (
        '2',
        [
            0b01110, 0b10001, 0b00001, 0b00010, 0b00100, 0b01000, 0b11111,
        ],
    ),
    (
        '3',
        [
            0b11111, 0b00010, 0b00100, 0b00010, 0b00001, 0b10001, 0b01110,
        ],
    ),
    (
        '4',
        [
            0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010,
        ],
    ),
    (
        '5',
        [
            0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110,
        ],
    ),
    (
        '6',
        [
            0b00110, 0b01000, 0b10000, 0b11110, 0b10001, 0b10001, 0b01110,
        ],
    ),
    (
        '7',
        [
            0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000,
        ],
    ),
    (
        '8',
        [
            0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110,
        ],
    ),
    (
        '9',
        [
            0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00010, 0b01100,
        ],
    ),
    (
        'A',
        [
            0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001,
        ],
    ),
    (
        'B',
        [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110,
        ],
    ),
    (
        'C',
        [
            0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110,
        ],
    ),
    (
        'D',
        [
            0b11100, 0b10010, 0b10001, 0b10001, 0b10001, 0b10010, 0b11100,
        ],
    ),
    (
        'E',
        [
            0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111,
        ],
    ),
    (
        'F',
        [
            0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000,
        ],
    ),
    (
        'G',
        [
            0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01111,
        ],
    ),
    (
        'H',
        [
            0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001,
        ],
    ),
    (
        'I',
        [
            0b01110, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110,
        ],
    ),
    (
        'J',
        [
            0b00111, 0b00010, 0b00010, 0b00010, 0b00010, 0b10010, 0b01100,
        ],
    ),
    (
        'K',
        [
            0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001,
        ],
    ),
    (
        'L',
        [
            0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111,
        ],
    ),
    (
        'M',
        [
            0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001,
        ],
    ),
    (
        'N',
        [
            0b10001, 0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001,
        ],
    ),
    (
        'O',
        [
            0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110,
        ],
    ),
    (
        'P',
        [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000,
        ],
    ),
    (
        'Q',
        [
            0b01110, 0b10001, 0b10001, 0b10001, 0b10101, 0b10010, 0b01101,
        ],
    ),
    (
        'R',
        [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001,
        ],
    ),
    (
        'S',
        [
            0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110,
        ],
    ),
    (
        'T',
        [
            0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100,
        ],
    ),
    (
        'U',
        [
            0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110,
        ],
    ),
    (
        'V',
        [
            0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100,
        ],
    ),
    (
        'W',
        [
            0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b10101, 0b01010,
        ],
    ),
    (
        'X',
        [
            0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001,
        ],
    ),
    (
        'Y',
        [
            0b10001, 0b10001, 0b10001, 0b01010, 0b00100, 0b00100, 0b00100,
        ],
    ),
    (
        'Z',
        [
            0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111,
        ],
    ),
    ('.', [0, 0, 0, 0, 0, 0b01100, 0b01100]),
    (
        '#',
        [
            0b01010, 0b01010, 0b11111, 0b01010, 0b11111, 0b01010, 0b01010,
        ],
    ),
    ('x', [0, 0, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001]),
];

/// The part of the shader that writes them, with the letters.
pub fn source() -> String {
    let mut all = format!("const int LABELS = {LABELS};\nconst int LETTERS = {LETTERS};\n");
    let (wide, high) = LETTER;
    let _ = writeln!(all, "const vec2 LETTER = vec2({wide:?}, {high:?});");
    // The upper four rows of each, and then the other three.
    let rows = |rows: &[u8]| rows.iter().fold(0, |all, row| all << 5 | u32::from(*row));
    let halves = FONT
        .iter()
        .flat_map(|(_, all)| [rows(&all[..4]), rows(&all[4..])]);
    let halves: Vec<_> = halves.map(|half| half.to_string()).collect();
    let (count, halves) = (halves.len(), halves.join(", "));
    let _ = writeln!(all, "const int FONT[{count}] = int[{count}]({halves});");
    all + include_str!("labels.glsl")
}

/// The number of a letter. What cannot be written is left empty.
fn number(letter: char) -> u32 {
    let is = |wanted| FONT.iter().position(|(one, _)| *one == wanted);
    let found = is(letter).or_else(|| is(letter.to_ascii_uppercase()));
    found.unwrap_or(0) as u32
}

/// Both lines as the shader takes them: four letters in each number, of six bits each.
fn packed(lines: [&str; 2]) -> [f32; 3] {
    let mut all = [0; 2 * LETTERS];
    for (line, words) in all.chunks_mut(LETTERS).zip(lines) {
        for (place, letter) in line.iter_mut().zip(words.chars()) {
            *place = number(letter);
        }
    }
    std::array::from_fn(|i| {
        let four = &all[i * 4..][..4];
        four.iter().fold(0, |all, letter| all << 6 | letter) as f32
    })
}

/// Where the shader is told about them.
pub struct Told {
    many: i32,
    each: Vec<i32>,
    used: Cell<usize>,
}

impl Told {
    pub fn of(shader: &Shader) -> Self {
        let each = (0..LABELS).map(|i| shader.get_location(&format!("labelIs[{i}]")));
        Self {
            many: shader.get_location("labels"),
            each: each.collect(),
            used: Cell::new(0),
        }
    }

    /// Write this from a corner in the small picture on, wherever there are marks of the colour that
    /// comes back. There is none if there are too many already.
    pub fn write(&self, shader: &Shader, at: (f32, f32), lines: [&str; 2]) -> Option<Color> {
        let used = self.used.get();
        let place = *self.each.get(used)?;
        let [first, second, third] = packed(lines);
        let corner = at.0.round() + at.1.round() * 512.0;
        shader.set_vec4(place, corner, first, second, third);
        self.used.set(used + 1);
        shader.set_float(self.many, (used + 1) as f32);
        Some(mark(used))
    }

    pub fn clear(&self, shader: &Shader) {
        if self.used.replace(0) > 0 {
            shader.set_float(self.many, 0.0);
        }
    }
}

/// Nearly black, and another one for each.
fn mark(number: usize) -> Color {
    Color::rgb((number % 16) as u8, (number / 16) as u8, 1)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    #[test]
    fn letters_are_told_apart() {
        let shapes: BTreeSet<_> = FONT.iter().map(|(_, rows)| rows).collect();
        // Only an O is a nought, as everywhere.
        assert_eq!(shapes.len(), FONT.len() - 1);
        assert!(
            FONT.len() <= 64
                && FONT
                    .iter()
                    .all(|(_, rows)| rows.iter().all(|row| *row < 32))
        );
    }

    #[test]
    fn lines_fit_into_numbers_that_are_exact() {
        let [first, second, third] = packed(["762x39", "HP  40"]);
        let letters = |four: f32| -> Vec<char> {
            assert!(four < 16_777_216.0);
            let four = four as u32;
            let each = [18, 12, 6, 0].map(|by| four >> by & 63);
            each.map(|number| FONT[number as usize].0).to_vec()
        };
        let all: String = [first, second, third]
            .into_iter()
            .flat_map(letters)
            .collect();
        assert_eq!(all, "762x39HP  40");
        assert_eq!(packed(["sub", ""]), packed(["SUB", "      "]));
    }

    #[test]
    fn every_label_has_marks_of_its_own() {
        let marks: BTreeSet<_> = (0..LABELS).map(mark).map(|c| (c.r, c.g, c.b)).collect();
        assert_eq!(marks.len(), LABELS);
        assert!(marks.iter().all(|(r, g, _)| r.max(g) < &16));
    }
}
