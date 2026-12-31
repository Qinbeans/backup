use beam::{Color, Scene, Text};

use super::boxes::{Area, Boxes};
use super::pages::{LEFT, LINE, Pages, SLIDER, VALUES};
use super::screens::{Row, Screen};
use super::stash::REFUSAL;
use crate::config::constants::PICTURE_HEIGHT;
use crate::config::release;
use crate::config::settings::Settings;

const PLAIN: Color = Color::rgb(208, 214, 188);
const CHOSEN: Color = Color::rgb(255, 176, 72);
const DIM: Color = Color::rgb(168, 184, 152);
/// Of a setting that changes nothing now.
const IDLE: Color = Color::rgb(100, 108, 92);
const SHADOW: Color = Color::rgb(4, 6, 5);
/// The part of a slider that is not filled.
const GROOVE: Color = Color::rgb(52, 60, 48);

/// raylib's own letters are 10 pixels high, and only sharp at multiples of that.
const SMALL: f32 = 10.0;
const LARGE: f32 = 20.0;
/// Where the distance of a scope stands, still within its glass.
const RANGE_AT: f32 = PICTURE_HEIGHT as f32 * 0.8;

/// The words of a menu. Its nodes are made once, and moved to wherever they are needed.
pub struct Writing {
    /// Each with its shadow, which is drawn first.
    texts: Vec<[Text; 2]>,
    used: usize,
    sliders: Boxes,
    /// In the corner, whatever else is there.
    fps: [Text; 2],
    /// How far off a scope is set, in its glass.
    range: [Text; 2],
    /// How many are left to kill, in the corner.
    kills: [Text; 2],
}

/// Write something small with its shadow there, or nothing.
fn put(texts: &[Text; 2], words: &str, (x, y): (f32, f32), color: Color) {
    for (text, (away, color)) in texts.iter().zip([(1.0, SHADOW), (0.0, color)]) {
        text.set_text(words);
        text.set_position(x.round() + away, y + away);
        text.set_font_size(SMALL);
        text.set_font_spacing(1.0);
        text.set_color(color);
        text.set_active(!words.is_empty());
    }
}

impl Writing {
    /// Enough for the fullest screen.
    const MOST: usize = 96;

    pub fn new(scene: &Scene) -> Self {
        Self::with(scene, Self::MOST)
    }

    /// The same with room for so many words.
    pub fn with(scene: &Scene, most: usize) -> Self {
        // Before the words, which are drawn over them.
        let sliders = Boxes::new(scene, 4 * 3);
        let text = || {
            let text = Text::new("", 0.0, 0.0);
            text.set_active(false);
            scene.add(&text);
            text
        };
        Self {
            texts: (0..most).map(|_| [text(), text()]).collect(),
            fps: [text(), text()],
            range: [text(), text()],
            kills: [text(), text()],
            used: 0,
            sliders,
        }
    }

    pub fn clear(&mut self) {
        for text in self.texts.iter().flatten() {
            text.set_active(false);
        }
        self.used = 0;
        self.sliders.clear();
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

    /// Tell how many pictures there are in a second, in the corner of one this wide.
    pub fn fps(&self, fps: Option<u32>, width: f32) {
        let words = fps.map(|fps| format!("{fps} FPS")).unwrap_or_default();
        let x = width - words.len() as f32 * 6.5 - 4.0;
        put(&self.fps, &words, (x, 3.0), DIM);
    }

    /// Tell how many the player still has to kill, below that.
    pub fn kills_left(&self, left: Option<u16>, width: f32) {
        let words = left.map(|left| format!("{left} to kill"));
        let words = words.unwrap_or_default();
        let x = width - words.len() as f32 * 6.5 - 4.0;
        put(&self.kills, &words, (x, 15.0), PLAIN);
    }

    /// Tell for how many metres a scope is set, low in the glass in the middle of a picture this
    /// wide. One that measures them `is_lost` while it finds nothing.
    pub fn range(&self, metres: Option<u16>, is_lost: bool, width: f32) {
        let found = if is_lost { "--- " } else { "" };
        let words = metres.map(|metres| format!("{found}{metres} m"));
        let words = words.unwrap_or_default();
        let x = width / 2.0 - words.len() as f32 * 3.0;
        put(&self.range, &words, (x, RANGE_AT), PLAIN);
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

    /// A bar filled as far as `share`, with a knob there.
    fn slider(&mut self, y: f32, share: f32, color: Color) {
        let along = (SLIDER * share).round();
        let mut fill = |x, y, wide, high, color| {
            self.sliders.fill(Area { x, y, wide, high }, color);
        };
        fill(VALUES - 1.0, y + 2.0, SLIDER + 2.0, 6.0, SHADOW);
        fill(VALUES, y + 3.0, SLIDER, 4.0, GROOVE);
        if along > 0.0 {
            fill(VALUES, y + 3.0, along, 4.0, color);
        }
        fill(VALUES + along - 2.0, y, 4.0, 10.0, color);
    }

    /// A bar near the foot of a picture this wide, filled as far as `share`.
    pub fn progress(&mut self, share: f32, width: f32) {
        let (y, wide) = (PICTURE_HEIGHT as f32 - 14.0, width - 2.0 * LEFT);
        let mut fill = |x, y, wide, high, color| {
            self.sliders.fill(Area { x, y, wide, high }, color);
        };
        fill(LEFT - 1.0, y - 1.0, wide + 2.0, 5.0, SHADOW);
        fill(LEFT, y, wide, 3.0, GROOVE);
        fill(LEFT, y, (wide * share).round().max(1.0), 3.0, CHOSEN);
    }

    /// Write down what is open. `time`, in seconds, makes things blink.
    pub fn show(&mut self, pages: &Pages, settings: &Settings, time: f32) {
        self.clear();
        let page = pages.page();
        let (large, top) = match pages.screen() {
            Screen::Title => (LARGE * 2.0, page.title_top - 8.0),
            _ => (LARGE, page.title_top),
        };
        let about_keys = pages.about_keys(&settings.keys);
        let left = pages.left();
        self.write(page.title, LEFT.min(left), top, large, PLAIN);
        let blink = pages.screen() == Screen::Title && time.fract() > 0.6;
        for (i, line) in page.lines.iter().enumerate().filter(|_| !blink) {
            let color = match pages.screen() {
                Screen::Title => PLAIN,
                Screen::Wip(_) | Screen::Apart(_) if i == 0 => CHOSEN,
                _ if i >= page.warns_from => REFUSAL,
                _ => DIM,
            };
            let line = match &about_keys {
                Some(line) => line.clone(),
                None => settings.keys.fill(line),
            };
            self.write(&line, left, pages.line_top(i), SMALL, color);
        }
        if pages.screen() == Screen::Title {
            let foot = PICTURE_HEIGHT as f32 - 20.0;
            self.write(release::title(), left, foot, SMALL, DIM);
        }
        for (i, row) in page.rows.iter().enumerate() {
            let y = pages.row_top(i) + (LINE - SMALL) / 2.0;
            let chosen = i == pages.selected();
            let shut = pages.why_shut(i);
            let color = match row {
                _ if shut.is_some() => DIM,
                _ if chosen => CHOSEN,
                Row::Adjust(setting) if setting.is_idle(settings) => IDLE,
                _ => PLAIN,
            };
            // Those in the region have a frame.
            let left = pages.row_left(i);
            if chosen && pages.dot(i).is_none() {
                self.write(">", left - 10.0, y, SMALL, color);
            }
            self.write(row.label(), left, y, SMALL, color);
            if let Some(why) = shut {
                let x = left + row.label().len() as f32 * 6.5 + 12.0;
                self.write(why, x, y, SMALL, DIM);
            }
            if let Row::Slide(setting) = row {
                let share = setting.share(settings).unwrap_or_default();
                self.slider(y, share, color);
                let x = VALUES + SLIDER + 12.0;
                self.write(&setting.value(settings), x, y, SMALL, color);
            } else if let Row::Bind(action) = row {
                let words = match pages.waiting() {
                    Some(waiting) if waiting == *action && time.fract() < 0.6 => "...".into(),
                    Some(waiting) if waiting == *action => String::new(),
                    _ => settings.keys.name(*action),
                };
                self.write(&words, VALUES, y, SMALL, color);
            } else if let Some(value) = row.value(settings) {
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
