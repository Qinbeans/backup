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

/// What was in the old folder up to 0.6.1, and so may have to be moved. Whatever the game keeps in
/// [`share`] from now on has never been there.
///
/// `away.json` comes first: without it, a stash counts that may not count any more.
const OWNED: [&str; 7] = [
    "away.json",
    "stash2.json",
    "stash.json",
    "character.json",
    "account.json",
    "raids",
    // Newer, but it is there if the old folder could not be moved for a while.
    "online",
];
const SETTINGS: [&str; 1] = ["settings.json"];

/// Where logs and crash reports go: `~/.local/state/backup`, or `%LOCALAPPDATA%\insat.io\Backup`.
pub fn state() -> Result<PathBuf> {
    Ok(base("XDG_STATE_HOME", ".local/state", "LOCALAPPDATA", &[])?.now)
}

/// Where settings are kept: `~/.config/backup`, or `%APPDATA%\insat.io\Backup`.
pub fn config() -> Result<PathBuf> {
    Ok(settings()?.in_use())
}

/// Where what the player owns is kept: `~/.local/share/backup`, or
/// `%LOCALAPPDATA%\insat.io\Backup`.
pub fn share() -> Result<PathBuf> {
    Ok(owned()?.in_use())
}

/// Where the launcher keeps the games: `~/.local/share/backup-launcher`, or
/// `%LOCALAPPDATA%\backup-launcher`.
pub fn launcher() -> Result<PathBuf> {
    let Kept { now, before, .. } = owned()?;
    Ok(before.unwrap_or(now).with_file_name("backup-launcher"))
}

/// The folders whose files may have to be moved.
pub fn kept() -> [Result<Kept>; 2] {
    [owned(), settings()]
}

fn owned() -> Result<Kept> {
    base("XDG_DATA_HOME", ".local/share", "LOCALAPPDATA", &OWNED)
}

fn settings() -> Result<Kept> {
    base("XDG_CONFIG_HOME", ".config", "APPDATA", &SETTINGS)
}

/// One of our folders.
pub struct Kept {
    pub now: PathBuf,
    /// Where it was up to 0.6.1 on Windows. Other programs have a folder of that name, too.
    pub before: Option<PathBuf>,
    /// What may still be there.
    pub names: &'static [&'static str],
}

impl Kept {
    /// The old one for as long as everything is still there: only the game moves it, and it may not
    /// have been able to. The launcher never does, as it may start a game that only knows the old one.
    pub fn in_use(self) -> PathBuf {
        let is_in = |folder: &Path| self.names.iter().any(|name| folder.join(name).exists());
        match self.before {
            Some(before) if !is_in(&self.now) && is_in(&before) => before,
            _ => self.now,
        }
    }

    /// Whether some is in the new folder and something else only in the old one. Whoever played like
    /// that would begin anew with what is missing.
    pub fn is_split(&self) -> bool {
        let Some(before) = &self.before else {
            return false;
        };
        let mut old = self.names.iter().filter(|name| before.join(name).exists());
        self.names.iter().any(|name| self.now.join(name).exists())
            && old.any(|name| !self.now.join(name).exists())
    }
}

/// Where that is of whoever has signed in, or else of whoever has not.
pub fn whose(is_online: bool) -> Result<PathBuf> {
    let share = share()?;
    Ok(if is_online {
        share.join("online")
    } else {
        share
    })
}

/// Our folder in the one a variable names, or else in its usual place: at home, or on
/// Windows in the folder that `windows` names, because there is no HOME there.
fn base(
    variable: &str,
    usual: &str,
    windows: &str,
    names: &'static [&'static str],
) -> Result<Kept> {
    let set = |name| {
        env::var_os(name)
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
    };
    // Only in this test version: the save beside the program comes before everything else.
    let beside = env::current_exe()
        .ok()
        .map(|program| program.with_file_name("save"))
        .filter(|save| save.is_dir())
        .map(|save| {
            save.join(match variable {
                "XDG_DATA_HOME" => "share",
                "XDG_CONFIG_HOME" => "config",
                _ => "state",
            })
        });
    let chosen = beside
        .or_else(|| set(variable))
        .map(|folder| (folder.join("backup"), None));
    let (needed, otherwise) = if cfg!(windows) {
        let ours = |folder: PathBuf| {
            (
                folder.join("insat.io").join("Backup"),
                Some(folder.join("backup")),
            )
        };
        (windows, set(windows).map(ours))
    } else {
        let ours = |home: PathBuf| (home.join(usual).join("backup"), None);
        ("HOME", set("HOME").map(ours))
    };
    let (now, before) = chosen
        .or(otherwise)
        .with_context(|| format!("neither {variable} nor {needed} is set"))?;
    Ok(Kept { now, before, names })
}
