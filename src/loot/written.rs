//! Things and places as they are sent.

use backup_sim::stash::{Grid, Id, Item, Layers, Packed, Place, Slot};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::content::appearance::Appearance;
use crate::content::kit::Gun;

/// Where something is: in a grid, by its number in [`GRIDS`], with the tile and whether it is turned;
/// worn, by the number in `Slot::ALL`; on another thing; or in a bag that lies there.
#[derive(Clone, Copy, Serialize, Deserialize)]
enum At {
    In(u8, u8, u8, bool),
    Worn(u8),
    On(Id, u8),
    Inside(Id, u8, u8, bool),
}

const GRIDS: [Grid; 4] = [Grid::Stash, Grid::Backpack, Grid::Vest, Grid::Container];

impl From<Place> for At {
    fn from(place: Place) -> Self {
        let number = |at: Option<usize>| at.unwrap_or(0) as u8;
        match place {
            Place::Tiles {
                grid: Grid::Inside(bag),
                x,
                y,
                turned,
            } => Self::Inside(bag, x, y, turned),
            Place::Tiles { grid, x, y, turned } => {
                Self::In(number(GRIDS.iter().position(|g| *g == grid)), x, y, turned)
            }
            Place::Worn(slot) => Self::Worn(number(Slot::ALL.iter().position(|s| *s == slot))),
            Place::Fitted { to, at } => Self::On(to, at),
        }
    }
}

impl At {
    fn place(self) -> Option<Place> {
        Some(match self {
            Self::In(grid, x, y, turned) => {
                let grid = *GRIDS.get(usize::from(grid))?;
                Place::Tiles { grid, x, y, turned }
            }
            Self::Worn(slot) => Place::Worn(*Slot::ALL.get(usize::from(slot))?),
            Self::On(to, at) => Place::Fitted { to, at },
            Self::Inside(bag, x, y, turned) => {
                let grid = Grid::Inside(bag);
                Place::Tiles { grid, x, y, turned }
            }
        })
    }
}

/// For `#[serde(with)]`.
pub mod place {
    use super::{At, Deserialize, Deserializer, Place, Serialize, Serializer};

    pub fn serialize<S: Serializer>(place: &Place, to: S) -> Result<S::Ok, S::Error> {
        At::from(*place).serialize(to)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<Place, D::Error> {
        let at = At::deserialize(from)?;
        let nowhere = || serde::de::Error::custom("there is no such place");
        at.place().ok_or_else(nowhere)
    }
}

/// One thing, with its number.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct There {
    pub id: Id,
    kind: String,
    count: u16,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    layers: Layers,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    chamber: Option<String>,
    dials: [u8; 3],
    /// The slot of a rail that it is in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    slot: Option<u8>,
    #[serde(with = "place")]
    place: Place,
}

impl There {
    pub fn new(id: Id, packed: &Packed) -> Self {
        let Packed { item, place } = packed;
        Self {
            id,
            kind: item.kind.clone(),
            count: item.count,
            layers: item.layers.clone(),
            chamber: item.chamber.clone(),
            dials: item.dials,
            slot: item.slot,
            place: *place,
        }
    }

    pub fn packed(&self) -> (Id, Packed) {
        let item = Item {
            kind: self.kind.clone(),
            count: self.count,
            layers: self.layers.clone(),
            chamber: self.chamber.clone(),
            dials: self.dials,
            slot: self.slot,
        };
        let place = self.place;
        (self.id, Packed { item, place })
    }
}

/// The same for a gun, or none. What is not known here is left out, as in an [`Appearance`].
pub mod gun {
    use super::{Appearance, Deserialize, Deserializer, Gun, Serialize, Serializer};

    pub fn serialize<S: Serializer>(gun: &Option<Gun>, to: S) -> Result<S::Ok, S::Error> {
        let shown = Appearance {
            guns: [gun.clone(), None],
            ..Appearance::default()
        };
        shown.serialize(to)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<Option<Gun>, D::Error> {
        let Appearance { guns: [gun, _], .. } = Appearance::deserialize(from)?;
        Ok(gun)
    }
}
