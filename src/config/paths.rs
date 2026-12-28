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

/// Where logs and crash reports go: `~/.local/state/backup`, or `%LOCALAPPDATA%\backup`.
pub fn state() -> Result<PathBuf> {
    base("XDG_STATE_HOME", ".local/state", "LOCALAPPDATA")
}

/// Where settings are kept: `~/.config/backup`, or `%APPDATA%\backup`.
pub fn config() -> Result<PathBuf> {
    base("XDG_CONFIG_HOME", ".config", "APPDATA")
}

/// Where what the player owns is kept: `~/.local/share/backup`, or `%LOCALAPPDATA%\backup`.
pub fn share() -> Result<PathBuf> {
    base("XDG_DATA_HOME", ".local/share", "LOCALAPPDATA")
}

/// Where that is of whoever has signed in, or else of whoever has not.
pub fn owned(is_online: bool) -> Result<PathBuf> {
    let share = share()?;
    Ok(if is_online {
        share.join("online")
    } else {
        share
    })
}

/// Our folder in the one a variable names, or else in its usual place: at home, or on
/// Windows in the folder that `windows` names, because there is no HOME there.
fn base(variable: &str, usual: &str, windows: &str) -> Result<PathBuf> {
    let set = |name| {
        env::var_os(name)
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
    };
    let (needed, otherwise) = if cfg!(windows) {
        (windows, set(windows))
    } else {
        ("HOME", set("HOME").map(|home| home.join(usual)))
    };
    set(variable)
        .or(otherwise)
        .map(|base| base.join("backup"))
        .with_context(|| format!("neither {variable} nor {needed} is set"))
}
