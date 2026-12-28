//! Where everything on the stash screen is, in pixels of the small picture. It fits in 320
//! by 240, which is the narrowest there is.

use backup_sim::stash::{Catalogue, Grid, Id, Item, Place, Size, Slot, Stash};

pub use crate::menus::boxes::Area;

pub const TILE: f32 = 13.0;

/// The top left corner of a grid.
pub fn grid(grid: Grid) -> (f32, f32) {
    match grid {
        Grid::Stash => (14.0, 48.0),
        Grid::Backpack => (252.0, 48.0),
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

/// Where the name of the selected gun is, and under it its places in two columns, of so many
/// each. Only the first of them fits on the narrowest screen.
pub const SELECTED: (f32, f32) = (252.0, 117.0);
const MOUNTS: u8 = 6;
pub const MOST_MOUNTS: usize = 2 * MOUNTS as usize;
/// What there is room for on the screen.
pub const LARGEST_PACK: Size = Size::new(5, 5);
const MOUNT: (f32, f32) = (62.0, 15.0);

/// One of the places on the selected gun.
pub fn mount(at: u8) -> Area {
    Area {
        x: SELECTED.0 + f32::from(at / MOUNTS) * MOUNT.0,
        y: SELECTED.1 + 13.0 + f32::from(at % MOUNTS) * MOUNT.1,
        // As wide as the longest name, which is "Handguard".
        wide: MOUNT.0 - 4.0,
        high: TILE,
    }
}

/// What a thing covers on the screen. What is fitted to another is only seen by itself if
/// that one is `selected`.
pub fn area(
    item: &Item,
    place: Place,
    selected: Option<Id>,
    catalogue: &Catalogue,
) -> Option<Area> {
    let size = catalogue.size(item)?;
    Some(match place {
        Place::Worn(place) => slot(place).0,
        Place::Fitted { to, at } if selected == Some(to) => mount(at),
        Place::Fitted { .. } => return None,
        Place::Tiles {
            grid: name,
            x,
            y,
            turned,
        } => {
            let (left, top) = grid(name);
            let size = size.turned(turned);
            Area {
                x: left + f32::from(x) * TILE,
                y: top + f32::from(y) * TILE,
                wide: f32::from(size.wide) * TILE,
                high: f32::from(size.high) * TILE,
            }
        }
    })
}

/// The tile of a grid at a point, if there is one.
fn tile(name: Grid, room: Size, (x, y): (f32, f32)) -> Option<(u8, u8)> {
    let (left, top) = grid(name);
    let tile = |at: f32, count: u8| {
        let tile = (at / TILE).floor();
        (0.0..f32::from(count))
            .contains(&tile)
            .then_some(tile as u8)
    };
    Some((tile(x - left, room.wide)?, tile(y - top, room.high)?))
}

/// Where a thing would go if it were let go of at a point. `held_by` is the tile of the
/// thing itself that the pointer holds.
pub fn place(
    point: (f32, f32),
    held_by: (u8, u8),
    turned: bool,
    stash: &Stash,
    catalogue: &Catalogue,
) -> Option<Place> {
    if let Some(slot) = Slot::ALL.into_iter().find(|s| slot(*s).0.holds(point)) {
        return Some(Place::Worn(slot));
    }
    [Grid::Stash, Grid::Backpack].into_iter().find_map(|grid| {
        let (x, y) = tile(grid, stash.room(grid, catalogue), point)?;
        // Held near its end at the edge of the grid, it goes as far as there are tiles.
        Some(Place::Tiles {
            grid,
            x: x.saturating_sub(held_by.0),
            y: y.saturating_sub(held_by.1),
            turned,
        })
    })
}
