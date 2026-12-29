//! The picture of the region, and what is drawn on it: where the maps are, the ways between
//! them, and which one is chosen.

use backup_sim::time::Time;
use beam::{Color, Scene};

use super::boxes::{Area, Boxes};
use super::clock;
use super::pages::Pages;
use super::screens::Screen;
use super::stash::Words;
use crate::config::constants::PICTURE_HEIGHT;
use crate::content::maps::{self, Map};

/// How large the picture is, in its texels, which are pixels of the small picture when one
/// stands before it. It is wider than most screens, whose edges cut it off.
pub const SIZE: (f32, f32) = (480.0, PICTURE_HEIGHT as f32);
/// From a dot to its name, and the top of the first row that is no place.
pub const BESIDE: f32 = 9.0;
pub const FOOT: f32 = SIZE.1 - 28.0;

const DOT: Color = Color::rgb(200, 206, 184);
const CHOSEN: Color = Color::rgb(255, 176, 72);
const WAY: Color = Color::rgb(150, 156, 136);
const DIM: Color = Color::rgb(150, 160, 138);
const SHADOW: Color = Color::rgb(4, 6, 5);

/// What is written below the name of a map that nobody can go to.
const CLOSED: &str = "NOT AVAILABLE";
/// How far a sign reaches beyond its dot, to the left and up.
const LEFT: f32 = 8.0;
const ABOVE: f32 = 9.0;
/// From one dot of a way to the next.
const APART: f32 = 6.0;
/// The dashes of the frame, and from one to the next.
const DASH: f32 = 4.0;
const DASHES: f32 = 7.0;

/// Where a place of the region is in a picture this wide.
pub fn at([x, y]: [f32; 2], width: f32) -> (f32, f32) {
    let left = (width - SIZE.0) / 2.0;
    ((left + x * SIZE.0).round(), (y * SIZE.1).round())
}

/// About how wide a name in capitals is.
pub fn wide(name: &str) -> f32 {
    name.len() as f32 * 7.0 + 3.0
}

/// What a map takes up around its dot.
fn sign(dot: (f32, f32), map: &Map) -> Area {
    let (words, high) = match map.is_open() {
        true => (wide(map.sign), 18.0),
        false => (wide(CLOSED).max(wide(map.sign)), 28.0),
    };
    Area {
        x: dot.0 - LEFT,
        y: dot.1 - ABOVE,
        wide: LEFT + BESIDE + words,
        high,
    }
}

pub struct Region {
    boxes: Boxes,
}

impl Region {
    pub fn new(scene: &Scene) -> Self {
        Self {
            boxes: Boxes::new(scene, 360),
        }
    }

    /// Draw it if that is where one is, with the clock in the corner of a picture this wide. Returns what
    /// is written beside the names.
    pub fn show(&mut self, pages: &Pages, now: Time, width: f32) -> Vec<Words> {
        self.boxes.clear();
        let mut words = Vec::new();
        if !matches!(pages.screen(), Screen::Maps(_)) {
            return words;
        }
        let maps = maps::all();
        let signs: Vec<(Area, &Map)> = maps
            .iter()
            .enumerate()
            .filter_map(|(row, map)| Some((sign(pages.dot(row)?, map), map)))
            .collect();
        for (from, map) in maps.iter().enumerate() {
            for &to in &map.roads {
                if let (Some(from), Some(to)) = (pages.dot(from), pages.dot(to)) {
                    self.way(from, to, &signs);
                }
            }
        }
        for (row, (area, map)) in signs.iter().enumerate() {
            let at = (area.x + LEFT, area.y + ABOVE);
            let chosen = pages.selected() == row;
            let color = if chosen { CHOSEN } else { DOT };
            if map.is_open() {
                self.dot(at, color);
            } else {
                self.lock(at, color);
                let mut said = Words::plain(CLOSED, (at.0 + BESIDE, at.1 + 6.0));
                said.color = DIM;
                words.push(said);
            }
            if chosen {
                self.frame(*area);
            }
        }
        words.push(clock::show(&mut self.boxes, now, width));
        words
    }

    fn fill(&mut self, (x, y): (f32, f32), wide: f32, high: f32, color: Color) {
        self.boxes.fill(Area { x, y, wide, high }, color);
    }

    /// Dots from one place to another, but not across any names.
    fn way(&mut self, from: (f32, f32), to: (f32, f32), signs: &[(Area, &Map)]) {
        let (x, y) = (to.0 - from.0, to.1 - from.1);
        let long = x.hypot(y).max(1.0);
        let dots = (long / APART).floor();
        // As much is left at one end as at the other.
        let first = (long - dots * APART) / 2.0;
        for i in 0..=dots as u32 {
            let part = (first + i as f32 * APART) / long;
            let at = ((from.0 + x * part).round(), (from.1 + y * part).round());
            if !signs.iter().any(|(area, _)| area.holds(at)) {
                self.fill((at.0, at.1 + 1.0), 2.0, 2.0, SHADOW);
                self.fill(at, 2.0, 1.0, WAY);
            }
        }
    }

    /// Round, as far as nine pixels allow.
    fn dot(&mut self, (x, y): (f32, f32), color: Color) {
        self.fill((x - 4.0, y - 3.0), 9.0, 7.0, SHADOW);
        self.fill((x - 3.0, y - 4.0), 7.0, 9.0, SHADOW);
        self.fill((x - 3.0, y - 2.0), 7.0, 5.0, color);
        self.fill((x - 2.0, y - 3.0), 5.0, 7.0, color);
    }

    fn lock(&mut self, (x, y): (f32, f32), color: Color) {
        self.fill((x - 4.0, y - 6.0), 9.0, 12.0, SHADOW);
        self.fill((x - 3.0, y - 1.0), 7.0, 6.0, color);
        self.fill((x - 2.0, y - 5.0), 5.0, 4.0, color);
        self.fill((x - 1.0, y - 4.0), 3.0, 3.0, SHADOW);
        self.fill((x, y + 1.0), 1.0, 2.0, SHADOW);
    }

    fn frame(&mut self, area: Area) {
        let Area { x, y, wide, high } = area;
        let mut along = 0.0;
        while along < wide {
            let long = DASH.min(wide - along);
            for y in [y, y + high - 1.0] {
                self.fill((x + along, y + 1.0), long, 1.0, SHADOW);
                self.fill((x + along, y), long, 1.0, CHOSEN);
            }
            along += DASHES;
        }
        let mut down = 0.0;
        while down < high {
            let long = DASH.min(high - down);
            for x in [x, x + wide - 1.0] {
                self.fill((x, y + down), 1.0, long, CHOSEN);
            }
            down += DASHES;
        }
    }
}
