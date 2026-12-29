//! The whole way of somebody new: sign in, install, play, update. The game is a small one.

mod world;

use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use anyhow::Result;
use backup::online::account::{FILE, Known};
use backup::online::messages::SignIn;
use backup_launcher::config::{Config, Online};
use backup_launcher::desk::{Desk, Doors};
use backup_launcher::folder::Folder;
use backup_launcher::sign_in::Keep;
use backup_launcher::view::{Does, View};
use serde_json::json;
use uuid::Uuid;
use world::releases::{Releases, tar};
use world::web::{Reply, serve};
use world::{PROGRAM, Scratch, game, provider};

/// The game's server, as much of it as is asked here.
#[derive(Default)]
struct There {
    signed_in: Mutex<Option<SignIn>>,
    sessions: AtomicU32,
    is_out: Mutex<bool>,
}

impl There {
    fn start(self: &Arc<Self>) -> String {
        let there = Arc::clone(self);
        serve(0, move |asked| {
            let token = asked.head.get("authorization").cloned().unwrap_or_default();
            let session = || {
                let count = there.sessions.fetch_add(1, Ordering::Relaxed);
                json!({ "token": format!("session {count}"), "lasts": 3600 })
            };
            let is_out = *there.is_out.lock().unwrap();
            match (asked.what.as_str(), token.as_str()) {
                ("POST /v1/sign_in", _) => {
                    let asks = serde_json::from_str(&asked.body).unwrap();
                    let old = there.signed_in.lock().unwrap().replace(asks);
                    let answer = json!({
                        "account": Uuid::new_v4(), "name": "Ann", "pass": "the pass",
                        "session": session(), "attached": old.is_none(),
                    });
                    Reply::ok(answer.to_string())
                }
                ("POST /v1/sessions", "Bearer the pass") if !is_out => {
                    Reply::ok(session().to_string())
                }
                ("DELETE /v1/sessions", "Bearer the pass") => {
                    *there.is_out.lock().unwrap() = true;
                    Reply::code(204)
                }
                ("GET /v1/people/counts", token) if token.starts_with("Bearer session") => {
                    Reply::ok(r#"{"friends":1,"notifications":1}"#)
                }
                _ => Reply::code(401),
            }
        })
    }
}

/// Goes wherever it is sent, like a browser in which somebody is signed in already.
fn browser(address: &str) -> Result<()> {
    let address = address.to_owned();
    std::thread::spawn(move || {
        // Some other page tries to be the answer first.
        let to = address.split("redirect_uri=").nth(1).unwrap();
        let to = to
            .split('&')
            .next()
            .unwrap()
            .replace("%3A", ":")
            .replace("%2F", "/");
        assert!(
            ureq::get(format!("{to}?code=evil&state=evil"))
                .call()
                .is_err()
        );
        let mut page = ureq::get(&address).call().unwrap();
        let page = page.body_mut().read_to_string().unwrap();
        assert!(page.contains("SIGNED IN"), "{page}");
    });
    Ok(())
}

struct Launcher {
    desk: Arc<Desk>,
    shown: Arc<Mutex<Vec<View>>>,
}

impl Launcher {
    fn open(folder: &Path, config: &Config) -> Self {
        let shown: Arc<Mutex<Vec<View>>> = Arc::default();
        let show = Arc::clone(&shown);
        let share = folder.join("share");
        let doors = Doors {
            browser: Box::new(browser),
            changed: Box::new(move |view| show.lock().unwrap().push(view.clone())),
            share: Box::new(move || Some(share.clone())),
        };
        let at = Folder::open(folder.join("launcher")).unwrap();
        let desk = Desk::new(config.clone(), at, Keep::Nowhere, doors);
        desk.open();
        Self { desk, shown }
    }

    /// Wait until the button says this, and return all that is shown.
    fn until(&self, button: &str) -> View {
        self.wait(button, |view| view.button == button)
    }

    fn wait(&self, what: &str, is_it: impl Fn(&View) -> bool) -> View {
        let since = Instant::now();
        loop {
            let view = self.desk.view();
            if is_it(&view) {
                return view;
            }
            assert!(
                since.elapsed() < Duration::from_secs(20),
                "no {what}: {view:?}"
            );
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

#[test]
fn from_signing_in_to_an_update() {
    let folder = Scratch::new();
    let releases = Releases::start(0);
    let there = Arc::new(There::default());
    let config = Config {
        releases: releases.address.clone(),
        key: releases.key.clone(),
        online: Some(Online {
            server: there.start(),
            issuer: provider::start(0, "Ann"),
            client_id: provider::CLIENT.into(),
        }),
    };
    let built = game(&folder.0, false);
    releases.release("0.6.0", tar("0.6.0", &[(PROGRAM, built)]));
    // Somebody has played before, without signing in.
    let (account, token) = (Uuid::new_v4(), "the old key".into());
    let path = folder.0.join("share").join(FILE);
    let server = &config.online.as_ref().unwrap().server;
    Known { account, token }.keep(&path, server).unwrap();
    let before = fs::read(&path).unwrap();

    let launcher = Launcher::open(&folder.0, &config);
    assert!(
        Folder::open(folder.0.join("launcher")).is_err(),
        "two of them"
    );
    let view = launcher.until("SIGN IN");
    assert_eq!((view.name, view.offline, view.changes), (None, None, None));
    launcher.desk.press(Does::Play);
    assert_eq!(
        launcher.desk.view().does,
        Does::SignIn,
        "that is not what it says"
    );
    // Nobody signs in without the old key while that cannot be read, such as a folder.
    let away = path.with_extension("away");
    fs::rename(&path, &away).unwrap();
    fs::create_dir(&path).unwrap();
    launcher.desk.press(Does::SignIn);
    let view = launcher.wait("reason", |view| view.is_bad);
    assert!(view.note.unwrap().contains("cannot be read"));
    assert!(there.signed_in.lock().unwrap().is_none());
    fs::remove_dir(&path).unwrap();
    fs::rename(&away, &path).unwrap();
    launcher.desk.press(Does::TryAgain);

    let view = launcher.until("INSTALL");
    assert_eq!(view.name.as_deref(), Some("Ann"));
    assert!(view.note.unwrap().contains("yours wherever you sign in"));
    assert_eq!(view.changes.unwrap().lines.len(), 2);
    let signed_in = there.signed_in.lock().unwrap().take().unwrap();
    assert_eq!(signed_in.key.as_deref(), Some("the old key"));
    assert_eq!(signed_in.id_token.split('.').count(), 3);
    assert_eq!(fs::read(&path).unwrap(), before, "it is only read");

    launcher.desk.press(Does::Install);
    let view = launcher.until("PLAY");
    assert_eq!(view.version.as_deref(), Some("0.6.0"));
    let downloaded = |view: &View| view.progress.is_some();
    assert!(launcher.shown.lock().unwrap().iter().any(downloaded));
    // It starts nothing by itself.
    let at = folder.0.join("launcher/games/0.6.0");
    assert!(!at.join("flags").exists());
    let view = launcher.wait("news", |view| view.news.is_some());
    assert_eq!(
        view.news.as_deref(),
        Some("1 friend online · 1 notification")
    );

    launcher.desk.messages();
    launcher.wait("game", |_| at.join("told").exists());
    let view = launcher.until("PLAY");
    assert_eq!(view.note, None);
    let read = |name: &str| fs::read_to_string(at.join(name)).unwrap();
    assert_eq!(read("flags").trim(), "--messages --from-launcher");
    let told = read("told");
    let told: Vec<_> = told.lines().collect();
    assert_eq!(told.len(), 2);
    assert!(
        told.iter()
            .all(|line| line.starts_with(r#"{"session":{"token":"session "#))
    );
    assert_ne!(told[0], told[1]);
    for secret in ["session ", "the pass", "the old key"] {
        assert!(!read("env").contains(secret) && !read("flags").contains(secret));
    }

    // A newer one comes out, and the download fails at first.
    releases.release("0.6.1", tar("0.6.1", &[(PROGRAM, game(&folder.0, true))]));
    *releases.how.lock().unwrap() = |file| Reply {
        cut: Some(9),
        ..Reply::ok(file)
    };
    drop(launcher);
    // The threads of that one are still asleep, so this one is somewhere else.
    let copy = folder.0.join("again");
    fs::create_dir_all(copy.join("launcher")).unwrap();
    for name in ["games", "installed.json"] {
        fs::rename(
            folder.0.join("launcher").join(name),
            copy.join("launcher").join(name),
        )
        .unwrap();
    }
    let launcher = Launcher::open(&copy, &config);
    let view = launcher.until("SIGN IN");
    assert_eq!(view.offline.as_deref(), Some("Play 0.6.0 offline"));
    launcher.desk.press(Does::SignIn);
    launcher.until("UPDATE");
    launcher.desk.press(Does::Update);
    let view = launcher.until("TRY AGAIN");
    assert_eq!(view.note.as_deref(), Some("The download broke off."));
    assert!(view.is_bad && view.offline.is_some());
    *releases.how.lock().unwrap() = Reply::ok;
    launcher.desk.press(Does::TryAgain);
    let view = launcher.until("PLAY");
    assert_eq!(view.version.as_deref(), Some("0.6.1"));

    launcher.desk.press(Does::Play);
    let view = launcher.wait("crash", |view| view.note.is_some());
    assert!(view.note.unwrap().contains("crashed"));

    // Out is out, here and there.
    launcher.desk.sign_out();
    launcher.until("SIGN IN");
    launcher.wait("end", |_| *there.is_out.lock().unwrap());
}

#[test]
fn a_newer_launcher_is_on_the_page_of_the_newest_release() {
    let folder = Scratch::new();
    let releases = Releases::start(0);
    *releases.launcher.lock().unwrap() = Some("99.0.0".into());
    let mut manifest = releases.manifest("0.6.0", b"", "zip");
    manifest["builds"] = json!({});
    releases.publish(&manifest);
    let config = Config {
        releases: releases.address.clone(),
        key: releases.key.clone(),
        online: None,
    };
    let opened: Arc<Mutex<Vec<String>>> = Arc::default();
    let open = Arc::clone(&opened);
    let doors = Doors {
        browser: Box::new(move |address| {
            open.lock().unwrap().push(address.into());
            anyhow::bail!("there is none")
        }),
        changed: Box::new(|_| {}),
        share: Box::new(|| None),
    };
    let at = Folder::open(folder.0.join("launcher")).unwrap();
    let desk = Desk::new(config, at, Keep::Nowhere, doors);
    desk.newer_launcher();
    assert!(opened.lock().unwrap().is_empty(), "nobody knows of one yet");
    desk.open();
    let since = Instant::now();
    while desk.view().launcher.is_none() {
        assert!(since.elapsed() < Duration::from_secs(20));
        std::thread::sleep(Duration::from_millis(10));
    }
    desk.newer_launcher();
    let page = format!("{}/latest", releases.address);
    assert_eq!(*opened.lock().unwrap(), [page.as_str()]);
    // Then they can at least read where it is.
    assert_eq!(desk.view().note, Some(format!("It is at {page}")));
}
