//! The clock beside the picture of the region: what time it is where one goes, and how long it is
//! until that changes.

use backup_sim::STEP_RATE;
use backup_sim::time::{self, Time};
use beam::Color;

use super::boxes::{Area, Boxes};
use super::letters::width;
use super::stash::{Words, digits};

/// How far it is from the top and the right of the picture, below where the pictures in a second are.
const TOP: f32 = 16.0;
const RIGHT: f32 = 6.0;
const WIDE: f32 = 84.0;
const HIGH: f32 = 37.0;
/// How large a pixel of its digits is, and how far it is from one digit to the next.
const LARGE: f32 = 3.0;
const NEXT: f32 = 12.0;

const BACK: Color = Color::rgb(10, 13, 11);
const EDGE: Color = Color::rgb(70, 76, 62);
const DAY: Color = Color::rgb(255, 196, 96);
const NIGHT: Color = Color::rgb(150, 180, 232);

/// When enemies begin to see less, and when they see again, as hours and minutes.
const DARK: (u32, u32) = (20, 15);
const LIGHT: (u32, u32) = (5, 45);

/// Whether it is night, and in how many minutes of the player's own time that is over.
fn left(now: Time) -> (bool, u32) {
    // When it changes right now, the next time is a day away.
    let until = |(hours, minutes)| match now.until(Time::of_clock(hours, minutes)) {
        0 => time::DAY,
        steps => steps,
    };
    let (dark, light) = (until(DARK), until(LIGHT));
    let minutes = |steps: u32| steps.div_ceil(STEP_RATE * 60);
    match light < dark {
        true => (true, minutes(light)),
        false => (false, minutes(dark)),
    }
}

/// Draw it in the corner of a picture this wide. Returns what is written below the digits.
pub fn show(boxes: &mut Boxes, now: Time, wide: f32) -> Words {
    let (x, y) = ((wide - RIGHT - WIDE).floor(), TOP);
    let mut fill = |x, y, wide, high, color| boxes.fill(Area { x, y, wide, high }, color);
    fill(x - 1.0, y - 1.0, WIDE + 2.0, HIGH + 2.0, EDGE);
    fill(x, y, WIDE, HIGH, BACK);
    let (is_night, minutes) = left(now);
    let color = if is_night { NIGHT } else { DAY };
    // It is seen to run: the two dots are there for one second and gone for the next.
    let middle = x + WIDE / 2.0;
    if now.steps() / STEP_RATE % 2 == 0 {
        for up in [9.0, 15.0] {
            fill(middle - 1.0, y + up - 1.0, LARGE, LARGE, color);
        }
    }
    let (hours, past) = now.clock();
    let (left, right) = (middle - 4.0 - NEXT * 2.0 + LARGE, middle + 4.0 + 1.0);
    for (at, digit) in [
        (left, hours / 10),
        (left + NEXT, hours % 10),
        (right, past / 10),
        (right + NEXT, past % 10),
    ] {
        digits::digit(boxes, (at, y + 5.0), LARGE, digit as u8, color);
    }
    let words = match is_night {
        true => format!("Light in {minutes} min"),
        false => format!("Dark in {minutes} min"),
    };
    let at = (middle - width(&words) / 2.0).floor();
    Words {
        at: (at, y + HIGH - 13.0),
        words,
        color,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_says_how_long_the_day_and_the_night_last() {
        let at = |hours, minutes| left(Time::of_clock(hours, minutes));
        // An hour of the game is 8.75 minutes.
        assert_eq!(at(12, 15), (false, 70));
        assert_eq!(at(20, 15), (true, 84));
        assert_eq!(at(2, 0), (true, 33));
        assert_eq!(at(5, 45), (false, 127));
    }

    #[test]
    fn what_it_says_fits() {
        for minutes in 0..24 * 60 {
            let now = Time::of_clock(minutes / 60, minutes % 60);
            let (_, left) = left(now);
            assert!(left > 0 && width(&format!("Light in {left} min")) < WIDE - 4.0);
        }
    }
}
