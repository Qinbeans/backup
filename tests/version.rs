//! Games and recordings of one minor version all go together. So what decides how a raid goes
//! may only change along with it.
//!
//! Only a patch that cannot wait may change it, and then game and server have to be updated together:
//! that is said in `Version::SINCE`, and games of before are told to update.
//!
//! When this fails: raise the minor version in `Cargo.toml`, unless that was done since the last
//! release, and run `WRITE_VERSION=1 cargo test --test version`.

use std::path::Path;

use backup::online::{book, messages};

#[test]
fn other_rules_or_numbers_are_another_minor_version() {
    let version = env!("CARGO_PKG_VERSION");
    let (minor, _) = version.rsplit_once('.').expect("a version");
    let now = format!(
        "version {minor}\nrecording {}\nmessages {}\nrules {:016x}\nnumbers {:016x}\n",
        backup_recording::FORMAT,
        messages::VERSION,
        backup_recording::RULES,
        book::numbers().expect("the pack"),
    );
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/version.txt");
    if std::env::var_os("WRITE_VERSION").is_some() {
        std::fs::write(&path, &now).expect("writing it");
    }
    let known = std::fs::read_to_string(&path).unwrap_or_default();
    assert_eq!(
        known.replace('\r', ""),
        now,
        "the rules, the pack's numbers or the messages are not those of {minor}: see tests/version.rs"
    );
}
