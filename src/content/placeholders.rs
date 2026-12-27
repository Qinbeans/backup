//! Stand-ins for the things that content packs will bring. Everything about them is in this
//! file, so that it can be deleted when they do. Their sizes come from docs/GAME.md, except
//! those of the backpack and what it holds.

use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use backup_sim::stash::{Catalogue, Grid, Id, Item, Kind, Mount, Place, Size, Slot, Stash, Worn};

use super::kit::Gun;
use super::pack;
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
    /// Its id in the core pack, if guns are loaded with it.
    loads: Option<Loads>,
    /// Where each lies in a stash with everything.
    starts: &'static [(u8, u8)],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Loads {
    Magazine(&'static str),
    Shells(&'static str),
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
    loads: None,
    starts: &[],
};

const THINGS: &[Thing] = &[
    Thing {
        id: "placeholder:bandage",
        name: "Bandage",
        short: "Bnd",
        model: Some("items/bandage"),
        color: [150, 140, 116],
        starts: &[(0, 7), (1, 7)],
        ..PLAIN
    },
    Thing {
        id: "placeholder:g9_magazine",
        name: "G9 magazine",
        short: "Mag",
        color: [92, 98, 110],
        loads: Some(Loads::Magazine("core:g9_magazine")),
        starts: &[(2, 7), (3, 7), (4, 7)],
        ..PLAIN
    },
    Thing {
        id: "placeholder:smg9_magazine",
        name: "SMG9 magazine",
        short: "Mag",
        color: [80, 92, 104],
        loads: Some(Loads::Magazine("core:smg9_magazine")),
        size: Size::new(1, 2),
        starts: &[(8, 0), (9, 0)],
        ..PLAIN
    },
    Thing {
        id: "placeholder:saba_magazine",
        name: "Saba magazine",
        short: "Mag",
        color: [88, 70, 58],
        loads: Some(Loads::Magazine("core:saba_magazine")),
        size: Size::new(1, 2),
        starts: &[(8, 4), (9, 4)],
        ..PLAIN
    },
    Thing {
        id: "placeholder:00_buck",
        name: "00 buck",
        short: "12g",
        color: [146, 52, 36],
        loads: Some(Loads::Shells("core:00_buck")),
        starts: &[(5, 7)],
        ..PLAIN
    },
    Thing {
        id: "placeholder:medkit",
        name: "Medkit",
        short: "Med",
        model: Some("items/medkit"),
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
        model: Some("items/helmet"),
        size: Size::new(2, 2),
        worn: Some(Worn::Helmet),
        starts: &[(5, 4)],
        ..PLAIN
    },
    Thing {
        id: "placeholder:vest",
        name: "Vest",
        short: "Vest",
        color: [142, 64, 28],
        model: Some("items/vest"),
        size: Size::new(2, 3),
        worn: Some(Worn::Vest),
        // Only found on others.
        starts: &[],
        ..PLAIN
    },
    Thing {
        id: "placeholder:scrap",
        name: "Scrap",
        short: "Scr",
        color: [112, 74, 48],
        starts: &[],
        ..PLAIN
    },
    Thing {
        id: "placeholder:wrench",
        name: "Wrench",
        short: "Wr",
        color: [96, 98, 100],
        model: Some("items/wrench"),
        size: Size::new(2, 1),
        starts: &[],
        ..PLAIN
    },
    Thing {
        id: "placeholder:wiring",
        name: "Wiring",
        short: "Wire",
        color: [120, 84, 34],
        size: Size::new(2, 1),
        starts: &[],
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
        fed_by: Some("placeholder:00_buck"),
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
        fed_by: Some("placeholder:00_buck"),
        starts: &[(0, 8)],
        ..PLAIN
    },
    Thing {
        id: "placeholder:saba",
        name: "Saba",
        short: "Saba",
        color: [84, 66, 56],
        model: Some("weapons/saba"),
        size: Size::new(5, 2),
        worn: Some(Worn::Weapon),
        fed_by: Some("placeholder:saba_magazine"),
        starts: &[(0, 10)],
        ..PLAIN
    },
    Thing {
        id: "placeholder:backpack",
        name: "Backpack",
        short: "Pack",
        color: [104, 88, 54],
        model: Some("items/backpack"),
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
    Thing {
        id: "placeholder:smg9_irons",
        name: "Folding irons",
        short: "Iron",
        color: [70, 76, 80],
        model: Some("items/smg9_irons"),
        size: Size::new(2, 1),
        // They come with their gun.
        starts: &[],
        ..PLAIN
    },
    // Only found on raiders.
    Thing {
        id: "placeholder:long_shroud",
        name: "Long shroud",
        short: "Shrd",
        color: [58, 60, 62],
        model: Some("items/long_shroud"),
        size: Size::new(3, 1),
        ..PLAIN
    },
    Thing {
        id: "placeholder:short_shroud",
        name: "Short shroud",
        short: "Shrd",
        color: [58, 60, 62],
        model: Some("items/short_shroud"),
        size: Size::new(2, 1),
        ..PLAIN
    },
    Thing {
        id: "placeholder:long_pipe",
        name: "Long pipe",
        short: "Pipe",
        color: [66, 66, 70],
        model: Some("items/long_pipe"),
        size: Size::new(3, 1),
        ..PLAIN
    },
    Thing {
        id: "placeholder:stub_pipe",
        name: "Stub pipe",
        short: "Pipe",
        color: [66, 66, 70],
        model: Some("items/stub_pipe"),
        ..PLAIN
    },
    Thing {
        id: "placeholder:hush_can",
        name: "Hush can",
        short: "Hush",
        color: [48, 48, 50],
        model: Some("items/hush_can"),
        size: Size::new(2, 1),
        ..PLAIN
    },
    Thing {
        id: "placeholder:cheeky_stock",
        name: "Cheeky stock",
        short: "Stck",
        color: [74, 72, 60],
        model: Some("items/cheeky_stock"),
        size: Size::new(2, 1),
        ..PLAIN
    },
    Thing {
        id: "placeholder:trombone_stock",
        name: "Trombone stock",
        short: "Stck",
        color: [62, 64, 66],
        model: Some("items/trombone_stock"),
        size: Size::new(2, 1),
        ..PLAIN
    },
    Thing {
        id: "placeholder:hoagie_grip",
        name: "Hoagie grip",
        short: "Grip",
        color: [60, 58, 54],
        model: Some("items/hoagie_grip"),
        ..PLAIN
    },
    Thing {
        id: "placeholder:skinny_grip",
        name: "Skinny grip",
        short: "Grip",
        color: [60, 58, 54],
        model: Some("items/skinny_grip"),
        ..PLAIN
    },
    Thing {
        id: "placeholder:timmy_trigger",
        name: "Timmy trigger",
        short: "Trig",
        color: [150, 120, 50],
        model: Some("items/timmy_trigger"),
        ..PLAIN
    },
    Thing {
        id: "placeholder:big_mouth_funnel",
        name: "Big mouth funnel",
        short: "Funl",
        color: [70, 70, 74],
        model: Some("items/big_mouth_funnel"),
        ..PLAIN
    },
    Thing {
        id: "placeholder:slanted_foregrip",
        name: "Slanted foregrip",
        short: "Fore",
        color: [60, 62, 60],
        model: Some("items/slanted_foregrip"),
        ..PLAIN
    },
    Thing {
        id: "placeholder:finger_stop",
        name: "Finger stop",
        short: "Stop",
        color: [60, 62, 60],
        model: Some("items/finger_stop"),
        ..PLAIN
    },
    Thing {
        id: "placeholder:shurfire_torch",
        name: "Shurfire torch",
        short: "Trch",
        color: [90, 90, 80],
        model: Some("items/shurfire_torch"),
        ..PLAIN
    },
    Thing {
        id: "placeholder:lazer_box",
        name: "Lazer box",
        short: "Lazr",
        color: [110, 60, 50],
        model: Some("items/lazer_box"),
        ..PLAIN
    },
    Thing {
        id: "placeholder:eyeotek_holo",
        name: "Eyeotek holo",
        short: "Holo",
        color: [80, 78, 66],
        model: Some("items/eyeotek_holo"),
        ..PLAIN
    },
    Thing {
        id: "placeholder:maelstrom_sparq",
        name: "Maelstrom sparq",
        short: "Sprq",
        color: [60, 60, 64],
        model: Some("items/maelstrom_sparq"),
        ..PLAIN
    },
    Thing {
        id: "placeholder:saba_brake",
        name: "Saba brake",
        short: "Brk",
        color: [52, 52, 56],
        model: Some("items/saba_brake"),
        starts: &[(7, 6)],
        ..PLAIN
    },
    Thing {
        id: "placeholder:saba_pipe",
        name: "Saba long pipe",
        short: "Pipe",
        color: [66, 66, 70],
        model: Some("items/saba_pipe"),
        size: Size::new(3, 1),
        starts: &[(5, 10)],
        ..PLAIN
    },
    Thing {
        id: "placeholder:saba_rail_guard",
        name: "Saba rail guard",
        short: "Rail",
        color: [58, 60, 62],
        model: Some("items/saba_rail_guard"),
        size: Size::new(2, 1),
        starts: &[(5, 11)],
        ..PLAIN
    },
    Thing {
        id: "placeholder:plate_carrier",
        name: "Plate carrier",
        short: "Plat",
        color: [84, 82, 62],
        model: Some("items/plate_carrier"),
        size: Size::new(2, 3),
        worn: Some(Worn::Vest),
        ..PLAIN
    },
    Thing {
        id: "placeholder:combat_helmet",
        name: "Combat helmet",
        short: "Helm",
        color: [80, 82, 64],
        model: Some("items/combat_helmet"),
        size: Size::new(2, 2),
        worn: Some(Worn::Helmet),
        ..PLAIN
    },
];

fn thing(kind: &str) -> Option<&'static Thing> {
    THINGS.iter().find(|thing| thing.id == kind)
}

/// The kind of what the core pack calls `core:<name>`, for things that are fitted to guns.
fn fitted_kind(id: &str) -> Result<&'static str> {
    let folder = pack::Item::folder(id)?;
    let mut things = THINGS.iter();
    let thing = things.find(|thing| thing.model == Some(&folder));
    Ok(thing.with_context(|| format!("nobody can own {id}"))?.id)
}

/// The kind of what the core pack calls `core:<name>`.
pub fn kind(id: &str) -> Result<&'static str> {
    let name = id.strip_prefix("core:").unwrap_or(id);
    let mut things = THINGS.iter();
    let thing = things.find(|thing| thing.id.strip_prefix("placeholder:") == Some(name));
    Ok(thing.with_context(|| format!("nobody can own {id}"))?.id)
}

/// What the core pack calls `core:<name>`, with the things that are on it, if it is a gun.
pub fn gun(id: &str, fitted: &BTreeMap<String, String>) -> Result<Option<Gun>> {
    let own = thing(kind(id)?).filter(|thing| thing.worn == Some(Worn::Weapon));
    let Some(folder) = own.and_then(|thing| thing.model) else {
        ensure!(fitted.is_empty(), "nothing can be on {id}");
        return Ok(None);
    };
    let places = pack::Weapon::load(folder)?.places;
    let mut gun = Gun::plain(folder);
    for (place, on) in fitted {
        let takes = places.get(place).is_some_and(|takes| takes.contains(on));
        ensure!(takes, "{on} does not go on {place} of {id}");
        let model = looks(fitted_kind(on)?).model;
        gun = gun.with(place, model.context("it has no model")?);
    }
    Ok(Some(gun))
}

/// The file of a weapon.
fn weapon(thing: &Thing) -> Result<Option<pack::Weapon>> {
    let folder = thing.model.filter(|_| thing.worn == Some(Worn::Weapon));
    folder.map(pack::Weapon::load).transpose()
}

/// The places on guns, and what goes there, come from the core pack.
pub fn catalogue() -> Result<Catalogue> {
    let kinds = THINGS.iter().map(|thing| {
        let places = weapon(thing)?.map(|weapon| weapon.places);
        let mounts = places.unwrap_or_default().into_iter().map(|(name, ids)| {
            let takes = ids.iter().map(|id| fitted_kind(id).map(Into::into));
            Ok(Mount {
                name,
                takes: takes.collect::<Result<_>>()?,
            })
        });
        let kind = Kind {
            size: thing.size,
            worn: thing.worn,
            holds: thing.holds,
            fed_by: thing.fed_by.map(Into::into),
            mounts: mounts.collect::<Result<_>>()?,
        };
        Ok((thing.id.into(), kind))
    });
    Ok(Catalogue::new(kinds.collect::<Result<Vec<_>>>()?))
}

/// What everybody starts with: a pistol, and it is worn.
pub fn first_stash(catalogue: &Catalogue) -> Result<Stash> {
    let mut stash = Stash::new(STASH_SIZE);
    let place = Place::Worn(Slot::FirstWeapon);
    let kind = "placeholder:g9".into();
    let g9 = stash.add(Item { kind }, place, catalogue);
    g9.map_err(|why| anyhow::anyhow!("nobody can wear the first pistol: {why:?}"))?;
    Ok(stash)
}

/// What a kind has on it when it is new: the names of the places, and the kinds there.
pub fn comes_with(kind: &str) -> Result<BTreeMap<String, &'static str>> {
    let weapon = thing(kind).map(weapon).transpose()?.flatten();
    let with = weapon.map(|weapon| weapon.comes_with).unwrap_or_default();
    let with = with
        .into_iter()
        .map(|(place, id)| Ok((place, fitted_kind(&id)?)));
    with.collect()
}

/// Put something new on a thing, at the place of that name.
pub fn fit(stash: &mut Stash, to: Id, name: &str, kind: &str, catalogue: &Catalogue) -> Result<()> {
    let host = stash.get(to).and_then(|p| catalogue.kind(&p.item));
    let mut mounts = (0..).zip(host.map_or(&[][..], |kind| &kind.mounts));
    let (at, _) = mounts
        .find(|(_, mount)| mount.name == name)
        .with_context(|| format!("there is no place {name} for {kind}"))?;
    let item = Item { kind: kind.into() };
    stash
        .add(item, Place::Fitted { to, at }, catalogue)
        .map_err(|why| anyhow::anyhow!("{kind} cannot be at {name}: {why:?}"))?;
    Ok(())
}

/// Something of everything, for trying things out.
pub fn everything(catalogue: &Catalogue) -> Result<Stash> {
    let mut stash = Stash::new(STASH_SIZE);
    for thing in THINGS {
        for &start in thing.starts {
            let anywhere =
                (0..STASH_SIZE.high).flat_map(|y| (0..STASH_SIZE.wide).map(move |x| (x, y)));
            let added = std::iter::once(start).chain(anywhere).find_map(|(x, y)| {
                let kind = thing.id.into();
                let place = Place::Tiles {
                    grid: Grid::Stash,
                    x,
                    y,
                    turned: false,
                };
                stash.add(Item { kind }, place, catalogue).ok()
            });
            let Some(id) = added else {
                tracing::warn!(event = events::NO_ROOM, kind = thing.id);
                continue;
            };
            for (name, kind) in comes_with(thing.id)? {
                fit(&mut stash, id, &name, kind, catalogue)?;
            }
        }
    }
    Ok(stash)
}

/// The kinds that can be worn as a weapon.
pub fn weapons() -> impl Iterator<Item = &'static str> {
    let weapons = THINGS.iter().filter(|t| t.worn == Some(Worn::Weapon));
    weapons.map(|thing| thing.id)
}

/// What it does for somebody who is hurt, if that is what it is for.
pub fn medicine(kind: &str) -> Option<pack::Medicine> {
    let folder = thing(kind).filter(|thing| thing.worn.is_none())?.model?;
    pack::Item::load(folder).ok()?.medicine
}

/// What guns are loaded with, if that is what it is.
pub fn loads(kind: &str) -> Option<Loads> {
    thing(kind)?.loads
}

/// How many tiles one takes up as it comes.
pub fn size(kind: &str) -> Size {
    thing(kind).map_or(PLAIN.size, |thing| thing.size)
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
    let unknown = Looks {
        name: "?",
        short: "?",
        color: [90, 0, 90],
        model: None,
    };
    thing(kind).map_or(unknown, |thing| Looks {
        name: thing.name,
        short: thing.short,
        color: thing.color,
        model: thing.model,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::pack::{Ammo, Item, Magazine};

    #[test]
    fn things_are_called_the_same_in_the_pack() {
        for thing in THINGS {
            if let Some(weapon) = weapon(thing).unwrap() {
                assert_eq!(weapon.name, thing.name);
            }
            if let Some(folder) = thing.model.filter(|folder| folder.starts_with("items/")) {
                assert_eq!(Item::load(folder).unwrap().name, thing.name);
            }
            let name = match thing.loads {
                Some(Loads::Magazine(id)) => Magazine::load(id).unwrap().name,
                Some(Loads::Shells(id)) => Ammo::load(id).unwrap().name,
                None => continue,
            };
            assert_eq!(name, thing.name);
        }
    }

    #[test]
    fn a_new_gun_has_on_it_what_it_comes_with() {
        let catalogue = catalogue().unwrap();
        let stash = everything(&catalogue).unwrap();
        for kind in weapons() {
            let (id, _) = stash.things().find(|(_, p)| p.item.kind == kind).unwrap();
            let fitted = stash.fitted(id).map(|(_, _, p)| p.item.kind.as_str());
            let expected = comes_with(kind).unwrap();
            assert!(fitted.eq(expected.values().copied()), "{kind}");
            let mounts = &catalogue.kind(&stash.get(id).unwrap().item).unwrap().mounts;
            let places = match kind {
                "placeholder:smg9" => 11,
                "placeholder:saba" => 6,
                _ => 1,
            };
            assert_eq!(mounts.len(), places, "{kind}");
        }
        assert!(!comes_with("placeholder:smg9").unwrap().is_empty());
    }
}
