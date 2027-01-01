//! Guns that somebody wants to build again, under names of their own.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// The longest that a name can be, and the most that are kept.
pub const NAME: usize = 16;
pub const MOST: usize = 24;

/// A gun and what is on it. What is not known any more is kept, and told when it is asked for.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Preset {
    pub name: String,
    pub gun: String,
    /// The kinds by the names of their places. Of a magazine it is only which one, and not what is
    /// in it.
    #[serde(default)]
    pub parts: BTreeMap<String, String>,
    /// The slots of the rails that parts are in, by the names of the same places. Those of before there
    /// were any have none, and then each is where it goes by itself.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub slots: BTreeMap<String, u8>,
}

/// Those of a file as they are kept: no more of them and no longer names than there can be.
pub fn read(mut presets: Vec<Preset>) -> Vec<Preset> {
    presets.truncate(MOST);
    for preset in &mut presets {
        preset.name = preset.name.chars().take(NAME).collect();
    }
    presets
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::super::stash::Locker;
    use super::super::stash::tests::new_file;
    use super::*;

    #[test]
    fn presets_from_before_there_were_slots_are_read() {
        let old = r#"{"name": "Old", "gun": "placeholder:mk4",
            "parts": {"sight": "placeholder:mk4_irons"}}"#;
        let preset: Preset = serde_json::from_str(old).unwrap();
        assert_eq!((preset.parts.len(), preset.slots.len()), (1, 0));
        let again = serde_json::to_string(&preset).unwrap();
        assert!(!again.contains("slots"), "{again}");
    }

    /// Files from before there were any have none, and what nobody knows any more is kept as it is.
    #[test]
    fn presets_survive_a_restart_and_old_files_have_none() {
        let (folder, path) = new_file();
        let old = r#"{"version": 1, "money": 700, "things": [
            {"kind": "placeholder:mk7", "in": "worn", "slot": 0}]}"#;
        fs::write(&path, old).unwrap();
        let mut locker = Locker::at(path.clone()).unwrap();
        assert_eq!((locker.presets.len(), locker.money), (0, 700));
        let odd = Preset {
            name: "Night walk".into(),
            gun: "placeholder:no_such_gun".into(),
            parts: [("tail".into(), "placeholder:no_such_part".into())].into(),
            slots: [("tail".into(), 7)].into(),
        };
        locker.presets.push(odd.clone());
        locker.save();
        let again = Locker::at(path.clone()).unwrap();
        assert_eq!(again.presets, [odd]);
        assert_eq!(again.stash, locker.stash);
        // Another stash in place of this one does not take them away.
        let mut taken = again.clone();
        taken.take_over(again.stash.clone(), 5, again.made.clone());
        assert_eq!(Locker::at(path).unwrap().presets.len(), 1);
        fs::remove_dir_all(folder).unwrap();
    }
}
