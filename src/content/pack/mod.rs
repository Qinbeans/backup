//! Data files of the core pack (docs/CONTENT.md): weapons, magazines, ammunition, enemies,
//! and items that are fitted to guns or worn. There is no registry yet: each file is read when
//! it is needed.

mod ammo;
mod container;
mod day;
mod elite;
mod extends;
pub mod file;
mod grenade;
mod item;
mod launches;
mod magazine;
mod map;
mod npc;
mod raid;
mod range;
mod swing;
mod terms;
mod throws;
mod weapon;

use std::fs;

use anyhow::{Context, Result, ensure};

use crate::config::paths;

pub use ammo::{Ammo, Tracer, calibre_name};
pub use container::Container;
pub use day::{Day, Skylight};
pub use elite::{Elite, Type as EliteType};
pub use grenade::{Bursts, Grenade};
pub use item::{
    Again, Armour, ByLimb, Canted, Changes, Dot, Folds, GOGGLES, Item, LIMBS, Level, MASK,
    Magnifier, Mark, Medicine, Night, POINT, Protection, Region, SIDES, Set, Shine, Shines, Shows,
};
pub use magazine::{Handled, Magazine};
pub use map::{Air, Fog, Lies, Map, Place, Sky};
pub use npc::{Carried, HELD, Npc};
pub use raid::{BossPlace, Named, Raid};
pub use range::{Board, LONG as RANGE_LONG, Moves, Range, Target, WIDE as RANGE_WIDE};
pub use swing::Swing;
pub use terms::Terms;
pub use weapon::{CANTED, Fitted, Handling, Jump, MAGNIFIER, Muzzle, Weapon, first_dot};

/// The names of everything of a kind, such as `ammo`, in order.
pub(crate) fn names(kind: &str) -> Result<Vec<String>> {
    let folder = paths::core_pack()?.join(kind);
    let shown = folder.display();
    let entries = fs::read_dir(&folder).with_context(|| format!("could not read {shown}"))?;
    let mut names = entries
        .map(|entry| Ok(entry?.file_name().to_string_lossy().into_owned()))
        .collect::<Result<Vec<_>>>()?;
    names.sort();
    Ok(names)
}

/// A number for each id of a kind: its place among all of them. It is the same for as long as
/// the pack is, whatever anybody carries.
pub fn number(kind: &str, id: &str) -> Result<u8> {
    let name = name(id)?;
    let place = names(kind)?.iter().position(|other| other == name);
    let place = place.with_context(|| format!("there is no {id} among {kind}"))?;
    u8::try_from(place).with_context(|| format!("there are too many of {kind}"))
}

/// The id with this number.
pub fn numbered(kind: &str, number: u8) -> Result<String> {
    let name = names(kind)?.into_iter().nth(number.into());
    let name = name.with_context(|| format!("there is no number {number} of {kind}"))?;
    Ok(format!("core:{name}"))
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
