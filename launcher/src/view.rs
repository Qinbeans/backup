//! What the window shows, worked out from what is known. The one button says what comes next.

use backup::online::version::Version;
use serde::{Deserialize, Serialize};

use crate::release::{Far, Latest, Manifest};
use crate::server::News;

pub const BEYOND: &str = "The newest release needs a newer launcher.";

/// What a press of the button does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Does {
    /// Nothing, for now.
    Wait,
    SignIn,
    Install,
    Update,
    Play,
    Cancel,
    /// What has just failed.
    TryAgain,
}

impl Does {
    fn says(self) -> &'static str {
        match self {
            Self::Wait => "ONE MOMENT",
            Self::SignIn => "SIGN IN",
            Self::Install => "INSTALL",
            Self::Update => "UPDATE",
            Self::Play => "PLAY",
            Self::Cancel => "CANCEL",
            Self::TryAgain => "TRY AGAIN",
        }
    }
}

/// What is going on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Busy {
    SigningIn,
    Installing(Far),
    /// It was cancelled, and is about to end.
    Stopping,
    Playing,
}

/// What came of looking for the newest release.
#[derive(Clone, Debug, PartialEq)]
pub enum Looked {
    NotYet,
    Found(Latest),
    /// And why.
    Failed(String),
}

/// Everything that the window goes by.
#[derive(Clone, Debug)]
pub struct Known {
    /// Whether there is a server to sign in to.
    pub is_online: bool,
    /// Who has signed in.
    pub name: Option<String>,
    /// Whether the server has answered.
    pub is_reached: bool,
    pub installed: Option<Version>,
    pub looked: Looked,
    pub busy: Option<Busy>,
    /// What has failed, and why.
    pub failed: Option<(Does, String)>,
    /// Something that went well, or not quite.
    pub said: Option<String>,
    pub news: Option<News>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct View {
    pub does: Does,
    pub button: &'static str,
    /// From 0 to 1, while something is on its way.
    pub progress: Option<f64>,
    /// A line under the button.
    pub note: Option<String>,
    pub is_bad: bool,
    pub changes: Option<Changes>,
    /// About friends and notifications, and whether a click opens them.
    pub news: Option<String>,
    pub opens: bool,
    /// To play all the same, without a server.
    pub offline: Option<String>,
    /// Where a newer launcher is there.
    pub launcher: Option<String>,
    pub name: Option<String>,
    pub version: Option<String>,
}

/// What an update brings.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Changes {
    pub title: String,
    pub lines: Vec<String>,
}

impl Known {
    fn newer(&self) -> Option<&Manifest> {
        match &self.looked {
            Looked::Found(Latest::Release(manifest)) => {
                let is_newer = self.installed.is_none_or(|here| here < manifest.version);
                is_newer.then_some(manifest)
            }
            _ => None,
        }
    }

    /// About a newer launcher than this one, if there is one.
    fn launcher(&self) -> Option<String> {
        match &self.looked {
            Looked::Found(Latest::Release(manifest)) => {
                let here = env!("CARGO_PKG_VERSION").parse::<Version>().ok();
                let there = manifest.launcher.filter(|there| Some(*there) > here)?;
                Some(format!("Get launcher {there}"))
            }
            Looked::Found(Latest::Beyond) => Some("Get the newest launcher".into()),
            _ => None,
        }
    }

    /// What comes next.
    pub fn does(&self) -> Does {
        match self.busy {
            Some(Busy::Playing | Busy::Stopping) => return Does::Wait,
            // From here on it takes only a moment, and is not stopped half way.
            Some(Busy::Installing(Far::Unpacking)) => return Does::Wait,
            Some(_) => return Does::Cancel,
            None => {}
        }
        if self.failed.is_some() {
            Does::TryAgain
        } else if self.looked == Looked::NotYet {
            Does::Wait
        } else if self.is_online && self.name.is_none() {
            Does::SignIn
        } else if self.newer().is_some() {
            match self.installed {
                None => Does::Install,
                Some(_) => Does::Update,
            }
        } else if self.installed.is_some() {
            Does::Play
        } else {
            Does::TryAgain
        }
    }

    fn button(&self, does: Does) -> &'static str {
        match self.busy {
            Some(Busy::Playing) => "PLAYING",
            Some(Busy::Installing(Far::Unpacking)) => "UNPACKING",
            _ => does.says(),
        }
    }

    fn note(&self, does: Does) -> Option<String> {
        let mega = |bytes: u64| bytes.div_ceil(1_000_000);
        match self.busy {
            Some(Busy::SigningIn) => return Some("Go on in your browser.".into()),
            Some(Busy::Installing(Far::Downloading(here, all))) => {
                return Some(format!("{} of {} MB", here / 1_000_000, mega(all)));
            }
            Some(_) => return None,
            None => {}
        }
        if let Some((_, why)) = &self.failed {
            return Some(why.clone());
        }
        if let Some(said) = &self.said {
            return Some(said.clone());
        }
        match (does, &self.looked) {
            (Does::Install | Does::Update, _) => {
                let build = self.newer()?.build()?;
                Some(format!("{} MB to download.", mega(build.size)))
            }
            (_, Looked::Found(Latest::Beyond)) => Some(BEYOND.into()),
            (Does::Play, Looked::Failed(_)) => {
                Some("Could not look for a newer version. You can play all the same.".into())
            }
            (Does::Play, Looked::Found(Latest::Release(_))) if self.is_online => {
                let lost = "The server does not answer. You can play, but offline.";
                (!self.is_reached).then(|| lost.into())
            }
            (Does::TryAgain, Looked::Failed(why)) => Some(why.clone()),
            (Does::TryAgain, _) => {
                let none = "The newest release cannot be installed from here yet.";
                Some(none.into())
            }
            _ => None,
        }
    }

    fn changes(&self) -> Option<Changes> {
        let is_known = !self.is_online || self.name.is_some();
        let manifest = self.newer().filter(|_| is_known)?;
        if self
            .busy
            .is_some_and(|busy| !matches!(busy, Busy::Installing(_)))
        {
            return None;
        }
        let name = manifest.name.as_ref();
        let name = name.map_or_else(String::new, |name| format!("  {name}"));
        Some(Changes {
            title: format!("{}{name}", manifest.version),
            lines: manifest.changes.clone(),
        })
    }

    pub fn view(&self) -> View {
        let does = self.does();
        let is_idle = self.busy.is_none();
        let news = self.news.filter(|_| self.name.is_some());
        let version = self.installed.map(|version| version.to_string());
        let offline = version.as_ref().filter(|_| {
            // Whoever can just play has no use for it.
            is_idle && !matches!(does, Does::Play | Does::Wait)
        });
        View {
            does,
            button: self.button(does),
            progress: match self.busy {
                Some(Busy::Installing(Far::Downloading(here, all))) => {
                    #[expect(clippy::cast_precision_loss)]
                    let share = here as f64 / all.max(1) as f64;
                    Some(share)
                }
                Some(Busy::Installing(Far::Unpacking)) => Some(1.0),
                _ => None,
            },
            note: self.note(does),
            is_bad: is_idle && does == Does::TryAgain,
            changes: self.changes(),
            news: news.map(|news| {
                let News {
                    friends,
                    notifications,
                } = news;
                format!(
                    "{friends} friend{} online · {notifications} notification{}",
                    if friends == 1 { "" } else { "s" },
                    if notifications == 1 { "" } else { "s" }
                )
            }),
            opens: does == Does::Play,
            offline: offline.map(|version| format!("Play {version} offline")),
            launcher: self.launcher().filter(|_| is_idle),
            name: self.name.clone(),
            version,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn known() -> Known {
        Known {
            is_online: true,
            name: Some("Ann".into()),
            is_reached: true,
            installed: "0.6.0".parse().ok(),
            looked: release("0.6.0"),
            busy: None,
            failed: None,
            said: None,
            news: None,
        }
    }

    fn release(version: &str) -> Looked {
        Looked::Found(Latest::Release(Manifest::plain(
            version.parse().unwrap(),
            48_000_001,
        )))
    }

    fn says(known: &Known) -> (&'static str, Option<String>) {
        let view = known.view();
        (view.button, view.note)
    }

    #[test]
    fn the_button_says_what_comes_next() {
        let mut now = known();
        (now.name, now.installed) = (None, None);
        assert_eq!(says(&now).0, "SIGN IN");
        assert_eq!(now.view().offline, None);
        now.name = Some("Ann".into());
        assert_eq!(says(&now), ("INSTALL", Some("49 MB to download.".into())));
        now.busy = Some(Busy::Installing(Far::Downloading(24_000_001, 48_000_001)));
        assert_eq!(says(&now), ("CANCEL", Some("24 of 49 MB".into())));
        assert_eq!(
            now.view().progress.map(|share| (share * 10.0).round()),
            Some(5.0)
        );
        (now.busy, now.installed) = (None, "0.6.0".parse().ok());
        assert_eq!(says(&now), ("PLAY", None));
        now.looked = release("0.6.1");
        assert_eq!(says(&now).0, "UPDATE");
        assert_eq!(now.view().offline.as_deref(), Some("Play 0.6.0 offline"));
        assert_eq!(now.view().changes.unwrap().title, "0.6.1");
        now.failed = Some((Does::Update, "The download broke off".into()));
        assert_eq!(
            says(&now),
            ("TRY AGAIN", Some("The download broke off".into()))
        );
        assert!(now.view().is_bad);
        now.busy = Some(Busy::Playing);
        assert_eq!((now.does(), now.view().button), (Does::Wait, "PLAYING"));
    }

    #[test]
    fn one_can_play_whatever_does_not_answer() {
        let mut now = known();
        now.looked = Looked::Failed("nobody there".into());
        let (button, note) = says(&now);
        assert_eq!(button, "PLAY");
        assert!(note.unwrap().contains("play all the same"));
        // An older release that says nothing is no reason to say anything.
        now.looked = Looked::Found(Latest::Silent);
        assert_eq!(says(&now), ("PLAY", None));
        now.looked = release("0.5.0");
        assert_eq!(says(&now), ("PLAY", None));
        now.is_reached = false;
        assert!(says(&now).1.unwrap().contains("offline"));
        // Without a server there is nobody to sign in to.
        (now.is_online, now.name) = (false, None);
        assert_eq!(says(&now), ("PLAY", None));
    }

    #[test]
    fn without_a_game_there_is_a_reason() {
        let mut now = known();
        now.installed = None;
        now.looked = Looked::Found(Latest::Silent);
        assert_eq!(says(&now).0, "TRY AGAIN");
        assert!(
            says(&now)
                .1
                .unwrap()
                .contains("cannot be installed from here yet")
        );
        now.looked = Looked::Failed("nobody there".into());
        assert_eq!(says(&now), ("TRY AGAIN", Some("nobody there".into())));
    }

    #[test]
    fn a_newer_launcher_can_be_had() {
        let with = |launcher: &str| {
            let mut now = known();
            let Looked::Found(Latest::Release(manifest)) = &mut now.looked else {
                unreachable!()
            };
            manifest.launcher = launcher.parse().ok();
            now
        };
        for old in ["", "0.0.1", env!("CARGO_PKG_VERSION")] {
            assert_eq!(with(old).view().launcher, None, "{old}");
        }
        let mut now = with("99.0.0");
        assert_eq!(now.view().launcher.as_deref(), Some("Get launcher 99.0.0"));
        assert_eq!(says(&now), ("PLAY", None));
        now.busy = Some(Busy::Playing);
        assert_eq!(now.view().launcher, None);

        // One that this launcher cannot even read.
        let mut now = known();
        now.looked = Looked::Found(Latest::Beyond);
        assert_eq!(says(&now), ("PLAY", Some(BEYOND.into())));
        assert!(now.view().launcher.is_some());
        now.installed = None;
        assert_eq!(says(&now), ("TRY AGAIN", Some(BEYOND.into())));
    }

    #[test]
    fn friends_are_counted_in_words() {
        let mut now = known();
        assert_eq!(now.view().news, None);
        now.news = Some(News {
            friends: 1,
            notifications: 2,
        });
        let view = now.view();
        assert_eq!(
            view.news.as_deref(),
            Some("1 friend online · 2 notifications")
        );
        assert!(view.opens);
        // Then the game has to be brought up to date first.
        now.looked = release("0.7.0");
        assert!(!now.view().opens);
    }
}
