use beam::{Color, Scene};

use super::Messages;
use super::layout::{NAME, PAD, PITCH, bar, corner, dialogue, note, placed, rules, said};
use super::lines::Tone;
use crate::config::constants::PICTURE_HEIGHT;
use crate::menus::boxes::{Area, Boxes};
use crate::menus::letters::width as wide;
use crate::menus::writing::Writing;

/// Over the page below.
const SHADE: Color = Color::new(0, 0, 0, 150);
const BACK: Color = Color::rgb(14, 19, 16);
const EDGE: Color = Color::rgb(168, 184, 152);
const RULE: Color = Color::rgb(52, 64, 54);
/// Behind what can be clicked, and what is chosen of that.
const RAISED: Color = Color::rgb(38, 48, 41);
const CHOSEN: Color = Color::rgb(66, 84, 70);
const PLAIN: Color = Color::rgb(208, 214, 188);
const FAINT: Color = Color::rgb(128, 142, 120);
const GOOD: Color = Color::rgb(96, 196, 104);
const ASKS: Color = Color::rgb(255, 176, 72);
const NEWS: Color = Color::rgb(232, 40, 28);

/// The most rectangles and words at once: what is seen is as high as the picture.
const BOXES: usize = 96;
const WORDS: usize = 64;
/// In a list of choices, which is drawn over the rest.
const CHOICES: usize = 4;

fn color(tone: Tone) -> Color {
    match tone {
        Tone::Title | Tone::Plain => PLAIN,
        Tone::Faint => FAINT,
        Tone::Good => GOOD,
        Tone::Asks => ASKS,
    }
}

/// Draws the button and the dialogue, over everything that was made before.
pub struct View {
    boxes: Boxes,
    writing: Writing,
    /// Over the words, too.
    above: Boxes,
    choices: Writing,
}

impl View {
    pub fn new(scene: &Scene) -> Self {
        Self {
            boxes: Boxes::new(scene, BOXES),
            writing: Writing::with(scene, WORDS),
            above: Boxes::new(scene, CHOICES + 5),
            choices: Writing::with(scene, CHOICES),
        }
    }

    pub fn show(&mut self, messages: &Messages, width: f32) {
        self.boxes.clear();
        self.above.clear();
        self.writing.clear();
        self.choices.clear();
        if messages.is_open {
            let all = Area {
                x: 0.0,
                y: 0.0,
                wide: width,
                high: PICTURE_HEIGHT as f32,
            };
            self.boxes.fill(all, SHADE);
        }
        if messages.is_there {
            self.corner(messages, width);
        }
        if messages.is_open {
            self.dialogue(messages, width);
            self.choice(messages);
        } else if let Some((lines, _)) = &messages.note {
            self.note(lines, width);
        }
    }

    /// It is seen best where nothing else of the page is as bright.
    fn note(&mut self, lines: &[String], width: f32) {
        let area = note(lines, width);
        frame(&mut self.above, area);
        for (row, line) in (0..).zip(lines) {
            let ink = if row == 0 { PLAIN } else { ASKS };
            let y = area.y + 2.0 + row as f32 * PITCH;
            self.choices.plain(line, area.x + PAD, y, ink);
        }
    }

    fn corner(&mut self, messages: &Messages, width: f32) {
        let area = corner(width);
        let is_lit = messages.is_under || messages.is_open;
        let back = if is_lit { CHOSEN } else { RAISED };
        self.boxes.fill(area, back);
        let ink = if messages.is_up { PLAIN } else { FAINT };
        self.writing.plain(NAME, area.x + 4.0, area.y, ink);
        if messages.has_news {
            self.circle(area.x + area.wide - 4.0, area.y);
        }
    }

    /// Something is new: a small red circle that begins there.
    fn circle(&mut self, x: f32, y: f32) {
        for (inward, down, high) in [(1.0, 0.0, 5.0), (0.0, 1.0, 3.0)] {
            let area = Area {
                x: x + inward,
                y: y + down,
                wide: 5.0 - 2.0 * inward,
                high,
            };
            self.boxes.fill(area, NEWS);
        }
    }

    fn dialogue(&mut self, messages: &Messages, width: f32) {
        let area = dialogue(width);
        frame(&mut self.boxes, area);
        for rule in rules(&messages.lines, width) {
            self.boxes.fill(rule, RULE);
        }
        let mut target = 0;
        let mut is_chosen = || {
            target += 1;
            messages.choice.is_none() && messages.chosen == Some(target - 1)
        };
        for one in placed(&messages.lines, messages.scroll, width) {
            let line = one.line;
            for (area, button) in one.buttons.iter().zip(&line.buttons) {
                let back = if is_chosen() { CHOSEN } else { RAISED };
                self.boxes.fill(*area, back);
                self.writing
                    .plain(&button.words, area.x + 4.0, area.y + 1.0, ASKS);
            }
            // Only as far as its buttons, which are chosen for themselves.
            if line.does.is_some() && is_chosen() {
                let wide = one.end - one.area.x;
                self.boxes.fill(Area { wide, ..one.area }, CHOSEN);
            }
            let (x, y) = (one.area.x + line.inward, one.area.y + 1.0);
            self.writing.plain(&line.words, x, y, color(line.tone));
            if line.is_news {
                self.circle(x + wide(&line.words) + 4.0, y + 2.0);
            }
            if !line.end.is_empty() {
                let x = one.end - wide(&line.end);
                self.writing.plain(&line.end, x, y, color(line.end_tone));
            }
        }
        if let Some([groove, knob]) = bar(&messages.lines, messages.scroll, width) {
            self.boxes.fill(groove, RULE);
            self.boxes.fill(knob, EDGE);
        }
        let words = match (&messages.said, messages.is_up) {
            (Some((words, _)), _) => words,
            (None, false) if messages.lines.foot.is_some() => "No connection. It is tried again",
            _ => return,
        };
        let (x, y) = said(width);
        self.writing.plain(words, x, y, ASKS);
    }

    fn choice(&mut self, messages: &Messages) {
        let Some(choice) = &messages.choice else {
            return;
        };
        let (Some(first), count) = (choice.areas.first(), choice.areas.len()) else {
            return;
        };
        let around = Area {
            x: first.x - 1.0,
            y: first.y - 1.0,
            wide: first.wide + 2.0,
            high: count as f32 * first.high + 2.0,
        };
        frame(&mut self.above, around);
        for (at, (area, (words, _))) in choice.areas.iter().zip(&choice.choices).enumerate() {
            if messages.chosen == Some(at) {
                self.above.fill(*area, CHOSEN);
            }
            self.choices.plain(words, area.x + 6.0, area.y + 1.0, PLAIN);
        }
    }
}

/// A dark panel with an edge.
fn frame(boxes: &mut Boxes, area: Area) {
    boxes.fill(area, EDGE);
    let inner = Area {
        x: area.x + 1.0,
        y: area.y + 1.0,
        wide: area.wide - 2.0,
        high: area.high - 2.0,
    };
    boxes.fill(inner, BACK);
}
