use std::env;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

/// The game's own content: beside the program, or in the source tree when
/// it was built there.
pub fn core_pack() -> Result<PathBuf> {
    let program = env::current_exe().context("could not find the program itself")?;
    let beside = program.with_file_name("packs/core");
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("packs/core");
    [beside, source]
        .into_iter()
        .find(|path| path.is_dir())
        .context("packs/core is missing; it belongs beside the program")
}

/// Where logs and crash reports go: `~/.local/state/backup`.
pub fn state() -> Result<PathBuf> {
    let set = |name| {
        env::var_os(name)
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
    };
    set("XDG_STATE_HOME")
        .or_else(|| set("HOME").map(|home| home.join(".local/state")))
        .map(|state| state.join("backup"))
        .context("neither XDG_STATE_HOME nor HOME is set")
}
