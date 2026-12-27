//! Stand-ins for the things that content packs will bring. Everything about them is in this
//! file, so that it can be deleted when they do. Their sizes come from docs/GAME.md, except
//! those of the backpack and what it holds.

use backup_sim::stash::{Catalogue, Grid, Item, Kind, Place, Size, Stash, Worn};

use crate::logging::events;

/// The tiles everybody has at home.
pub const STASH_SIZE: Size = Size::new(10, 13);

struct Thing {
    id: &'static str,
    name: &'static str,
    /// For where the name does not fit.
    short: &'static str,
    color: [u8; 3],
    /// Its folder in the core pack, if it has been modelled.
    model: Option<&'static str>,
    size: Size,
    worn: Option<Worn>,
    holds: Option<Size>,
    fed_by: Option<&'static str>,
    /// Its id in the core pack, if it is a magazine that is there already.
    magazine: Option<&'static str>,
    /// Where one lies to begin with.
    starts: &'static [(u8, u8)],
}

const PLAIN: Thing = Thing {
    id: "",
    name: "",
    short: "",
    color: [0; 3],
    model: None,
    size: Size::new(1, 1),
    worn: None,
    holds: None,
    fed_by: None,
    magazine: None,
    starts: &[],
};

const THINGS: &[Thing] = &[
    Thing {
        id: "placeholder:bandage",
        name: "Bandage",
        short: "Bnd",
        color: [150, 140, 116],
        starts: &[(0, 7), (1, 7)],
        ..PLAIN
    },
    Thing {
        id: "placeholder:g9_magazine",
        name: "G9 magazine",
        short: "Mag",
        color: [92, 98, 110],
        magazine: Some("core:g9_magazine"),
        starts: &[(2, 7), (3, 7), (4, 7)],
        ..PLAIN
    },
    Thing {
        id: "placeholder:smg9_magazine",
        name: "SMG9 magazine",
        short: "Mag",
        color: [80, 92, 104],
        size: Size::new(1, 2),
        starts: &[(8, 0), (9, 0)],
        ..PLAIN
    },
    Thing {
        id: "placeholder:shells",
        name: "Shells",
        short: "12g",
        color: [146, 52, 36],
        starts: &[(5, 7)],
        ..PLAIN
    },
    Thing {
        id: "placeholder:medkit",
        name: "Medkit",
        short: "Med",
        color: [58, 112, 78],
        size: Size::new(2, 2),
        starts: &[(3, 4)],
        ..PLAIN
    },
    Thing {
        id: "placeholder:helmet",
        name: "Helmet",
        short: "Helm",
        color: [86, 96, 66],
        size: Size::new(2, 2),
        worn: Some(Worn::Helmet),
        starts: &[(5, 4)],
        ..PLAIN
    },
    Thing {
        id: "placeholder:g9",
        name: "G9",
        short: "G9",
        color: [98, 92, 86],
        model: Some("weapons/g9"),
        size: Size::new(2, 1),
        worn: Some(Worn::Weapon),
        fed_by: Some("placeholder:g9_magazine"),
        starts: &[(5, 0)],
        ..PLAIN
    },
    Thing {
        id: "placeholder:smg9",
        name: "SMG9",
        short: "SMG9",
        color: [70, 80, 88],
        model: Some("weapons/smg9"),
        size: Size::new(4, 2),
        worn: Some(Worn::Weapon),
        fed_by: Some("placeholder:smg9_magazine"),
        starts: &[(0, 0)],
        ..PLAIN
    },
    Thing {
        id: "placeholder:bernard",
        name: "Bernard",
        short: "Bern",
        color: [116, 78, 46],
        model: Some("weapons/bernard"),
        size: Size::new(5, 2),
        worn: Some(Worn::Weapon),
        fed_by: Some("placeholder:shells"),
        starts: &[(0, 2)],
        ..PLAIN
    },
    Thing {
        id: "placeholder:add",
        name: "ADD",
        short: "ADD",
        color: [116, 78, 46],
        model: Some("weapons/add"),
        size: Size::new(5, 2),
        worn: Some(Worn::Weapon),
        fed_by: Some("placeholder:shells"),
        starts: &[(0, 8)],
        ..PLAIN
    },
    Thing {
        id: "placeholder:backpack",
        name: "Backpack",
        short: "Pack",
        color: [104, 88, 54],
        size: Size::new(3, 3),
        worn: Some(Worn::Backpack),
        holds: Some(Size::new(4, 5)),
        starts: &[(0, 4)],
        ..PLAIN
    },
    Thing {
        id: "placeholder:red_dot",
        name: "Red dot",
        short: "Dot",
        color: [120, 36, 32],
        model: Some("items/red_dot"),
        starts: &[(6, 7)],
        ..PLAIN
    },
    Thing {
        id: "placeholder:shell_holder",
        name: "Shell holder",
        short: "Hold",
        color: [96, 60, 44],
        model: Some("items/shell_holder"),
        size: Size::new(2, 1),
        starts: &[(7, 7)],
        ..PLAIN
    },
];

pub fn catalogue() -> Catalogue {
    Catalogue::new(THINGS.iter().map(|thing| {
        let kind = Kind {
            size: thing.size,
            worn: thing.worn,
            holds: thing.holds,
            fed_by: thing.fed_by.map(Into::into),
        };
        (thing.id.into(), kind)
    }))
}

/// Something of everything.
pub fn first_stash() -> Stash {
    let mut stash = Stash::new(STASH_SIZE);
    top_up(&mut stash, &catalogue());
    stash
}

/// Add what there is none of, if it fits: things that were not in the game yet when the
/// stash was saved. It has to go once things can be lost.
pub fn top_up(stash: &mut Stash, catalogue: &Catalogue) {
    for thing in THINGS {
        if stash
            .things()
            .any(|(_, packed)| packed.item.kind == thing.id)
        {
            continue;
        }
        for &start in thing.starts {
            let anywhere =
                (0..STASH_SIZE.high).flat_map(|y| (0..STASH_SIZE.wide).map(move |x| (x, y)));
            let added = std::iter::once(start).chain(anywhere).any(|(x, y)| {
                let kind = thing.id.into();
                let place = Place::Tiles {
                    grid: Grid::Stash,
                    x,
                    y,
                    turned: false,
                };
                stash.add(Item { kind }, place, catalogue).is_ok()
            });
            if !added {
                tracing::warn!(event = events::NO_ROOM, kind = thing.id);
            }
        }
    }
}

/// The kinds that can be worn as a weapon.
pub fn weapons() -> impl Iterator<Item = &'static str> {
    let weapons = THINGS.iter().filter(|t| t.worn == Some(Worn::Weapon));
    weapons.map(|thing| thing.id)
}

/// The id in the core pack of a magazine.
pub fn magazine(kind: &str) -> Option<&'static str> {
    THINGS.iter().find(|thing| thing.id == kind)?.magazine
}

/// How many tiles one takes up as it comes.
pub fn size(kind: &str) -> Size {
    let thing = THINGS.iter().find(|thing| thing.id == kind);
    thing.map_or(PLAIN.size, |thing| thing.size)
}

/// How a kind is shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Looks {
    pub name: &'static str,
    pub short: &'static str,
    pub color: [u8; 3],
    /// Its folder in the core pack, if it has been modelled.
    pub model: Option<&'static str>,
}

pub fn looks(kind: &str) -> Looks {
    let mut things = THINGS.iter();
    let unknown = Looks {
        name: "?",
        short: "?",
        color: [90, 0, 90],
        model: None,
    };
    let thing = things.find(|thing| thing.id == kind);
    thing.map_or(unknown, |thing| Looks {
        name: thing.name,
        short: thing.short,
        color: thing.color,
        model: thing.model,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::pack::{Magazine, Weapon};

    #[test]
    fn things_are_called_the_same_in_the_pack() {
        for thing in THINGS {
            if let Some(Ok(Some(weapon))) = thing.model.map(Weapon::load) {
                assert_eq!(weapon.name, thing.name);
            }
            if let Some(id) = thing.magazine {
                assert_eq!(Magazine::load(id).unwrap().name, thing.name);
            }
        }
    }
}
