//! Which way one looks, at the top in the middle: a strip that turns with the eyes, and under it the
//! heading in degrees. North is 0 and east is 90, as everywhere in the rules. It knows nothing else.

use beam::Color;

use crate::menus::stash::digits;
use crate::menus::{Area, Boxes};

/// From its middle to each end, in pixels.
const REACH: f32 = 64.0;
/// Between two marks, in degrees and in pixels.
const EVERY: u16 = 15;
const APART: f32 = 20.0;
/// How many marks there are around the whole horizon.
const MARKS: u16 = 360 / EVERY;

/// Where its rows begin, and how high all of it is. What is there ends above the glass of a scope.
const TOP: f32 = 0.0;
const SIGNS: f32 = TOP + 1.0;
const LINES: f32 = SIGNS + 6.0;
const POINTER: f32 = LINES + 3.0;
const NUMBER: f32 = POINTER + 3.0;
const BOTTOM: f32 = NUMBER + 6.0;

/// The size of a letter or a digit, and what is between two of them.
const LETTER: f32 = 5.0;
const DIGIT: f32 = 3.0;
const GAP: f32 = 1.0;

const PLAIN: Color = Color::rgb(222, 226, 204);
const NORTH: Color = Color::rgb(255, 176, 72);
/// What is behind it, so that it can be read before a bright sky.
const BEHIND: Color = Color::rgb(8, 11, 10);
/// How solid that usually is, from 0 to 1.
pub const PANEL: f32 = 0.65;
/// Where everything has a shadow, for when there is less behind it than that.
const SHADOW: f32 = 1.0;
/// Towards its ends it fades: from so far away from the middle on there is so much left of it.
const FADES: [(f32, f32); 3] = [(0.0, 1.0), (40.0, 0.7), (54.0, 0.4)];

/// The most rectangles it needs: what is behind it, and twice, as there are shadows, the marks, the
/// pointer, the heading, and what is written over the marks.
const MOST: usize = 2 * FADES.len() + 2 * (7 + 2 + 3 * digits::MOST + 4 * 3 * digits::MOST);

/// The heading as it is written, from 0 to 359.
fn heading(yaw: f32) -> u16 {
    yaw.rem_euclid(360.0).round() as u16 % 360
}

/// The strip has gone so many pixels to the left since north was in the middle. All of it goes by
/// whole pixels at once, so that nothing on it trembles against the rest.
fn gone(yaw: f32) -> i32 {
    (yaw.rem_euclid(360.0) / f32::from(EVERY) * APART).round() as i32
}

/// What is written over a mark.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sign {
    Letter(char),
    Number(u16),
}

impl Sign {
    /// Only over every other mark, or it would be too much to look at.
    fn over(degrees: u16) -> Option<Self> {
        match degrees {
            0 => Some(Self::Letter('N')),
            90 => Some(Self::Letter('E')),
            180 => Some(Self::Letter('S')),
            270 => Some(Self::Letter('W')),
            _ if degrees % (2 * EVERY) == 0 => Some(Self::Number(degrees)),
            _ => None,
        }
    }

    fn wide(self) -> f32 {
        match self {
            Self::Letter(_) => LETTER,
            Self::Number(number) => long(if number < 100 { 2 } else { 3 }),
        }
    }
}

/// How long so many digits are.
fn long(digits: u16) -> f32 {
    f32::from(digits) * (DIGIT + GAP) - GAP
}

/// A mark that can be seen, so many pixels to the right of the middle.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Mark {
    at: f32,
    degrees: u16,
    /// Missing where it would stand out over the end.
    sign: Option<Sign>,
}

fn marks(gone: i32) -> impl Iterator<Item = Mark> {
    let around = f32::from(MARKS) * APART;
    (0..MARKS).filter_map(move |number| {
        let at = f32::from(number) * APART - gone as f32;
        let at = (at + around / 2.0).rem_euclid(around) - around / 2.0;
        let degrees = number * EVERY;
        let fits = |sign: &Sign| at.abs() + (sign.wide() / 2.0).ceil() <= REACH;
        let sign = Sign::over(degrees).filter(fits);
        (at.abs() <= REACH).then_some(Mark { at, degrees, sign })
    })
}

/// The rows of a letter from the top, each with its left pixel in the highest of five bits. They are
/// broader than those on tiles, as an S would look like a 5 there.
const fn rows(letter: char) -> [u8; 5] {
    match letter {
        'N' => [0b10001, 0b11001, 0b10101, 0b10011, 0b10001],
        'E' => [0b11110, 0b10000, 0b11100, 0b10000, 0b11110],
        'S' => [0b01111, 0b10000, 0b01110, 0b00001, 0b11110],
        'W' => [0b10001, 0b10001, 0b10101, 0b10101, 0b01010],
        _ => [0; 5],
    }
}

fn faded(color: Color, much: f32) -> Color {
    Color::new(color.r, color.g, color.b, (f32::from(color.a) * much) as u8)
}

/// How much is left of something so far from the middle.
fn left_of(away: f32) -> f32 {
    let fades = FADES.iter().rev().find(|(from, _)| away.abs() >= *from);
    fades.map_or(1.0, |(_, much)| *much)
}

/// All that it depends on how it looks.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Look {
    gone: i32,
    heading: u16,
    middle: f32,
    /// How solid the panel behind it is, from 0 to 1.
    panel: f32,
}

/// How strong the shadows are. Before the usual panel nobody needs them.
fn shadows(panel: f32) -> f32 {
    (1.0 - panel / PANEL).clamp(0.0, 1.0)
}

#[derive(Default)]
pub struct Compass {
    /// How it looks now. It is only drawn again when that changes.
    shown: Option<Look>,
}

impl Compass {
    /// How many boxes it needs.
    pub const MOST: usize = MOST;

    /// Show where somebody looks in a picture this wide, or nothing, before a panel this solid.
    pub fn show(&mut self, yaw: Option<f32>, panel: f32, boxes: &mut Boxes, width: f32) {
        let look = yaw.map(|yaw| Look {
            gone: gone(yaw),
            heading: heading(yaw),
            middle: (width / 2.0).floor(),
            panel,
        });
        if self.shown == look {
            return;
        }
        self.shown = look;
        boxes.clear();
        if let Some(look) = look {
            draw(look, boxes);
        }
    }
}

fn draw(look: Look, boxes: &mut Boxes) {
    if look.panel > 0.0 {
        behind(look.middle, look.panel, boxes);
    }
    let shadows = shadows(look.panel);
    if shadows > 0.0 {
        write_all(look, Some(faded(BEHIND, shadows)), boxes);
    }
    write_all(look, None, boxes);
}

/// The marks, what is over them, the pointer and the heading, or the `shadow` of all that.
fn write_all(look: Look, shadow: Option<Color>, boxes: &mut Boxes) {
    let away = if shadow.is_some() { SHADOW } else { 0.0 };
    let middle = look.middle + away;
    let paint = |color: Color| shadow.unwrap_or(color);
    for mark in marks(look.gone) {
        let much = left_of(mark.at);
        let color = if mark.degrees == 0 { NORTH } else { PLAIN };
        let color = faded(paint(color), much);
        let x = middle + mark.at;
        let line = Area {
            x,
            y: LINES + away,
            wide: 1.0,
            high: if mark.degrees % 90 == 0 { 3.0 } else { 2.0 },
        };
        boxes.fill(line, color);
        let Some(sign) = mark.sign else {
            continue;
        };
        let at = (x - (sign.wide() / 2.0).floor(), SIGNS + away);
        match sign {
            Sign::Letter(letter) => write(letter, at, color, boxes),
            Sign::Number(number) if number < 100 => {
                count(&[number / 10, number % 10], at, color, boxes);
            }
            Sign::Number(number) => count(&hundreds(number), at, color, boxes),
        }
    }
    for (down, half) in [(0.0, 0.0), (1.0, 1.0)] {
        let area = Area {
            x: middle - half,
            y: POINTER + down + away,
            wide: 1.0 + 2.0 * half,
            high: 1.0,
        };
        boxes.fill(area, paint(PLAIN));
    }
    let at = (middle - (long(3) / 2.0).floor(), NUMBER + away);
    count(&hundreds(look.heading), at, paint(PLAIN), boxes);
}

/// The dark behind the strip, less of it towards the ends, and behind the heading.
fn behind(middle: f32, panel: f32, boxes: &mut Boxes) {
    let mut fill = |x, y, wide, high, much: f32| {
        boxes.fill(Area { x, y, wide, high }, faded(BEHIND, panel * much));
    };
    let high = POINTER + 1.0 - TOP;
    let ends = FADES.iter().skip(1).map(|(from, _)| *from);
    for ((from, much), to) in FADES.into_iter().zip(ends.chain([REACH + 1.0])) {
        if from == 0.0 {
            fill(middle - to + 1.0, TOP, 2.0 * to - 1.0, high, much);
        } else {
            fill(middle - to + 1.0, TOP, to - from, high, much);
            fill(middle + from, TOP, to - from, high, much);
        }
    }
    let half = (long(3) / 2.0).floor() + 2.0;
    let y = TOP + high;
    fill(middle - half, y, 2.0 * half + 1.0, BOTTOM - y, 1.0);
}

fn hundreds(number: u16) -> [u16; 3] {
    [number / 100, number / 10 % 10, number % 10]
}

fn count(digits: &[u16], (x, y): (f32, f32), color: Color, boxes: &mut Boxes) {
    for (at, digit) in (0u16..).zip(digits) {
        let x = x + f32::from(at) * (DIGIT + GAP);
        digits::digit(boxes, (x, y), 1.0, *digit as u8, color);
    }
}

fn write(letter: char, (x, y): (f32, f32), color: Color, boxes: &mut Boxes) {
    for (down, row) in (0u8..).zip(rows(letter)) {
        for (from, wide) in runs(row) {
            let area = Area {
                x: x + f32::from(from),
                y: y + f32::from(down),
                wide: f32::from(wide),
                high: 1.0,
            };
            boxes.fill(area, color);
        }
    }
}

/// The parts of a row that are next to each other, as where they begin and how wide they are.
fn runs(row: u8) -> impl Iterator<Item = (u8, u8)> {
    let is_on = move |x: u8| x < 5 && row >> (4 - x) & 1 == 1;
    (0..5u8)
        .filter(move |&x| is_on(x) && (x == 0 || !is_on(x - 1)))
        .map(move |x| (x, (x..5).take_while(|&x| is_on(x)).count() as u8))
}

#[cfg(test)]
mod tests {
    use backup_sim::utils::vec3::Vec3;

    use super::*;
    use crate::raid::input::Aim;

    /// What is over the pointer.
    fn sign(yaw: f32) -> Option<Sign> {
        let found = marks(gone(yaw)).find(|mark| mark.at == 0.0);
        found.and_then(|mark| mark.sign)
    }

    #[test]
    fn north_is_that_of_the_rules() {
        for (yaw, letter, ahead) in [
            (0.0, 'N', Vec3::new(0.0, 0.0, -1.0)),
            (90.0, 'E', Vec3::new(1.0, 0.0, 0.0)),
            (180.0, 'S', Vec3::new(0.0, 0.0, 1.0)),
            (270.0, 'W', Vec3::new(-1.0, 0.0, 0.0)),
        ] {
            let away = Aim::new(yaw, 0.0).ahead() - ahead;
            assert!(away.length() < 1e-5, "{letter}");
            assert_eq!(sign(yaw), Some(Sign::Letter(letter)));
            assert_eq!(heading(yaw), yaw as u16);
        }
        // What is to the right of north is to the right on the strip as well.
        let east = marks(gone(45.0)).find(|mark| mark.degrees == 90);
        assert!(east.is_some_and(|mark| mark.at == 60.0));
    }

    #[test]
    fn the_heading_is_never_360() {
        for (yaw, says) in [
            (359.4, 359),
            (359.6, 0),
            (360.0, 0),
            (-0.4, 0),
            (-1.0, 359),
            (0.6, 1),
            (725.0, 5),
        ] {
            assert_eq!(heading(yaw), says, "{yaw}");
        }
    }

    #[test]
    fn it_turns_over_north_without_a_jump() {
        let places = |yaw: f32| marks(gone(yaw)).collect::<Vec<_>>();
        for step in 0..3600 {
            let yaw = 180.0 + step as f32 * 0.1;
            let (before, now) = (places(yaw), places(yaw + 0.1));
            let mut moved = Vec::new();
            for mark in &now {
                let same = before.iter().find(|one| one.degrees == mark.degrees);
                match same {
                    Some(same) => moved.push(same.at - mark.at),
                    None => assert_eq!(mark.at, REACH, "{yaw}"),
                }
            }
            assert!(now.len() >= 6, "{yaw}");
            assert!(moved.iter().all(|by| *by == moved[0]), "{yaw}: {moved:?}");
            assert!((0.0..=1.0).contains(&moved[0]), "{yaw}: {moved:?}");
        }
    }

    #[test]
    fn everything_fits() {
        for gone in 0..480 {
            let all: Vec<Mark> = marks(gone).collect();
            assert!(all.len() <= 7);
            let mut signs: Vec<(f32, f32)> = all
                .iter()
                .filter_map(|mark| mark.sign.map(|sign| (mark.at, sign.wide())))
                .map(|(at, wide)| (at - (wide / 2.0).floor(), wide))
                .collect();
            assert!((2..=4).contains(&signs.len()), "{gone}: {signs:?}");
            signs.sort_by(|a, b| a.0.total_cmp(&b.0));
            for (x, wide) in &signs {
                assert!(*x >= -REACH && x + wide <= REACH + 1.0, "{gone}");
            }
            for pair in signs.windows(2) {
                assert!(pair[0].0 + pair[0].1 + 4.0 <= pair[1].0, "{gone}");
            }
        }
        for letter in ['N', 'E', 'S', 'W'] {
            let parts = rows(letter).into_iter().flat_map(runs).count();
            assert!((5..=3 * digits::MOST).contains(&parts), "{letter}");
        }
    }

    #[test]
    fn there_are_shadows_where_the_panel_is_missing() {
        assert_eq!([0.0, PANEL, 1.0].map(shadows), [1.0, 0.0, 0.0]);
        assert!(shadows(0.3) > 0.5);
    }

    /// Between the outline of the body and the words on the right, on the narrowest picture too, and
    /// above the glass of a scope.
    #[test]
    fn it_covers_nothing_that_is_there() {
        const MIDDLE: f32 = 160.0;
        const WORDS: f32 = 320.0 - "100 to kill".len() as f32 * 6.5 - 4.0;
        const GLASS: f32 = 120.0 * (1.0 - crate::render::hands::scope::RADIUS);
        const {
            assert!(MIDDLE - REACH > 9.0 + 24.0);
            assert!(MIDDLE + REACH + 1.0 + SHADOW < WORDS);
            assert!(BOTTOM <= GLASS);
            assert!(NUMBER + LETTER + SHADOW <= BOTTOM);
        }
    }
}
