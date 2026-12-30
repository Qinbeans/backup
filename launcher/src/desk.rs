//! What the launcher knows and does. Everything that takes time is done by threads of its own, and
//! whoever shows it is told whenever something is different.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::Builder;
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use backup::online::account;
use backup::online::launcher::MESSAGES;
use backup::online::messages::{Session, SignIn};
use backup::online::version::Version;

use crate::config::{Config, Online};
use crate::folder::Folder;
use crate::game;
use crate::release::{self, Far, Installed, Latest, Stopped};
use crate::server::{Failed, News, Server};
use crate::sign_in::{Keep, Kept, PORTS, Provider};
use crate::view::{BEYOND, Busy, Does, Known, Looked, View};

/// How often friends are counted, and how often that is until a newer version is looked for.
const COUNTS: Duration = Duration::from_secs(60);
const LOOKS: u32 = 30;
/// The game takes the flags of `backup::online::launcher` from this version on.
const TALKS: &str = "0.6.0-rc1";
const OWN: &str =
    "What you have had here so far cannot be read. Close whatever uses it and try again";

type Browser = dyn Fn(&str) -> Result<()> + Send + Sync;
type Changed = dyn Fn(&View) + Send + Sync;
type Share = dyn Fn() -> Option<PathBuf> + Send + Sync;

/// What is outside. Tests have something else there.
pub struct Doors {
    /// Opens an address in the browser.
    pub browser: Box<Browser>,
    /// Is told what to show, whenever that is something else.
    pub changed: Box<Changed>,
    /// The folder of what the player owns. It is only read, and a game may move it.
    pub share: Box<Share>,
}

struct State {
    known: Known,
    installed: Installed,
    kept: Option<Kept>,
    session: Option<(Session, Instant)>,
    shown: Option<View>,
}

pub struct Desk {
    config: Config,
    /// Held so that no other launcher works there.
    folder: Folder,
    keep: Keep,
    doors: Doors,
    state: Mutex<State>,
    cancel: AtomicBool,
}

/// The end of an error that players are told. All of it is in the log.
fn reason(error: &anyhow::Error) -> String {
    let text = error.to_string();
    match text.ends_with(['.', '?', '!']) {
        true => text,
        false => format!("{text}."),
    }
}

impl Desk {
    pub fn new(config: Config, folder: Folder, keep: Keep, doors: Doors) -> Arc<Self> {
        let installed = Installed::open(&folder.path);
        let known = Known {
            is_online: config.online.is_some(),
            name: None,
            is_reached: false,
            installed: installed.version(),
            looked: Looked::NotYet,
            busy: None,
            failed: None,
            said: None,
            news: None,
        };
        Arc::new(Self {
            config,
            folder,
            keep,
            doors,
            state: Mutex::new(State {
                known,
                installed,
                kept: None,
                session: None,
                shown: None,
            }),
            cancel: AtomicBool::new(false),
        })
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn view(&self) -> View {
        self.state().known.view()
    }

    /// Change what is known, and show it.
    fn change<T>(&self, change: impl FnOnce(&mut State) -> T) -> T {
        let mut state = self.state();
        let result = change(&mut state);
        let view = state.known.view();
        if state.shown.as_ref() != Some(&view) {
            state.shown = Some(view.clone());
            drop(state);
            (self.doors.changed)(&view);
        }
        result
    }

    fn spawn(self: &Arc<Self>, name: &str, work: impl FnOnce(&Arc<Self>) + Send + 'static) {
        let desk = Arc::clone(self);
        let thread = Builder::new().name(name.into());
        if let Err(error) = thread.spawn(move || work(&desk)) {
            tracing::error!(event = "launcher_failed", %error);
        }
    }

    /// Find out how things are, and go on doing so.
    pub fn open(self: &Arc<Self>) {
        self.spawn("looks", |desk| {
            desk.remember();
            loop {
                if !desk.is_busy() {
                    desk.look();
                }
                for _ in 0..LOOKS {
                    desk.count();
                    std::thread::sleep(COUNTS);
                }
            }
        });
    }

    fn is_busy(&self) -> bool {
        self.state().known.busy.is_some()
    }

    fn online(&self) -> Option<(&Online, Server)> {
        let online = self.config.online.as_ref()?;
        Some((online, Server::new(&online.server)))
    }

    /// Whoever has signed in the last time still is.
    fn remember(&self) {
        if self.config.online.is_none() {
            return;
        }
        let kept = self.keep.read().unwrap_or_else(|error| {
            let reason = format!("{error:#}");
            tracing::warn!(event = "passwords_failed", reason);
            None
        });
        self.change(|state| {
            state.known.name = kept.as_ref().map(|kept| kept.name.clone());
            state.kept = kept;
        });
    }

    fn look(&self) {
        let looked = match release::look(&self.config.releases, &self.config.key) {
            Ok(latest) => {
                let version = match &latest {
                    Latest::Release(manifest) => Some(manifest.version.to_string()),
                    Latest::Beyond | Latest::Silent => None,
                };
                tracing::info!(event = "release_found", version);
                Looked::Found(latest)
            }
            Err(error) => {
                tracing::warn!(event = "release_failed", reason = format!("{error:#}"));
                Looked::Failed(reason(&error))
            }
        };
        self.change(|state| state.known.looked = looked);
    }

    /// A session that is good for a while. None if there is none now.
    fn session(&self, new: bool) -> Option<Session> {
        let (_, server) = self.online()?;
        let pass = {
            let state = self.state();
            if let Some((session, since)) = &state.session
                && !new
                && since.elapsed() * 2 < Duration::from_secs(session.lasts.into())
            {
                return Some(session.clone());
            }
            state.kept.as_ref()?.pass.clone()
        };
        let session = server.session(&pass);
        let is_still_theirs = |state: &State| {
            let kept = state.kept.as_ref();
            kept.is_some_and(|kept| kept.pass == pass)
        };
        self.change(|state| {
            state.known.is_reached = !matches!(session, Err(Failed::Later(_)));
            match session {
                // Somebody else may have signed in meanwhile.
                _ if !is_still_theirs(state) => None,
                Ok(session) => {
                    state.session = Some((session.clone(), Instant::now()));
                    Some(session)
                }
                Err(Failed::Out) => {
                    tracing::info!(event = "pass_ended");
                    state.out();
                    state.known.said = Some("You have to sign in again.".into());
                    None
                }
                Err(Failed::Later(error)) => {
                    let reason = format!("{error:#}");
                    tracing::info!(event = "session_failed", reason);
                    None
                }
            }
        })
    }

    /// Friends and notifications.
    fn count(&self) {
        let news = || -> Option<News> {
            let session = self.session(false)?;
            let (_, server) = self.online()?;
            match server.news(&session.token) {
                Ok(news) => Some(news),
                Err(error) => {
                    let reason = format!("{error:#}");
                    tracing::debug!(event = "news_failed", reason);
                    None
                }
            }
        };
        let news = news();
        self.change(|state| state.known.news = news);
    }

    /// The button was pressed, when it said this.
    pub fn press(self: &Arc<Self>, said: Does) {
        let does = {
            let state = self.state();
            // It may have become something else just before.
            if state.known.does() != said {
                return;
            }
            match (&state.known.failed, said) {
                (Some((what, _)), Does::TryAgain) => Some(*what),
                (None, Does::TryAgain) => None,
                _ => Some(said),
            }
        };
        match does {
            // It was looking that has failed.
            None => {
                self.change(|state| state.known.looked = Looked::NotYet);
                self.spawn("looks-again", |desk| desk.look());
            }
            Some(Does::SignIn) => self.sign_in(),
            Some(Does::Install | Does::Update) => self.install(),
            Some(Does::Play) => self.play(true, false),
            Some(Does::Cancel) => {
                self.cancel.store(true, Ordering::Relaxed);
                self.change(|state| state.known.busy = Some(Busy::Stopping));
            }
            Some(Does::Wait | Does::TryAgain) => {}
        }
    }

    /// Begin with something, unless there is something else going on.
    fn begin(&self, busy: Busy) -> bool {
        self.change(|state| {
            let known = &mut state.known;
            if known.busy.is_some() {
                return false;
            }
            (known.busy, known.failed, known.said) = (Some(busy), None, None);
            self.cancel.store(false, Ordering::Relaxed);
            true
        })
    }

    /// It is over. `what` can be tried again if it has failed.
    fn end(&self, what: Does, done: Result<Option<String>, Stopped>) {
        self.change(|state| {
            state.known.busy = None;
            match done {
                Ok(said) => state.known.said = said,
                Err(Stopped::Cancelled) => {}
                Err(Stopped::Failed(error)) => {
                    let reason = reason(&error);
                    tracing::warn!(
                        event = "launcher_failed",
                        ?what,
                        reason = format!("{error:#}")
                    );
                    state.known.failed = Some((what, reason));
                }
            }
        });
    }

    fn sign_in(self: &Arc<Self>) {
        if self.begin(Busy::SigningIn) {
            self.spawn("signs-in", |desk| {
                let done = desk.signed_in();
                let is_in = done.is_ok();
                desk.end(Does::SignIn, done);
                if is_in {
                    desk.count();
                }
            });
        }
    }

    fn signed_in(&self) -> Result<Option<String>, Stopped> {
        let (online, server) = self.online().context("There is no server")?;
        // The account that the game has made for itself, before there was signing in. Without it,
        // they would not keep what they have.
        let share = (self.doors.share)();
        let old =
            share.map(|share| account::Known::read(&share.join(account::FILE), &online.server));
        let old = old.transpose().context(OWN)?.flatten();
        let provider = Provider::find(&online.issuer, &online.client_id)?;
        let proof = provider.sign_in(&PORTS, &self.doors.browser, &self.cancel)?;
        let signed = server.sign_in(&SignIn {
            id_token: proof.id_token,
            nonce: proof.nonce,
            key: old.map(|old| old.token),
        })?;
        tracing::info!(event = "signed_in", account = %signed.account, attached = signed.attached);
        let (name, pass) = (signed.name, signed.pass);
        let kept = Kept { name, pass };
        let is_kept = self.keep.write(&kept);
        self.change(|state| {
            state.known.name = Some(kept.name.clone());
            state.known.is_reached = true;
            state.kept = Some(kept);
            state.session = Some((signed.session, Instant::now()));
        });
        if let Err(error) = is_kept {
            let reason = format!("{error:#}");
            tracing::warn!(event = "passwords_failed", reason);
            let said = "Your system has no place for passwords, so next time you sign in again.";
            return Ok(Some(said.into()));
        }
        let mine = "What you have had here so far is yours wherever you sign in.";
        Ok(signed.attached.then(|| mine.into()))
    }

    pub fn sign_out(self: &Arc<Self>) {
        if self.is_busy() {
            return;
        }
        let kept = self.change(|state| {
            let kept = state.kept.take();
            state.out();
            kept
        });
        self.spawn("signs-out", move |desk| {
            if let Err(error) = desk.keep.forget() {
                let reason = format!("{error:#}");
                tracing::warn!(event = "passwords_failed", reason);
            }
            if let (Some(kept), Some((_, server))) = (kept, desk.online())
                && let Err(error) = server.sign_out(&kept.pass)
            {
                let reason = format!("{error:#}");
                tracing::warn!(event = "sign_out_failed", reason);
            }
        });
    }

    fn install(self: &Arc<Self>) {
        if self.begin(Busy::Installing(Far::Downloading(0, 1))) {
            self.spawn("installs", |desk| {
                let done = desk.installed();
                desk.end(Does::Update, done.map(|()| None));
                desk.count();
            });
        }
    }

    fn installed(&self) -> Result<(), Stopped> {
        // It may have been a while since it was looked for, and this may be a second try.
        self.look();
        let looked = self.state().known.looked.clone();
        let manifest = match looked {
            Looked::Found(Latest::Release(manifest)) => manifest,
            Looked::Found(Latest::Beyond) => return Err(anyhow::anyhow!(BEYOND).into()),
            _ => return Err(anyhow::anyhow!("The releases could not be reached").into()),
        };
        let mut installed = Installed::open(&self.folder.path);
        let mut shown = 0;
        release::install(&manifest, &mut installed, &self.cancel, |far| {
            // The window is told of every hundredth.
            if let Far::Downloading(here, all) = far {
                let now = 1 + here * 100 / all.max(1);
                if std::mem::replace(&mut shown, now) == now {
                    return;
                }
            }
            self.change(|state| {
                // It says so for as long as it takes to stop.
                if state.known.busy != Some(Busy::Stopping) {
                    state.known.busy = Some(Busy::Installing(far));
                }
            });
        })?;
        let version = manifest.version.to_string();
        tracing::info!(event = "installed", game = version);
        self.change(|state| {
            state.known.installed = installed.version();
            state.installed = installed;
        });
        Ok(())
    }

    /// Start the game, perhaps with Messages open.
    pub fn messages(self: &Arc<Self>) {
        if self.view().opens {
            self.play(true, true);
        }
    }

    /// Open the page with the newest launcher. Whoever plays has put this one there by hand or with
    /// their system, and can do the same with that one.
    pub fn newer_launcher(&self) {
        if self.view().launcher.is_none() {
            return;
        }
        let page = format!("{}/latest", self.config.releases);
        if let Err(error) = (self.doors.browser)(&page) {
            let reason = format!("{error:#}");
            tracing::warn!(event = "browser_failed", reason);
            self.change(|state| state.known.said = Some(format!("It is at {page}")));
        }
    }

    pub fn play_offline(self: &Arc<Self>) {
        if self.view().offline.is_some() {
            self.play(false, false);
        }
    }

    fn play(self: &Arc<Self>, online: bool, messages: bool) {
        if !self.begin(Busy::Playing) {
            return;
        }
        self.spawn("plays", move |desk| {
            let played = desk.played(online, messages);
            desk.end(Does::Play, played.map_err(Stopped::Failed));
            desk.look();
            desk.count();
        });
    }

    fn played(&self, online: bool, messages: bool) -> Result<Option<String>> {
        let (program, version) = {
            let state = self.state();
            let program = state.installed.program();
            (
                program.context("The game is gone")?,
                state.installed.version(),
            )
        };
        // Older ones would not start with a flag that they do not know.
        let talks = TALKS.parse::<Version>().ok() <= version;
        let is_in = self.state().kept.is_some();
        let mut session = || self.session(true);
        let session: Option<&mut dyn FnMut() -> Option<Session>> = match online && talks && is_in {
            true => Some(&mut session),
            false => None,
        };
        let flags: &[&str] = if messages && talks { &[MESSAGES] } else { &[] };
        let game = version.map(|version| version.to_string());
        tracing::info!(event = "game_opened", game, online = session.is_some());
        let ended = game::play(&program, flags, session)?;
        tracing::info!(event = "game_over", ended = %ended);
        let crashed = "The game has crashed. Its log says why.";
        Ok((!ended.success()).then(|| crashed.into()))
    }
}

impl State {
    /// Nobody has signed in any more.
    fn out(&mut self) {
        (self.kept, self.session) = (None, None);
        (self.known.name, self.known.news) = (None, None);
    }
}
