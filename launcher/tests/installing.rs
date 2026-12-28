//! From a release to a game on this computer, and all that can go wrong on the way.

mod world;

use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use backup_launcher::release::{Far, Installed, Latest, Stopped, install, look};
use world::releases::{Releases, pressed, tar, zip};
use world::web::Reply;
use world::{PROGRAM, Scratch};

const GAME: [(&str, &str); 2] = [(PROGRAM, "the game"), ("packs/core/a.json", "{}")];

fn try_it(releases: &Releases, folder: &Path) -> Result<(), String> {
    let latest = look(&releases.address, &releases.key).map_err(|error| format!("{error:#}"))?;
    let Latest::Release(manifest) = latest else {
        return Err("silent".into());
    };
    let mut installed = Installed::open(folder);
    match install(&manifest, &mut installed, &AtomicBool::new(false), |_| {}) {
        Ok(()) => Ok(()),
        Err(Stopped::Cancelled) => Err("cancelled".into()),
        Err(Stopped::Failed(error)) => Err(format!("{error:#}")),
    }
}

/// The version that would be played, if all of it is there.
fn plays(folder: &Path) -> Option<String> {
    let installed = Installed::open(folder);
    let program = installed.program()?;
    assert_eq!(fs::read_to_string(&program).unwrap(), "the game");
    assert!(program.with_file_name("packs/core/a.json").is_file());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            program.metadata().unwrap().permissions().mode() & 0o777,
            0o755
        );
    }
    Some(installed.version()?.to_string())
}

fn games(folder: &Path) -> Vec<String> {
    let all = fs::read_dir(folder.join("games")).unwrap();
    let mut all: Vec<_> = all
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    all.sort();
    all
}

#[test]
fn each_version_is_beside_the_one_before() {
    let (releases, folder) = (Releases::start(0), Scratch::new());
    let folder = &folder.0;
    // As with those before 0.6.0.
    assert_eq!(try_it(&releases, folder), Err("silent".into()));
    assert_eq!(plays(folder), None);
    for version in ["0.6.0", "0.6.1", "0.7.0"] {
        releases.release(version, tar(version, &GAME));
        assert_eq!(try_it(&releases, folder), Ok(()));
        assert_eq!(plays(folder).as_deref(), Some(version));
    }
    assert_eq!(games(folder), ["0.6.1", "0.7.0"]);
    assert!(!folder.join("download").exists());
    // Without the newest there is the one before.
    fs::remove_dir_all(folder.join("games/0.7.0")).unwrap();
    assert_eq!(plays(folder).as_deref(), Some("0.6.1"));
}

#[test]
fn an_archive_for_windows_is_unpacked_too() {
    let (releases, folder) = (Releases::start(0), Scratch::new());
    let archive = zip("0.6.0", &GAME);
    let manifest = releases.manifest("0.6.0", &archive, "zip");
    releases.publish(&manifest);
    let url = manifest["builds"]
        .as_object()
        .unwrap()
        .values()
        .next()
        .unwrap()["url"]
        .clone();
    let path = url
        .as_str()
        .unwrap()
        .strip_prefix(&releases.address)
        .unwrap();
    releases.put(&path[1..], archive);
    assert_eq!(try_it(&releases, &folder.0), Ok(()));
    assert_eq!(plays(&folder.0).as_deref(), Some("0.6.0"));
}

#[test]
fn whatever_goes_wrong_the_old_one_is_still_there() {
    let (releases, folder) = (Releases::start(0), Scratch::new());
    let folder = &folder.0;
    releases.release("0.6.0", tar("0.6.0", &GAME));
    try_it(&releases, folder).unwrap();

    let long = "x".repeat(300_000);
    let next = tar("0.6.1", &[GAME[0], GAME[1], ("long", &long)]);
    let fails = |why: &str| {
        let error = try_it(&releases, folder).unwrap_err();
        assert!(error.contains(why), "{error}, and not {why}");
        assert_eq!(plays(folder).as_deref(), Some("0.6.0"), "{why}");
        assert_eq!(games(folder), ["0.6.0"], "{why}");
        assert!(!folder.join("download").exists(), "{why}");
    };

    releases.release("0.6.1", next.clone());
    let sent = |how: fn(Vec<u8>) -> Reply| *releases.how.lock().unwrap() = how;
    sent(|file| Reply {
        cut: Some(file.len() / 2),
        ..Reply::ok(file)
    });
    fails("The download broke off");
    sent(|file| Reply::ok(&file[..file.len() - 1]));
    fails("The download is broken");
    sent(|file| Reply::ok([&file[..], b"more"].concat()));
    fails("The download is broken");
    sent(|mut file| {
        let half = file.len() / 2;
        file[half] ^= 1;
        Reply::ok(file)
    });
    fails("The download is broken");
    sent(|_| Reply::code(503));
    fails("The download broke off");
    sent(Reply::ok);

    // Whole and signed, but not what it should be.
    for (what, archive) in [
        ("cannot be unpacked", next[..next.len() / 2].to_vec()),
        ("cannot be unpacked", b"nothing of the kind".to_vec()),
        ("There is no game", tar("0.6.1", &GAME[1..])),
        ("cannot be unpacked", outside()),
        ("cannot be unpacked", link()),
    ] {
        releases.release("0.6.1", archive);
        fails(what);
    }
    assert!(!folder.parent().unwrap().join("evil").exists());

    releases.release("0.6.1", next);
    assert_eq!(try_it(&releases, folder), Ok(()));
    assert_eq!(plays(folder).as_deref(), Some("0.6.1"));
}

/// With a file that would be beside the folder.
fn outside() -> Vec<u8> {
    let mut head = tar::Header::new_gnu();
    // The library would not write such a name by itself.
    let name = b"backup/../../../../evil";
    head.as_mut_bytes()[..name.len()].copy_from_slice(name);
    head.set_size(4);
    head.set_mode(0o644);
    head.set_cksum();
    let mut tar = tar::Builder::new(Vec::new());
    tar.append(&head, &b"evil"[..]).unwrap();
    pressed(&tar.into_inner().unwrap())
}

fn link() -> Vec<u8> {
    let mut head = tar::Header::new_gnu();
    head.set_entry_type(tar::EntryType::Symlink);
    head.set_size(0);
    let mut tar = tar::Builder::new(Vec::new());
    tar.append_link(&mut head, "backup/packs", "/tmp").unwrap();
    pressed(&tar.into_inner().unwrap())
}

#[test]
fn only_what_we_have_signed_is_believed() {
    let (releases, folder) = (Releases::start(0), Scratch::new());
    let archive = tar("0.6.0", &GAME);
    let good = releases.manifest("0.6.0", &archive, "tar.zst");
    let fails = |why: &str| {
        let error = look(&releases.address, &releases.key).unwrap_err();
        assert!(
            format!("{error:#}").contains(why),
            "{error:#}, and not {why}"
        );
    };
    releases.publish(&good);
    let other = Releases::start(0);
    assert!(look(&releases.address, &other.key).is_err());
    assert!(look(&releases.address, "").is_err());

    // Changed afterwards.
    let text = good.to_string();
    let changed = text.replace("Deer", "Dear");
    releases.put("latest/download/manifest.json", changed.into());
    fails("not signed by us");
    let signed = other.sign(&text);
    releases.put("latest/download/manifest.json", text.into());
    releases.put("latest/download/manifest.json.minisig", signed.into());
    fails("not signed by us");

    // Signed, but nothing that we would do.
    let with = |name: &str, value: serde_json::Value| {
        let mut manifest = good.clone();
        manifest[name] = value;
        releases.publish(&manifest);
    };
    with("schema", 2.into());
    let beyond = look(&releases.address, &releases.key);
    assert_eq!(beyond.unwrap(), Latest::Beyond);
    with("version", "../../0".into());
    fails("is no version");
    with("notes", "https://example.org/".into());
    fails("somewhere else");
    let elsewhere = good["builds"].to_string();
    let elsewhere = elsewhere.replace("/releases/", "/others/");
    with("builds", serde_json::from_str(&elsewhere).unwrap());
    fails("somewhere else");
    // There is one, but not for this computer.
    with("builds", serde_json::json!({}));
    let error = try_it(&releases, &folder.0).unwrap_err();
    assert!(error.contains("none for this computer"), "{error}");
}

#[test]
fn a_download_can_be_cancelled() {
    let (releases, folder) = (Releases::start(0), Scratch::new());
    releases.release("0.6.0", tar("0.6.0", &GAME));
    // Nothing comes for longer than anybody would wait.
    *releases.how.lock().unwrap() = |file| Reply {
        pause: Some(10),
        ..Reply::ok(file)
    };
    let Latest::Release(manifest) = look(&releases.address, &releases.key).unwrap() else {
        panic!("silent");
    };
    let mut installed = Installed::open(&folder.0);
    let (cancel, since) = (AtomicBool::new(false), Instant::now());
    let done = install(&manifest, &mut installed, &cancel, |far| {
        if matches!(far, Far::Downloading(1.., _)) {
            cancel.store(true, Ordering::Relaxed);
        }
    });
    assert!(matches!(done, Err(Stopped::Cancelled)), "{done:?}");
    assert!(since.elapsed() < Duration::from_secs(3));
    assert_eq!(plays(&folder.0), None);
    assert!(!folder.0.join("download").exists());
}

/// The archive of 0.5.0 as GitHub sends it, with a manifest of our own as it has none.
#[test]
#[ignore = "downloads 24 MB from GitHub"]
#[cfg(target_os = "linux")]
fn a_real_release_is_installed() {
    const REAL: &str = "https://github.com/Qinbeans/backup/releases";
    const FILE: &str = "backup-0.5.0-linux-x86_64.tar.zst";
    let (releases, folder) = (Releases::start(0), Scratch::new());
    let text = serde_json::json!({
        "schema": 1,
        "version": "0.5.0",
        "notes": format!("{REAL}/tag/v0.5.0"),
        "builds": { "linux-x86_64": {
            "url": format!("{REAL}/download/v0.5.0/{FILE}"),
            "size": 23_954_994,
            "sha256": "30dd56ad322ab80920b7b3bbf7a4d90f0c3d6d997bda824f5c40d81401340e84",
        } },
    });
    let text = text.to_string();
    let signature = releases.sign(&text);
    let latest = Latest::read(&text, &signature, &releases.key, REAL).unwrap();
    let Latest::Release(manifest) = latest else {
        panic!("{latest:?}");
    };
    let mut installed = Installed::open(&folder.0);
    install(&manifest, &mut installed, &AtomicBool::new(false), |_| {}).unwrap();
    let said = std::process::Command::new(installed.program().unwrap())
        .arg("--version")
        .output();
    let said = String::from_utf8(said.unwrap().stdout).unwrap();
    assert!(said.starts_with("backup 0.5.0"), "{said}");
}
