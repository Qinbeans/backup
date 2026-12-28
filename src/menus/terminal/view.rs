use backup_sim::character::Character;
use beam::{Color, Scene};

use super::closely::Closely;
use super::layout::{self, COLUMN, DETAILS, LEFT, PROMPT, RULE, TABS_TOP, WIDE};
use super::session::{START_UP, Session};
use super::{character, pictures};
use crate::content::placeholders;
use crate::content::traders::{self, MONEY};
use crate::menus::boxes::{Area, Boxes};
use crate::menus::pages::{LINE, Pages};
use crate::menus::screens::{Row, Screen, Tab, terminal};
use crate::menus::shop::Counter;
use crate::menus::writing::Writing;

pub(super) const DARK: Color = Color::rgb(6, 20, 12);
pub(super) const GREEN: Color = Color::rgb(128, 240, 144);
pub(super) const FAINT: Color = Color::rgb(80, 172, 100);
pub(super) const AMBER: Color = Color::rgb(255, 184, 64);
/// Green light behind something else.
pub(super) const SHADE: Color = Color::rgb(28, 92, 50);
const SCANLINE: Color = Color::new(0, 0, 0, 44);
const ROLL: Color = Color::new(120, 255, 150, 16);
const GLINT: Color = Color::new(255, 214, 140, 30);

/// The picture on the glass. Some of it is below the words and some above, so that has to
/// be made before them, and this after.
pub struct View {
    below: Boxes,
    above: Boxes,
}

/// Lets through what has been typed so far.
struct Typist(usize);

impl Typist {
    fn type_out<'a>(&mut self, words: &'a str) -> &'a str {
        let count = self.0.min(words.len());
        self.0 -= count;
        words.get(..count).unwrap_or(words)
    }
}

impl View {
    /// Enough for the strips of the glass and what lies on them.
    const MOST: usize = 200;
    /// And for a radar diagram.
    const RADAR: usize = 640;

    pub fn below(scene: &Scene) -> Boxes {
        Boxes::new(scene, Self::MOST + Self::RADAR)
    }

    pub fn new(scene: &Scene, below: Boxes) -> Self {
        let above = Boxes::new(scene, Self::MOST);
        Self { below, above }
    }

    pub fn clear(&mut self) {
        self.below.clear();
        self.above.clear();
    }

    /// `time`, in seconds, makes things blink and roll.
    pub fn show(
        &mut self,
        ((pages, session, counter, closely), character, money): (
            (&Pages, &Session, &Counter, &Closely),
            &Character,
            u32,
        ),
        writing: &mut Writing,
        width: f32,
        time: f32,
    ) {
        self.clear();
        writing.clear();
        if !session.here() {
            return;
        }
        let shift = layout::shift(width);
        let moved = |area: Area| Area {
            x: area.x + shift,
            ..area
        };
        let places = match session.starting() {
            None if !closely.is_open() => pictures::places(pages, counter),
            _ => Vec::new(),
        };
        for strip in layout::strips(2.0) {
            for part in layout::beside(strip, &places) {
                self.below.fill(moved(part), DARK);
            }
        }
        let left = LEFT + shift;
        let end = match session.starting() {
            Some(count) => {
                for (i, line) in START_UP.iter().take(count).enumerate() {
                    let last = i + 1 == START_UP.len();
                    let color = if last { GREEN } else { FAINT };
                    writing.plain(line, left, TABS_TOP + i as f32 * LINE, color);
                }
                (left, TABS_TOP + count as f32 * LINE)
            }
            None if closely.is_open() => {
                self.tabs(pages, writing, shift);
                closely.show(&mut self.below, writing, shift);
                writing.plain(">", left, PROMPT, GREEN);
                writing.plain("ESC back", left + 156.0, PROMPT, FAINT);
                (left + 12.0, PROMPT)
            }
            None => {
                self.page((pages, session, counter), money, writing, shift);
                match pages.screen() {
                    Screen::Terminal(Tab::Character) => {
                        character::stats(&mut self.below, writing, pages, character, shift);
                    }
                    Screen::Records => character::records(writing, pages, character, shift),
                    _ => {}
                }
                // Back stands after the prompt on a long list.
                let after = if pages.page().window > 0 { 6.0 } else { 12.0 };
                (left + after, PROMPT)
            }
        };
        if time.fract() < 0.6 {
            let (x, y) = end;
            let (wide, high) = (6.0, 9.0);
            self.below.fill(Area { x, y, wide, high }, GREEN);
        }
        self.glass(shift, time);
    }

    fn tabs(&mut self, pages: &Pages, writing: &mut Writing, shift: f32) {
        let current = pages.screen().tab();
        for tab in Tab::ALL {
            let x = layout::tab(tab).x + shift;
            if Some(tab) == current {
                writing.plain(&format!("[ {} ]", tab.name()), x, TABS_TOP, GREEN);
            } else {
                writing.plain(tab.name(), x + 12.0, TABS_TOP, FAINT);
            }
        }
        self.rule(LEFT + shift, RULE);
    }

    fn page(
        &mut self,
        (pages, session, counter): (&Pages, &Session, &Counter),
        money: u32,
        writing: &mut Writing,
        shift: f32,
    ) {
        let left = LEFT + shift;
        let open = pages.screen();
        self.tabs(pages, writing, shift);

        let mut typist = Typist(session.typed());
        for (i, line) in pages.page().lines.iter().enumerate() {
            let color = if terminal::warns(line) { AMBER } else { GREEN };
            writing.plain(typist.type_out(line), left, pages.line_top(i), color);
        }
        let traders = traders::all();
        let list = open == Screen::Terminal(Tab::Traders);
        let dealing = match open {
            Screen::Buy(index) => Some((index, "BUY")),
            Screen::Sell(index) => Some((index, "SELL")),
            _ => None,
        };
        if let Some((index, what)) = dealing {
            let who = traders.get(index).map_or("", |trader| trader.call_sign);
            let header = format!("{who}  {what}");
            writing.plain(typist.type_out(&header), left, layout::HEADER, GREEN);
            let money = format!("{money} {MONEY}");
            let x = layout::LARGE.x + shift;
            writing.plain(&money, x, layout::HEADER, AMBER);
            self.types(counter, writing, &mut typist, shift);
            if counter.offers().is_empty() {
                let nothing = "NOTHING HERE THAT I TAKE";
                writing.plain(typist.type_out(nothing), left, pages.row_top(0), AMBER);
            }
            let said = counter.said();
            let color = if terminal::warns(said) { AMBER } else { GREEN };
            writing.plain(said, left, layout::SAID, color);
        }
        // That a long list goes on.
        for (below, more) in [false, true].into_iter().zip(pages.more()) {
            if more > 0 {
                let edge = pages.edge(below);
                let arrow = if below { "v" } else { "^" };
                let words = format!("{arrow}  {more} more  {arrow}");
                writing.plain(&words, edge.x + 46.0, edge.y + 1.0, FAINT);
            }
        }
        for (area, color) in pages.bar().into_iter().flatten().zip([SHADE, GREEN]) {
            self.below.fill(area, color);
        }
        let rows = pages.page().rows.len();
        for (i, row) in pages.page().rows.iter().enumerate() {
            if !pages.shows(i) {
                continue;
            }
            let (y, chosen) = (pages.row_top(i), i == pages.selected());
            let (x, mut wide) = match (open, pages.page().window) {
                (Screen::Terminal(Tab::Character), _) => (left, character::LIST),
                (Screen::Trader(_), _) => (left, layout::LIST),
                _ => (pages.row_left(i), WIDE),
            };
            let offer = match row {
                Row::Deal(n) => counter.offers().get(*n),
                _ => None,
            };
            let words = match (row, offer) {
                (Row::Deal(_), Some(offer)) => offer.label.as_str(),
                _ => row.label(),
            };
            if let Some(offer) = offer {
                wide = layout::NAMES;
                if offer.picture.is_none() {
                    self.tiles(&offer.kind, layout::small(y), shift);
                }
            } else if pages.page().window > 0 && i + 1 == rows {
                // Back, beside the prompt.
                wide = 36.0;
            }
            // What fits nothing that the player has is there, but does not call out.
            let buys = matches!(dealing, Some((_, "BUY")));
            let is_of_use = offer.is_none_or(|offer| offer.fits != Some(false));
            let mut color = if buys && !is_of_use { FAINT } else { GREEN };
            if chosen {
                // Dark on light, as such computers did it.
                let high = LINE - 1.0;
                self.below.fill(
                    Area {
                        x: x - 4.0,
                        y,
                        wide,
                        high,
                    },
                    GREEN,
                );
                color = DARK;
            }
            let y = y + 2.0;
            writing.plain(typist.type_out(words), x, y, color);
            if let Some(trader) = traders.get(i).filter(|_| list) {
                let words = typist.type_out(trader.deals_in);
                let color = if chosen { DARK } else { FAINT };
                writing.plain(words, COLUMN + shift, y, color);
            }
        }
        // Who is on the line, on the list of them and on their own pages.
        let speaker = match open {
            Screen::Terminal(Tab::Traders) => Some(pages.selected()),
            Screen::Trader(index) => Some(index),
            _ => None,
        };
        if let Some(speaker) = speaker {
            self.rule(left, DETAILS - 4.0);
            let trader = traders.get(speaker);
            let beside = match trader {
                Some(_) => left + layout::FACE.wide + 8.0,
                None => left,
            };
            let says = trader.map_or(["Hang up.", ""], |trader| trader.says);
            for (i, line) in says.into_iter().enumerate() {
                let y = DETAILS + 2.0 + i as f32 * LINE;
                writing.plain(typist.type_out(line), beside, y, FAINT);
            }
        }
        if let Some(offer) = pictures::chosen(pages, counter) {
            if offer.picture.is_none() {
                self.tiles(&offer.kind, layout::LARGE, shift);
            }
            let about = offer.about.iter().enumerate();
            let about = about.filter(|(_, line)| !line.is_empty());
            for (row, (i, line)) in about.enumerate() {
                let y = layout::ABOUT + row as f32 * LINE;
                let warns = i == 3 && offer.fits == Some(false);
                let color = if warns { AMBER } else { GREEN };
                writing.plain(line, layout::LARGE.x + shift, y, color);
            }
        }
        writing.plain(">", left, PROMPT, GREEN);
        let (x, keys) = match dealing {
            // It has to end on the glass, and leaves just enough room for Back.
            Some(_) if !counter.types().0.is_empty() => (58.0, "A D types F details ESC back"),
            Some(_) if !counter.offers().is_empty() => (90.0, "F details  ESC back"),
            _ => (90.0, "Q E tabs   ESC back"),
        };
        writing.plain(keys, left + x, PROMPT, FAINT);
    }

    /// The types of things on a list, with a line below the one that is shown.
    fn types(&mut self, counter: &Counter, writing: &mut Writing, typist: &mut Typist, shift: f32) {
        let (names, chosen) = counter.types();
        let types = layout::types(&names, chosen);
        for (i, area) in types.names {
            let (x, y) = (area.x + shift, layout::TYPES);
            let color = if i == chosen { GREEN } else { FAINT };
            let words = typist.type_out(names[i]);
            writing.plain(words, x, y, color);
            if i == chosen {
                let wide = area.wide - layout::APART;
                let high = 1.0;
                let y = y + 10.0;
                self.below.fill(Area { x, y, wide, high }, GREEN);
            }
        }
        for (arrow, area) in [("<", types.before), (">", types.next)] {
            if let Some(area) = area {
                let x = area.x + shift + if arrow == "<" { 4.0 } else { 0.0 };
                writing.plain(arrow, x, layout::TYPES, GREEN);
            }
        }
    }

    /// Stands in for the picture of a thing without a model: the tiles it takes up.
    fn tiles(&mut self, kind: &str, place: Area, shift: f32) {
        let size = placeholders::size(kind);
        let (wide, high) = (f32::from(size.wide), f32::from(size.high));
        let tile = (place.high / high).min(place.wide / wide).min(24.0).floor();
        let [r, g, b] = placeholders::looks(kind).color;
        for x in 0..size.wide {
            for y in 0..size.high {
                let area = Area {
                    x: shift + place.x + f32::from(x) * tile,
                    y: place.y + f32::from(y) * tile,
                    wide: (tile - 1.0).max(1.0),
                    high: (tile - 1.0).max(1.0),
                };
                self.below.fill(area, Color::rgb(r, g, b));
            }
        }
    }

    fn rule(&mut self, x: f32, y: f32) {
        let (wide, high) = (WIDE - 8.0, 1.0);
        self.below.fill(Area { x, y, wide, high }, FAINT);
    }

    /// What lies over the words: scanlines, a slow band of light, and the lamp in the glass.
    fn glass(&mut self, shift: f32, time: f32) {
        let band = (time * 0.13).fract() * 260.0;
        for strip in layout::strips(2.0) {
            let x = strip.x + shift;
            let high = 1.0;
            self.above.fill(Area { x, high, ..strip }, SCANLINE);
        }
        for strip in layout::strips(14.0) {
            if (0.0..14.0).contains(&(band - strip.y)) {
                let x = strip.x + shift;
                self.above.fill(Area { x, ..strip }, ROLL);
            }
        }
        for (x, y, wide) in [
            (240.0, 31.0, 22.0),
            (246.0, 34.0, 22.0),
            (252.0, 37.0, 19.0),
            (258.0, 40.0, 14.0),
            (263.0, 43.0, 9.0),
        ] {
            let (x, high) = (x + shift, 3.0);
            self.above.fill(Area { x, y, wide, high }, GLINT);
        }
    }
}
