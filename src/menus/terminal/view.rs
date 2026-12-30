use backup_sim::character::Character;
use beam::{Color, Scene};

use super::character::{self, Mirror};
use super::closely::Closely;
use super::layout::{self, FOOT, TABS_TOP};
use super::pen::{AMBER, DARK, FAINT, GREEN, Pen};
use super::points::Points;
use super::session::{START_UP, Session};
use super::{desk, foot, market, people, pictures};
use crate::content::looks::Looks;
use crate::content::traders::MONEY;
use crate::menus::boxes::{Area, Boxes};
use crate::menus::input::Input;
use crate::menus::pages::{LINE, Pages};
use crate::menus::screens::{Screen, Tab, terminal};
use crate::menus::shop::Counter;
use crate::menus::writing::Writing;

const SCANLINE: Color = Color::new(0, 0, 0, 44);
const ROLL: Color = Color::new(120, 255, 150, 16);
const GLINT: Color = Color::new(255, 214, 140, 30);

/// Everything that decides what is on the glass.
#[derive(Clone, Copy)]
pub struct Seen<'a> {
    pub pages: &'a Pages,
    pub session: &'a Session,
    pub counter: &'a Counter,
    pub closely: &'a Closely,
    pub points: &'a Points,
    pub mirror: &'a Mirror,
    /// What the player looks like.
    pub looks: Looks,
}

/// The picture on the glass. Some of it is below the words and some above, so that has to
/// be made before them, and this after.
pub struct View {
    below: Boxes,
    above: Boxes,
}

/// A click on words that stand for a key is as good as that key. Returns the type on a trader's list
/// that was clicked.
pub fn clicks(seen: Seen, input: &mut Input) -> Option<usize> {
    let Seen {
        pages,
        counter,
        mirror,
        ..
    } = seen;
    if !input.click || !pages.screen().in_terminal() || mirror.is_close() {
        return None;
    }
    let (x, y) = input.pointer;
    let at = (x - layout::shift(input.width), y);
    let in_details = seen.closely.is_open();
    foot::click(&foot::hints(seen), at, input);
    if in_details {
        return None;
    }
    character::click(seen, at, input);
    desk::click(pages, counter, at, input)
}

impl View {
    /// Enough for the strips of the glass, which pictures divide, and what lies on them.
    const MOST: usize = 480;
    /// And for a radar diagram.
    const RADAR: usize = 640;

    pub fn below(scene: &Scene) -> Boxes {
        Boxes::new(scene, Self::MOST + Self::RADAR)
    }

    pub fn new(scene: &Scene, below: Boxes) -> Self {
        // One for each strip and for the band of light.
        let above = Boxes::new(scene, 160);
        Self { below, above }
    }

    pub fn clear(&mut self) {
        self.below.clear();
        self.above.clear();
    }

    /// `help` is what the chosen trader asks for, or has for the player's guns. `time`, in seconds, makes things
    /// blink and roll.
    pub fn show(
        &mut self,
        seen: Seen,
        (character, money, help): (&Character, u32, &[String]),
        writing: &mut Writing,
        width: f32,
        time: f32,
    ) {
        self.clear();
        writing.clear();
        let Seen {
            pages,
            session,
            counter,
            closely,
            mirror,
            ..
        } = seen;
        if !session.here() {
            return;
        }
        let shift = layout::shift(width);
        let places = match session.starting() {
            None => pictures::places(seen),
            Some(_) => Vec::new(),
        };
        let mut pen = Pen {
            boxes: &mut self.below,
            writing,
            shift,
            typed: session.typed(),
        };
        for strip in layout::strips(2.0) {
            for part in layout::beside(strip, &places) {
                pen.fill(part, DARK);
            }
        }
        // The panel with the figure is over all but the tabs.
        if session.starting().is_none() && mirror.is_close() {
            tabs(&mut pen, pages, money);
            return self.glass(shift, time, layout::RULE);
        }
        let end = if let Some(count) = session.starting() {
            for (i, line) in START_UP.iter().take(count).enumerate() {
                let last = i + 1 == START_UP.len();
                let color = if last { GREEN } else { FAINT };
                let y = TABS_TOP + i as f32 * LINE;
                pen.write(line, layout::FOOT_LEFT, y, color);
            }
            (layout::FOOT_LEFT, TABS_TOP + count as f32 * LINE)
        } else {
            tabs(&mut pen, pages, money);
            match pages.screen() {
                _ if closely.is_open() => closely.show(&mut pen, pages, counter),
                Screen::Terminal(Tab::Traders) => {
                    people::show(&mut pen, pages, character.stats().charms(), help);
                }
                Screen::Terminal(Tab::Market) => market::show(&mut pen, pages, counter),
                screen if screen.is_list() => {
                    desk::show(&mut pen, pages, counter, closely.known(), money);
                }
                screen => match screen.section() {
                    Some(section) => character::show(&mut pen, section, seen, character),
                    None => lines(&mut pen, pages),
                },
            }
            let hints = foot::hints(seen);
            (foot::show(&mut pen, &hints) + 3.0, FOOT)
        };
        if time.fract() < 0.6 {
            let ((x, y), wide, high) = (end, 6.0, 9.0);
            pen.fill(Area { x, y, wide, high }, GREEN);
        }
        self.glass(shift, time, f32::MAX);
    }

    /// What lies over the words: scanlines, a slow band of light, and the lamp in the glass. All of it
    /// ends at `bottom`.
    fn glass(&mut self, shift: f32, time: f32, bottom: f32) {
        let band = (time * 0.13).fract() * 260.0;
        for strip in layout::strips(2.0).filter(|strip| strip.y < bottom) {
            let x = strip.x + shift;
            let high = 1.0;
            self.above.fill(Area { x, high, ..strip }, SCANLINE);
        }
        for strip in layout::strips(14.0).filter(|strip| strip.y < bottom) {
            if (0.0..14.0).contains(&(band - strip.y)) {
                let x = strip.x + shift;
                self.above.fill(Area { x, ..strip }, ROLL);
            }
        }
        // Above the tabs, where the glass bends.
        for (x, y, wide) in [
            (258.0, 15.0, 22.0),
            (266.0, 18.0, 22.0),
            (274.0, 21.0, 18.0),
        ] {
            let (x, high) = (x + shift, 3.0);
            self.above.fill(Area { x, y, wide, high }, GLINT);
        }
    }
}

/// The tabs, between the keys that change them, and how much money there is.
fn tabs(pen: &mut Pen, pages: &Pages, money: u32) {
    let current = pages.screen().tab();
    pen.write("Q", layout::BEFORE_TABS, TABS_TOP, FAINT);
    for tab in Tab::ALL {
        let x = layout::tab(tab).x;
        if Some(tab) == current {
            pen.write(&layout::open_tab(tab), x, TABS_TOP, GREEN);
        } else {
            pen.write(tab.name(), x + 7.0, TABS_TOP, FAINT);
        }
    }
    pen.write("E", layout::after_tabs(), TABS_TOP, FAINT);
    pen.write_to(&format!("{money} {MONEY}"), layout::MONEY, TABS_TOP, AMBER);
    pen.rule(layout::RULE, FAINT);
}

/// The lines of a page on which there is nothing to choose.
fn lines(pen: &mut Pen, pages: &Pages) {
    let left = pages.page().body.0;
    for (i, line) in pages.page().lines.iter().enumerate() {
        let color = if terminal::warns(line) { AMBER } else { GREEN };
        pen.type_out(line, left, pages.line_top(i), color);
    }
}
