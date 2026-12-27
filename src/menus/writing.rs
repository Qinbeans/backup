use beam::{Color, Scene, Text};

use super::pages::{LEFT, LINE, Pages, VALUES};
use super::screens::Screen;
use crate::config::constants::PICTURE_HEIGHT;
use crate::config::settings::Settings;

const PLAIN: Color = Color::rgb(208, 214, 188);
const CHOSEN: Color = Color::rgb(255, 176, 72);
const DIM: Color = Color::rgb(168, 184, 152);
const SHADOW: Color = Color::rgb(4, 6, 5);

/// raylib's own letters are 10 pixels high, and only sharp at multiples of that.
const SMALL: f32 = 10.0;
const LARGE: f32 = 20.0;

/// The words of a menu. Its nodes are made once, and moved to wherever they are needed.
pub struct Writing {
    /// Each with its shadow, which is drawn first.
    texts: Vec<[Text; 2]>,
    used: usize,
}

impl Writing {
    /// Enough for the fullest screen.
    const MOST: usize = 48;

    pub fn new(scene: &Scene) -> Self {
        let text = || {
            let text = Text::new("", 0.0, 0.0);
            text.set_active(false);
            scene.add(&text);
            text
        };
        Self {
            texts: (0..Self::MOST).map(|_| [text(), text()]).collect(),
            used: 0,
        }
    }

    pub fn clear(&mut self) {
        for text in self.texts.iter().flatten() {
            text.set_active(false);
        }
        self.used = 0;
    }

    fn write(&mut self, words: &str, x: f32, y: f32, size: f32, color: Color) {
        let texts = &self.texts[self.used];
        self.used += 1;
        for (text, (away, color)) in texts.iter().zip([(size / SMALL, SHADOW), (0.0, color)]) {
            text.set_text(words);
            text.set_position(x + away, y + away);
            text.set_font_size(size);
            text.set_font_spacing(size / SMALL);
            text.set_color(color);
            text.set_active(true);
        }
    }

    /// Only these words, low on the left.
    pub fn say(&mut self, words: &str) {
        self.clear();
        self.write(words, LEFT, PICTURE_HEIGHT as f32 - 24.0, SMALL, PLAIN);
    }

    /// Small words without a shadow.
    pub fn plain(&mut self, words: &str, x: f32, y: f32, color: Color) {
        self.write(words, x, y, SMALL, color);
        self.texts[self.used - 1][0].set_active(false);
    }

    /// Write down what is open. `time`, in seconds, makes things blink.
    pub fn show(&mut self, pages: &Pages, settings: &Settings, time: f32) {
        self.clear();
        let page = pages.page();
        let (large, top) = match pages.screen() {
            Screen::Title => (LARGE * 2.0, page.title_top - 8.0),
            _ => (LARGE, page.title_top),
        };
        let left = pages.left();
        self.write(page.title, LEFT.min(left), top, large, PLAIN);
        let blink = pages.screen() == Screen::Title && time.fract() > 0.6;
        for (i, line) in page.lines.iter().enumerate().filter(|_| !blink) {
            let color = match pages.screen() {
                Screen::Title => PLAIN,
                Screen::Wip(_) if i == 0 => CHOSEN,
                _ => DIM,
            };
            self.write(line, left, pages.line_top(i), SMALL, color);
        }
        for (i, row) in page.rows.iter().enumerate() {
            let y = pages.row_top(i) + (LINE - SMALL) / 2.0;
            let chosen = i == pages.selected();
            let color = if chosen { CHOSEN } else { PLAIN };
            if chosen {
                self.write(">", left - 10.0, y, SMALL, color);
            }
            self.write(row.label(), left, y, SMALL, color);
            if let Some(value) = row.value(settings) {
                let value = if chosen {
                    format!("< {value} >")
                } else {
                    value
                };
                let x = if chosen { VALUES - 10.0 } else { VALUES };
                self.write(&value, x, y, SMALL, color);
            }
        }
    }
}
