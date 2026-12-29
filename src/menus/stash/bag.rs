//! The window on which one looks into a bag that is not worn. Things are dragged in and out of it, as
//! with all other tiles. It lies over them and is moved by its title.

use std::cell::Cell;

use backup_sim::stash::{Catalogue, Grid, Id, Size, Stash};

use super::layout::{Area, Open, TILE};
use super::view::LETTER;
use crate::content::placeholders;
use crate::menus::input::Input;

/// Of the title, with the cross at its end.
pub const TITLE: f32 = 12.0;
/// Around the tiles.
const EDGE: f32 = 3.0;
/// How far it may go up, below the title of the page, and down.
const ENDS: (f32, f32) = (46.0, 238.0);
/// Where it opens first: between the stash and what is in the backpack.
const OPENS: (f32, f32) = (154.0, 84.0);

thread_local! {
    /// Where it was moved to, as long as the game runs.
    static CORNER: Cell<(f32, f32)> = const { Cell::new(OPENS) };
}

/// What becomes of what the player does with the mouse.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Does {
    /// It was not meant for the window itself.
    Nothing,
    /// The window has it.
    Taken,
    Close,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Bag {
    pub id: Id,
    corner: (f32, f32),
    /// Where the pointer has hold of its title, from that corner.
    title: Option<(f32, f32)>,
    /// How wide the picture is.
    width: f32,
    room: Size,
    /// How wide its name is.
    name: f32,
}

impl Bag {
    /// None for what has no room, or is not where one could look into it.
    pub fn new(id: Id, width: f32, stash: &Stash, catalogue: &Catalogue) -> Option<Self> {
        let kind = &stash.get(id)?.item.kind;
        let room = stash.room(Grid::Inside(id), catalogue);
        (room.wide > 0).then(|| Self {
            id,
            corner: CORNER.get(),
            title: None,
            width,
            room,
            name: placeholders::looks(kind).name.len() as f32 * LETTER,
        })
    }

    /// All of it, always whole on the screen.
    pub fn area(&self) -> Area {
        let tiles = f32::from(self.room.wide) * TILE - 1.0;
        let wide = tiles.max(self.name + TITLE) + 2.0 * EDGE;
        let high = TITLE + f32::from(self.room.high) * TILE + 2.0 * EDGE - 1.0;
        let (x, y) = self.corner;
        Area {
            x: x.min(self.width - wide - 2.0).max(2.0).round(),
            y: y.min(ENDS.1 - high).max(ENDS.0).round(),
            wide,
            high,
        }
    }

    /// Where its tiles are seen.
    pub fn open(&self) -> Open {
        let area = self.area();
        // In the middle, if the name is wider.
        let tiles = f32::from(self.room.wide) * TILE - 1.0;
        let left = ((area.wide - tiles) / 2.0).round();
        Open {
            bag: self.id,
            area,
            tiles: (area.x + left, area.y + TITLE + EDGE),
        }
    }

    pub fn holds(&self, point: (f32, f32)) -> bool {
        self.area().holds(point)
    }

    pub fn cross(&self) -> Area {
        let area = self.area();
        Area {
            x: area.x + area.wide - TITLE,
            wide: TITLE,
            high: TITLE,
            ..area
        }
    }

    pub fn update(&mut self, input: &Input) -> Does {
        self.width = input.width;
        let (x, y) = input.pointer;
        if let Some((by_x, by_y)) = self.title.filter(|_| input.holding) {
            self.corner = (x - by_x, y - by_y);
            // It does not go further than it is seen to go.
            let Area { x, y, .. } = self.area();
            self.corner = (x, y);
            CORNER.set(self.corner);
            return Does::Taken;
        }
        self.title = None;
        let area = self.area();
        if !(input.click || input.context) || !area.holds(input.pointer) || y >= area.y + TITLE {
            return Does::Nothing;
        }
        if input.click && self.cross().holds(input.pointer) {
            return Does::Close;
        }
        self.title = input.click.then_some((x - area.x, y - area.y));
        Does::Taken
    }
}

/// Whether one can look into it where it is.
pub fn can_open(id: Id, stash: &Stash, catalogue: &Catalogue) -> bool {
    stash.room(Grid::Inside(id), catalogue).wide > 0
}
