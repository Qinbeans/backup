//! Data files of the core pack (docs/CONTENT.md): weapons, magazines, ammunition, enemies,
//! and items that are fitted to guns or worn. There is no registry yet: each file is read when
//! it is needed.

mod ammo;
mod extends;
pub mod file;
mod item;
mod magazine;
mod npc;
mod raid;
mod weapon;

use anyhow::{Context, Result, ensure};

pub use ammo::Ammo;
pub use item::{Changes, Dot, Item, Medicine, armour};
pub use magazine::Magazine;
pub use npc::{Carried, HELD, Npc};
pub use raid::Raid;
pub use weapon::{Handling, Jump, Weapon};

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
