//! The settings file: `~/.config/backup/settings.json`.

use std::path::PathBuf;

use super::file;
use crate::config::paths;
use crate::config::settings::Settings;
use crate::logging::events;

/// The player's settings, what the command line changes for this run only, and where they
/// are kept.
#[derive(Debug)]
pub struct Store {
    saved: Settings,
    current: Settings,
    path: Option<PathBuf>,
    changed: bool,
}

impl Store {
    /// Read them, or start with the usual ones. A file that cannot be understood is put
    /// aside: unreadable settings are no reason not to play, nor to lose them.
    pub fn open() -> Self {
        let path = paths::config().map(|folder| folder.join("settings.json"));
        match path {
            Ok(path) => Self::at(path),
            Err(error) => {
                file::failed(&error);
                Self::with(Settings::default(), None)
            }
        }
    }

    fn at(path: PathBuf) -> Self {
        let mut is_shut = false;
        let settings: Option<Settings> = file::read(&path).unwrap_or_else(|error| {
            file::failed(&error);
            is_shut = file::is_shut(&error);
            if !is_shut {
                file::put_aside(&path);
            }
            None
        });
        // What nobody could read is not written over.
        let path = (!is_shut).then_some(path);
        Self::with(settings.unwrap_or_default().sound(), path)
    }

    /// The usual settings, which are kept nowhere. For tests.
    pub fn unsaved() -> Self {
        Self::with(Settings::default(), None)
    }

    fn with(settings: Settings, path: Option<PathBuf>) -> Self {
        Self {
            saved: settings,
            current: settings,
            path,
            changed: false,
        }
    }

    pub fn get(&self) -> Settings {
        self.current
    }

    /// Change something for this run only.
    pub fn override_with(&mut self, change: impl FnOnce(&mut Settings)) {
        change(&mut self.current);
        self.current = self.current.sound();
    }

    /// Change something for good, once it is saved.
    pub fn change(&mut self, change: impl Fn(&mut Settings)) {
        for settings in [&mut self.current, &mut self.saved] {
            change(settings);
            *settings = settings.sound();
        }
        self.changed = true;
    }

    /// Write them down if they changed.
    pub fn save(&mut self) {
        let Some(path) = self.path.as_ref().filter(|_| self.changed) else {
            return;
        };
        match file::write(path, &self.saved) {
            Ok(()) => {
                self.changed = false;
                tracing::info!(event = events::SETTINGS_SAVED);
            }
            Err(error) => file::failed(&error),
        }
    }
}

impl Drop for Store {
    fn drop(&mut self) {
        self.save();
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    fn file() -> PathBuf {
        let folder = format!("backup-settings-{}", uuid::Uuid::new_v4());
        std::env::temp_dir().join(folder).join("settings.json")
    }

    #[test]
    fn survive_a_restart_but_overrides_do_not() {
        let path = file();
        let mut store = Store::at(path.clone());
        store.override_with(|s| s.wobble = 0.0);
        store.change(|s| s.field_of_view = 75.0);
        store.change(|s| s.show_compass = false);
        store.change(|s| s.compass_panel = 0.3);
        assert_eq!((store.get().wobble, store.get().field_of_view), (0.0, 75.0));
        drop(store);

        let again = Store::at(path.clone()).get();
        assert_eq!(again.field_of_view, 75.0);
        assert!(!again.show_compass);
        assert_eq!(again.compass_panel, 0.3);
        assert_eq!(again.wobble, Settings::default().wobble);
        fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    /// As every file was before there was melee: with all keys in it.
    #[test]
    fn a_file_with_the_old_usual_keys_gets_the_new_ones() {
        use crate::config::bindings::Action;

        let path = file();
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let text = include_str!("settings/before_melee.json");
        for (text, melee, sight) in [
            (text.to_owned(), "V", "X"),
            (text.replace(r#""C""#, r#""X""#), "V", "J"),
        ] {
            fs::write(&path, text).unwrap();
            let mut store = Store::at(path.clone());
            let keys = store.get().keys;
            assert!(store.get().show_compass, "it did not know of one");
            assert_eq!(store.get().compass_panel, Settings::default().compass_panel);
            assert_eq!(keys.name(Action::Melee), melee);
            assert_eq!(keys.name(Action::Sight), sight);
            store.change(|settings| settings.sight_hints += 1);
            drop(store);
            let again = Store::at(path.clone()).get();
            assert_eq!((again.keys, again.sight_hints), (keys, 1));
            assert_eq!(Some(again.map), crate::content::maps::Id::of("dam"));
        }
        fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn a_broken_file_is_put_aside_and_an_older_one_understood() {
        let path = file();
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "{ not json").unwrap();
        assert_eq!(Store::at(path.clone()).get(), Settings::default());
        assert!(path.with_extension("json.broken").exists());

        // Fields it lacks get their usual value, and impossible ones a possible one.
        fs::write(&path, r#"{"swim": 0.5, "field_of_view": 1000.0}"#).unwrap();
        let read = Store::at(path.clone()).get();
        assert_eq!((read.swim, read.field_of_view), (0.5, 90.0));
        assert_eq!(read.wobble, Settings::default().wobble);
        fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }
}
