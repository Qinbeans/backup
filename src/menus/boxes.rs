use beam::{Button, Color, Padding, Scene, Vector2};

use crate::logging::events;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub x: f32,
    pub y: f32,
    pub wide: f32,
    pub high: f32,
}

impl Area {
    pub fn holds(&self, (x, y): (f32, f32)) -> bool {
        (self.x..self.x + self.wide).contains(&x) && (self.y..self.y + self.high).contains(&y)
    }

    /// Whether they have anything in common.
    pub fn meets(&self, other: Self) -> bool {
        let across = self.x < other.x + other.wide && other.x < self.x + self.wide;
        across && self.y < other.y + other.high && other.y < self.y + self.high
    }
}

/// What rectangles can be drawn with.
pub trait Fill {
    fn fill(&mut self, area: Area, color: Color);
}

impl Fill for Boxes {
    fn fill(&mut self, area: Area, color: Color) {
        self.draw(area, color, "", color);
    }
}

/// Rectangles, made once and moved to wherever they are needed. They are buttons, but only
/// for how they are drawn: a rectangle of beam's own changes colour under the mouse.
pub struct Boxes {
    boxes: Vec<Button>,
    used: usize,
    /// Whether there were too few before. That is only logged once.
    ran_out: bool,
}

impl Boxes {
    pub fn new(scene: &Scene, most: usize) -> Self {
        let (none, zero) = (Color::default(), Vector2::default());
        let make = |_| {
            let pad = Padding::default();
            let made = Button::new("", 10.0, 1.0, zero, zero, pad, none, none, none, none);
            made.set_active(false);
            scene.add(&made);
            made
        };
        Self {
            boxes: (0..most).map(make).collect(),
            used: 0,
            ran_out: false,
        }
    }

    pub fn clear(&mut self) {
        for made in &self.boxes {
            made.set_active(false);
        }
        self.used = 0;
    }

    pub fn draw(&mut self, area: Area, color: Color, words: &str, ink: Color) {
        let Some(made) = self.boxes.get(self.used) else {
            if !std::mem::replace(&mut self.ran_out, true) {
                tracing::warn!(event = events::BOXES_RAN_OUT, most = self.boxes.len());
            }
            return;
        };
        self.used += 1;
        made.set_position(Vector2::new(area.x, area.y));
        made.set_size(Vector2::new(area.wide, area.high));
        made.set_bg_color(color);
        made.set_bg_hover_color(color);
        made.set_fg_color(ink);
        made.set_fg_hover_color(ink);
        made.set_text(words);
        made.set_active(true);
    }

    pub fn fill(&mut self, area: Area, color: Color) {
        self.draw(area, color, "", color);
    }
}
