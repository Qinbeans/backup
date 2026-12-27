use anyhow::{Context, Result};
use beam::Manager;

use crate::config::paths;

/// Texels in a metre, for everything in the world.
pub const TEXELS_PER_METRE: f32 = 32.0;

/// Make `packs/core/textures/<name>.png` known to beam under `name`, once.
pub fn load(manager: &Manager, name: &str) -> Result<()> {
    if manager.has_asset(name) {
        return Ok(());
    }
    let path = paths::core_pack()?
        .join("textures")
        .join(format!("{name}.png"));
    let texture = beam::load_texture(&path.to_string_lossy())
        .with_context(|| format!("could not load the texture {}", path.display()))?;
    manager.set_asset(name, texture)?;
    Ok(())
}
