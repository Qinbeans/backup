//! Data files of the core pack (docs/CONTENT.md): weapons, magazines, ammunition, enemies,
//! and items that are fitted to guns or worn. There is no registry yet: each file is read when
//! it is needed.

mod ammo;
mod extends;
pub mod file;
mod item;
mod magazine;
mod map;
mod npc;
mod raid;
mod weapon;

use std::fs;

use anyhow::{Context, Result, ensure};

use crate::config::paths;

pub use ammo::{Ammo, calibre_name};
pub use item::{
    Armour, Changes, Dot, Item, Level, Limb, Medicine, POINT, Protection, SIDES, Shine, Shines,
};
pub use magazine::Magazine;
pub use map::{Air, Fog, Map, Moon, Place, Sky};
pub use npc::{Carried, HELD, Npc};
pub use raid::Raid;
pub use weapon::{Fitted, Handling, Jump, Muzzle, Weapon};

/// A number for each id of a kind, such as `ammo`: its place among all of them. It is the same
/// for as long as the pack is, whatever anybody carries.
pub fn number(kind: &str, id: &str) -> Result<u8> {
    let name = name(id)?;
    let folder = paths::core_pack()?.join(kind);
    let shown = folder.display();
    let entries = fs::read_dir(&folder).with_context(|| format!("could not read {shown}"))?;
    let mut names = entries
        .map(|entry| Ok(entry?.file_name()))
        .collect::<Result<Vec<_>>>()?;
    names.sort();
    let place = names.iter().position(|other| other == name);
    let place = place.with_context(|| format!("there is no {id} in {shown}"))?;
    u8::try_from(place).with_context(|| format!("there are too many in {shown}"))
}

/// The name in an id such as `core:g9`, which is also that of its folder.
pub fn name(id: &str) -> Result<&str> {
    let name = id.strip_prefix("core:");
    let name = name.with_context(|| format!("{id} is not from the core pack"))?;
    let plain = |c: char| c.is_ascii_alphanumeric() || c == '_';
    ensure!(
        !name.is_empty() && name.chars().all(plain),
        "{id:?} is no id"
    );
    Ok(name)
}
