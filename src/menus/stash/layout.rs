//! Where everything on the stash screen is, in pixels of the small picture. It fits in 320
//! by 240, which is the narrowest there is.

use backup_sim::stash::{Catalogue, Grid, Id, Place, Size, Slot, Stash};

use super::letters;
use crate::content::pack::SIDES;
use crate::content::placeholders::STASH_SIZE;
pub use crate::menus::boxes::Area;

pub const TILE: f32 = 13.0;

pub const GRIDS: [Grid; 3] = [Grid::Stash, Grid::Backpack, Grid::Vest];

/// So many rows of the stash are on the screen at once.
pub const ROWS: u8 = STASH_SIZE.high;

/// What is seen of all that there is.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Seen {
    /// The thing whose places are shown.
    pub selected: Option<Id>,
    /// The first row of the stash that is on the screen.
    pub top: u8,
    /// The bag that somebody looks into.
    pub open: Option<Open>,
}

/// The window of a bag, over all other tiles.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Open {
    pub bag: Id,
    pub area: Area,
    /// The top left corner of its own tiles.
    pub tiles: (f32, f32),
}

impl Seen {
    /// The top left corner of a grid, if that is on the screen.
    pub fn corner(&self, name: Grid) -> Option<(f32, f32)> {
        match name {
            Grid::Inside(bag) => {
                let open = self.open.filter(|open| open.bag == bag);
                open.map(|open| open.tiles)
            }
            _ => Some(grid(name)),
        }
    }

    /// Whether the window of a bag is over something at this place.
    pub fn hides(&self, place: Place, area: Area) -> bool {
        let is_in = matches!(
            place,
            Place::Tiles {
                grid: Grid::Inside(_),
                ..
            }
        );
        !is_in && self.open.is_some_and(|open| open.area.meets(area))
    }
}

/// Where the tiles of the stash are seen.
pub fn window() -> Area {
    let (x, y) = grid(Grid::Stash);
    Area {
        x,
        y,
        wide: f32::from(STASH_SIZE.wide) * TILE,
        high: f32::from(ROWS) * TILE,
    }
}

/// The last row that can be the first on the screen, of a stash with so many.
pub fn last_top(rows: u8) -> u8 {
    rows.saturating_sub(ROWS)
}

/// The bar beside a stash that is higher than the screen, and the part of it that tells which
/// rows are seen.
pub fn bar(rows: u8, top: u8) -> Option<[Area; 2]> {
    let last = last_top(rows);
    if last == 0 {
        return None;
    }
    let window = window();
    let groove = Area {
        x: window.x + window.wide + 3.0,
        wide: 4.0,
        ..window
    };
    let high = (groove.high * f32::from(ROWS) / f32::from(rows)).round();
    let along = f32::from(top.min(last)) / f32::from(last);
    let knob = Area {
        y: groove.y + ((groove.high - high) * along).round(),
        high,
        ..groove
    };
    Some([groove, knob])
}

/// The first row on the screen if the middle of the bar is moved to this height.
pub fn top_at(y: f32, rows: u8) -> u8 {
    let Some([groove, knob]) = bar(rows, 0) else {
        return 0;
    };
    let along = (y - groove.y - knob.high / 2.0) / (groove.high - knob.high);
    (along.clamp(0.0, 1.0) * f32::from(last_top(rows))).round() as u8
}

/// The top left corner of a grid that has its own place on the screen.
pub fn grid(grid: Grid) -> (f32, f32) {
    match grid {
        Grid::Stash | Grid::Inside(_) => (14.0, 48.0),
        Grid::Backpack => (252.0, 48.0),
        Grid::Vest => (205.0, 206.0),
    }
}

/// A place for something worn, and what is written in it.
pub fn slot(slot: Slot) -> (Area, &'static str) {
    let (x, y, wide, high, name) = match slot {
        Slot::FirstWeapon => (160.0, 48.0, 5.0, 2.0, "Weapon"),
        Slot::SecondWeapon => (160.0, 80.0, 5.0, 2.0, "Weapon"),
        Slot::Helmet => (160.0, 112.0, 3.0, 3.0, "Head"),
        Slot::Vest => (205.0, 112.0, 3.0, 3.0, "Vest"),
        Slot::Backpack => (160.0, 157.0, 3.0, 3.0, "Pack"),
        Slot::Container => (205.0, 157.0, 3.0, 3.0, "Box"),
        Slot::Gloves => (160.0, 202.0, 3.0, 2.0, "Hands"),
    };
    let area = Area {
        x,
        y,
        wide: wide * TILE,
        high: high * TILE,
    };
    (area, name)
}

/// Where the name of the selected carrier is, and under it the places of its plates.
pub const SELECTED: (f32, f32) = (252.0, 181.0);
pub const MOST_PLATES: usize = SIDES.len();
/// What there is room for on the screen.
pub const LARGEST_PACK: Size = Size::new(5, 10);
pub const LARGEST_POCKETS: Size = Size::new(3, 2);

/// The place of a plate in what carries it, as large as the plate. Its name is over it, and the
/// front is on the left.
pub fn plate(at: u8) -> Area {
    let size = 2.0 * TILE;
    Area {
        x: SELECTED.0 + f32::from(1 - at.min(1)) * (size + 6.0),
        y: SELECTED.1 + 21.0,
        wide: size,
        high: size,
    }
}

/// Where the small name of an area is.
pub fn name_over(area: Area) -> (f32, f32) {
    (area.x, area.y - letters::HIGH - 2.0)
}

/// What a thing would cover on the screen at a place, as far as it is seen. Of what is on others
/// only plates are seen, if what carries them is selected.
pub fn area(
    id: Id,
    place: Place,
    seen: Seen,
    stash: &Stash,
    catalogue: &Catalogue,
) -> Option<Area> {
    let whole = whole(id, place, seen, stash, catalogue)?;
    if !matches!(place, Place::Tiles { grid, .. } if grid == Grid::Stash) {
        return Some(whole);
    }
    let window = window();
    let top = whole.y.max(window.y);
    let bottom = (whole.y + whole.high).min(window.y + window.high);
    (top < bottom).then_some(Area {
        y: top,
        high: bottom - top,
        ..whole
    })
}

/// The same with what is above or below the rows of the stash that are on the screen.
pub fn whole(
    id: Id,
    place: Place,
    seen: Seen,
    stash: &Stash,
    catalogue: &Catalogue,
) -> Option<Area> {
    let size = stash.size(id, catalogue)?;
    Some(match place {
        Place::Worn(place) => slot(place).0,
        // What can be worn down and is on something is a plate.
        Place::Fitted { to, at } if seen.selected == Some(to) => {
            catalogue.lasts(&stash.get(id)?.item)?;
            plate(at)
        }
        Place::Fitted { .. } => return None,
        Place::Tiles {
            grid: name,
            x,
            y,
            turned,
        } => {
            let (left, top) = seen.corner(name)?;
            let above = if name == Grid::Stash { seen.top } else { 0 };
            let size = size.turned(turned);
            Area {
                x: left + f32::from(x) * TILE,
                y: top + (f32::from(y) - f32::from(above)) * TILE,
                wide: f32::from(size.wide) * TILE,
                high: f32::from(size.high) * TILE,
            }
        }
    })
}

/// The tile of a grid at a point, if there is one.
fn tile(name: Grid, room: Size, seen: Seen, (x, y): (f32, f32)) -> Option<(u8, u8)> {
    let (left, top) = seen.corner(name)?;
    let tile = |at: f32, count: u8| {
        let tile = (at / TILE).floor();
        (0.0..f32::from(count))
            .contains(&tile)
            .then_some(tile as u8)
    };
    let (above, most) = match name {
        Grid::Stash => (seen.top, ROWS),
        _ => (0, u8::MAX),
    };
    let high = room.high.saturating_sub(above).min(most);
    Some((tile(x - left, room.wide)?, above + tile(y - top, high)?))
}

/// Where a thing would go if it were let go of at a point. `held_by` is the tile of the
/// thing itself that the pointer holds.
pub fn place(
    point: (f32, f32),
    held_by: (u8, u8),
    turned: bool,
    seen: Seen,
    stash: &Stash,
    catalogue: &Catalogue,
) -> Option<Place> {
    let on = |grid| {
        let (x, y) = tile(grid, stash.room(grid, catalogue), seen, point)?;
        // Held near its end at the edge of the grid, it goes as far as there are tiles.
        Some(Place::Tiles {
            grid,
            x: x.saturating_sub(held_by.0),
            y: y.saturating_sub(held_by.1),
            turned,
        })
    };
    if let Some(open) = seen.open.filter(|open| open.area.holds(point)) {
        // Never what is behind the window.
        return on(Grid::Inside(open.bag));
    }
    if let Some(slot) = Slot::ALL.into_iter().find(|s| slot(*s).0.holds(point)) {
        return Some(Place::Worn(slot));
    }
    GRIDS.into_iter().find_map(on)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::constants::PICTURE_HEIGHT;

    #[test]
    fn all_plates_are_on_the_screen() {
        for at in 0..MOST_PLATES as u8 {
            let area = plate(at);
            assert!(area.x + area.wide < 320.0);
            assert!(area.y + area.high < PICTURE_HEIGHT as f32);
        }
    }
}
