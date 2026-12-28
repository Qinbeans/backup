//! What draws on the glass: boxes and words, in the few colours of the old computer.

use beam::Color;

use super::layout::Area;
use crate::content::placeholders;
use crate::menus::boxes::Boxes;
use crate::menus::letters::width;
use crate::menus::stash::Tone;
use crate::menus::writing::Writing;

pub const DARK: Color = Color::rgb(6, 20, 12);
pub const GREEN: Color = Color::rgb(128, 240, 144);
pub const FAINT: Color = Color::rgb(80, 172, 100);
/// For what is of no use now.
pub const DIM: Color = Color::rgb(48, 110, 64);
pub const AMBER: Color = Color::rgb(255, 184, 64);
pub const RED: Color = Color::rgb(255, 112, 80);
/// Green light behind something else.
pub const SHADE: Color = Color::rgb(28, 92, 50);

/// Everything is given as in a picture 320 pixels wide, and moves to the right by `shift`.
pub struct Pen<'a> {
    pub boxes: &'a mut Boxes,
    pub writing: &'a mut Writing,
    pub shift: f32,
    /// How many letters have been typed so far that are not written yet.
    pub typed: usize,
}

impl Pen<'_> {
    pub fn fill(&mut self, area: Area, color: Color) {
        let x = area.x + self.shift;
        self.boxes.fill(Area { x, ..area }, color);
    }

    /// Words that are there at once.
    pub fn write(&mut self, words: &str, x: f32, y: f32, color: Color) {
        if !words.is_empty() {
            self.writing.plain(words, x + self.shift, y, color);
        }
    }

    /// The same, ending there.
    pub fn write_to(&mut self, words: &str, end: f32, y: f32, color: Color) {
        self.write(words, end - width(words), y, color);
    }

    /// Words that are typed, letter by letter.
    pub fn type_out(&mut self, words: &str, x: f32, y: f32, color: Color) {
        let count = self.typed.min(words.len());
        self.typed -= count;
        self.write(words.get(..count).unwrap_or(words), x, y, color);
    }

    /// A line across the glass.
    pub fn rule(&mut self, y: f32, color: Color) {
        let (x, wide, high) = (super::layout::LEFT, super::layout::WIDE, 1.0);
        self.fill(Area { x, y, wide, high }, color);
    }

    /// Dark on light, as such computers did it.
    pub fn inverted(&mut self, words: &str, area: Area) {
        self.fill(area, GREEN);
        let x = area.x + ((area.wide - width(words)) / 2.0).floor();
        self.write(words, x, area.y + 1.0, DARK);
    }

    /// One to click: filled if it is the one that Enter means, and it can be done.
    pub fn button(&mut self, words: &str, area: Area, is_filled: bool) {
        let x = area.x + ((area.wide - width(words)) / 2.0).floor();
        if is_filled {
            self.fill(area, AMBER);
        } else {
            self.frame(area, AMBER);
        }
        self.write(words, x, area.y + 2.0, if is_filled { DARK } else { AMBER });
    }

    /// Only the edge of an area.
    pub fn frame(&mut self, area: Area, color: Color) {
        let Area { x, y, wide, high } = area;
        for side in [
            Area { high: 1.0, ..area },
            Area {
                y: y + high - 1.0,
                high: 1.0,
                ..area
            },
            Area { wide: 1.0, ..area },
            Area {
                x: x + wide - 1.0,
                wide: 1.0,
                ..area
            },
        ] {
            self.fill(side, color);
        }
    }

    /// Stands in for the picture of a thing without a model: the tiles it takes up.
    pub fn tiles(&mut self, kind: &str, place: Area) {
        let size = placeholders::size(kind);
        let (wide, high) = (f32::from(size.wide), f32::from(size.high));
        let tile = (place.high / high).min(place.wide / wide).min(24.0).floor();
        let [r, g, b] = placeholders::looks(kind).color;
        for x in 0..size.wide {
            for y in 0..size.high {
                let area = Area {
                    x: place.x + f32::from(x) * tile,
                    y: place.y + f32::from(y) * tile,
                    wide: (tile - 1.0).max(1.0),
                    high: (tile - 1.0).max(1.0),
                };
                self.fill(area, Color::rgb(r, g, b));
            }
        }
    }
}

/// The colour of a number.
pub fn of_number(tone: Tone) -> Color {
    match tone {
        Tone::Plain | Tone::Better => GREEN,
        Tone::Worse => RED,
    }
}

/// The colour of words that warn if they are not good.
pub fn of_words(tone: Tone) -> Color {
    match tone {
        Tone::Plain | Tone::Better => GREEN,
        Tone::Worse => AMBER,
    }
}
