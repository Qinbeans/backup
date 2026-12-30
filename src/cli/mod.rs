//! The command line.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use anyhow::{Error, Result, ensure};
use backup_sim::time::Time;
use beam::App;
use clap::{Parser, ValueEnum};
use uuid::Uuid;

use crate::config::{paths, release};
use crate::content::kit::Kit;
use crate::content::maps;
use crate::content::pack::Air;
use crate::content::recipes;
use crate::menus::screens::{Mode, Screen, Tab};
use crate::online::launcher::Launcher;
use crate::online::{Keeper, Online};
use crate::raid::{self, Acting, Appears, Hurt, Loading, Script, Setup, Start};
use crate::render::shaders::ScreenShader;
use crate::splash;
use crate::stage::Stage;
use crate::storage::character::Sheet;
use crate::storage::file::{Advice, Unreadable};
use crate::storage::moving;
use crate::storage::settings::Store;
use crate::storage::stash::Locker;
use crate::utils::frames::Frames;
use crate::utils::now::Now;
use crate::{logging, menus, render};

/// Backup: a small first-person extraction shooter.
#[derive(Debug, Parser)]
#[command(version = release::title())]
pub struct Cli {
    /// Close after this many frames
    #[arg(long, value_name = "N", value_parser = clap::value_parser!(u32).range(1..))]
    frames: Option<u32>,
    /// Save a picture of the window as a PNG: of the last frame, or without --frames of
    /// the 60th
    #[arg(long, value_name = "PATH", value_parser = png)]
    shot: Option<PathBuf>,
    /// With --shot: more pictures, of the frames with these numbers, such as 60,90. Each has its number before
    /// the .png
    #[arg(long, value_name = "N,N", value_delimiter = ',', requires = "shot")]
    shots_at: Vec<u32>,
    /// Where to go: factory, forest, dam, moor, carpathia or another of packs/core/maps. Without this it is the factory
    /// if waves come, or else a room to try things in, and in the menus where one went last
    #[arg(long, value_name = "NAME", value_parser = map)]
    map: Option<maps::Id>,
    /// What differs from raid to raid in the level goes by this number, such as crates, lamps and
    /// trees. Without it each raid from the menus has its own, and the others have 1
    #[arg(long, value_name = "N")]
    seed: Option<u64>,
    /// What time it is in the game, such as 21:30. Without it, raids from the menus go by the clock
    /// that all players have, and the others begin at noon
    #[arg(long, value_name = "HH:MM", value_parser = time)]
    time: Option<Time>,
    /// Open this screen at once
    #[arg(long, value_enum, default_value_t = Opening::Splash)]
    screen: Opening,
    /// Start in the room, at this place in metres and degrees; more pitch is up. Y is how high up
    /// the feet are, for the upper floor of the factory
    #[arg(long, value_name = "X,Z,YAW,PITCH[,Y]", value_parser = start, allow_hyphen_values = true)]
    start: Option<Start>,
    /// With --start or --screen room: keep aiming down the sights, to look at them
    #[arg(long)]
    aim: bool,
    /// With --start or --screen room: press things by itself, such as
    /// 20:fire,40:fire*30,90:reload. The first number is the step, the last how many steps it
    /// is held, and every frame is one step then. There are fire, mode, reload, check, aim,
    /// look, count, chamber, throw, choose (another grenade), under (the launcher there), left, right, change, walk, sprint, jump, crouch, prone, search, inventory, take, drop and follow, which looks at the nearest enemy
    /// or else at the way out. With fight one shoots at everybody in sight, and with proof nothing
    /// hurts for long and magazines stay full: 1:fight*90000,1:proof*90000 plays a whole raid
    #[arg(long, value_name = "STEP:ACT,...")]
    act: Option<Script>,
    /// With --start or --screen room: so many made-up friends are there too, up to 3. They stay with one and
    /// shoot at whoever they see
    #[arg(long, value_name = "N", default_value_t = 0, value_parser = clap::value_parser!(u8).range(0..=3))]
    friends: u8,
    /// With --friends: they stand in a row ahead of one and do this instead, as with --act.
    /// With drop they put down their helmet, and in the next step their first gun
    #[arg(long, value_name = "STEP:ACT,...", requires = "friends")]
    friends_act: Option<Script>,
    /// With --friends-act: how far they are turned to the right, in degrees. With 180 they look at one
    #[arg(
        long,
        value_name = "DEGREES",
        default_value_t = 180.0,
        allow_hyphen_values = true
    )]
    friends_turned: f32,
    /// With --start or --screen room: where an enemy is at first, as X,Z,YAW or somewhere.
    /// Once for each of them. Without this there are none
    #[arg(long, value_name = "PLACE", allow_hyphen_values = true)]
    enemy: Vec<Appears>,
    /// Who those are, in turns, such as raider_a. Without this they are bandits
    #[arg(long, value_name = "NAME", requires = "enemy")]
    who: Vec<String>,
    /// With --start or --screen room: begin hurt, with only so much left of a limb, such as
    /// torso=20,left_leg=0. There are head, torso, left_arm, right_arm, left_leg and right_leg, and
    /// arms or legs for both; whole ones have 35, 90 and 40 each
    #[arg(long, value_name = "LIMB=LEFT,...")]
    hurt: Option<Hurt>,
    /// The same for every --enemy
    #[arg(long, value_name = "LIMB=LEFT,...", requires = "enemy")]
    hurt_enemy: Option<Hurt>,
    /// With --start or --screen room: begin with this wave of the map, instead of with
    /// --enemy. After the last one comes the flood
    #[arg(long, value_name = "N", conflicts_with = "enemy", value_parser = clap::value_parser!(u8).range(1..))]
    wave: Option<u8>,
    /// With --start or --screen room: what happens by chance goes by this number
    #[arg(long, value_name = "N", default_value_t = 1)]
    chance: u64,
    /// What the player owns, this time. Only the saved stash is written to
    #[arg(long, value_enum, default_value_t = Owned::Saved)]
    stash: Owned,
    /// Be somebody with this much experience, who is kept nowhere. With --stash new or
    /// everything, it is a beginner without this
    #[arg(long, value_name = "N")]
    experience: Option<u32>,
    /// Open the messages over the menu at once: friends, notifications and the party. Without a
    /// server there are none
    #[arg(long)]
    messages: bool,
    /// The launcher does this: signing in is up to it, and it is asked on the standard output and
    /// answers on the standard input
    #[arg(long, hide = true)]
    from_launcher: bool,
    /// Be somebody at a server on this computer, for trying things, with what they have there. Without
    /// the launcher or this, one plays alone
    #[arg(long, hide = true)]
    here: bool,
    /// Open an ordinary window and not one that covers the screen, this time
    #[arg(long)]
    windowed: bool,
    /// Degrees turned for each pixel the mouse moves, this time
    #[arg(long, value_name = "DEGREES")]
    sensitivity: Option<f32>,
    /// How coarsely vertices jump, in pixels, this time; 0 is off
    #[arg(long, value_name = "PIXELS")]
    wobble: Option<f32>,
    /// How much textures swim, from 0 to 1, this time
    #[arg(long, value_name = "SHARE")]
    swim: Option<f32>,
}

/// What can be opened from the command line.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
enum Opening {
    /// Who made it, and then the title
    Splash,
    Title,
    Main,
    Play,
    /// Choosing where to go
    Maps,
    Tunnels,
    Arena,
    Workshop,
    /// What can be made there
    Workbench,
    /// Where guns are built, even if it is not there yet
    Gunbench,
    /// The range there, if it has been built
    Range,
    Stash,
    Terminal,
    /// What one of the traders in it sells
    Buy,
    /// What that one takes of the stash
    Sell,
    Market,
    Character,
    Settings,
    Interface,
    Sound,
    Keys,
    Wip,
    /// A raid, without the menu
    Room,
    /// A raid, with the menu that Escape opens
    Paused,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
enum Owned {
    /// What they had last time
    Saved,
    /// Just a pistol, as in the beginning
    New,
    /// Something of everything
    Everything,
}

impl Opening {
    /// The screens that would be open if one had walked there.
    fn path(self, map: usize) -> Vec<Screen> {
        let maps = |mode| [Screen::Play, Screen::Maps(mode)];
        let lounge = |mode| maps(mode).into_iter().chain([Screen::Lounge(mode, map)]);
        let mut path = vec![Screen::Title, Screen::Main];
        match self {
            Self::Splash | Self::Title => drop(path.pop()),
            Self::Main | Self::Room | Self::Paused => {}
            Self::Play => path.push(Screen::Play),
            Self::Maps => path.extend(maps(Mode::Tunnels)),
            Self::Tunnels => path.extend(lounge(Mode::Tunnels)),
            Self::Arena => path.extend(lounge(Mode::Arena)),
            Self::Stash => path.extend(lounge(Mode::Tunnels).chain([Screen::Stash])),
            Self::Workshop | Self::Range => path.push(Screen::Workshop),
            Self::Workbench => path.extend([Screen::Workshop, Screen::Workbench]),
            Self::Gunbench => path.extend([Screen::Workshop, Screen::Gunbench]),
            Self::Terminal => path.push(Screen::Terminal(Tab::Traders)),
            Self::Buy => path.extend([Screen::Terminal(Tab::Traders), Screen::Buy(1)]),
            Self::Sell => path.extend([Screen::Terminal(Tab::Traders), Screen::Sell(1)]),
            Self::Market => path.push(Screen::Terminal(Tab::Market)),
            Self::Character => path.push(Screen::Terminal(Tab::Character)),
            Self::Settings => path.push(Screen::Settings),
            Self::Interface => path.extend([Screen::Settings, Screen::Interface]),
            Self::Sound => path.extend([Screen::Settings, Screen::Sound]),
            Self::Keys => path.extend([Screen::Settings, Screen::Keys]),
            Self::Wip => path.push(Screen::Wip("Insurance")),
        }
        path
    }
}

/// What the menus need all comes out of the pack.
const BROKEN: &str = "Files of the game may be missing or broken. Install it again";

/// What a player is told when it has failed: what is wrong and what to do, below it the cause, and
/// where the log is.
pub fn explain(error: &Error) -> String {
    let mut lines: Vec<String> = error.chain().map(ToString::to_string).collect();
    if let Ok(state) = paths::state() {
        lines.push(format!("The log is in {}", state.join("logs").display()));
    }
    lines.join("\n\n")
}

fn png(text: &str) -> Result<PathBuf, String> {
    let path = PathBuf::from(text);
    match path.extension() {
        Some(kind) if kind.eq_ignore_ascii_case("png") => Ok(path),
        _ => Err("the name has to end in .png".into()),
    }
}

fn map(text: &str) -> Result<maps::Id, String> {
    let all = maps::open().map_err(|error| format!("{error:#}"))?;
    let open = || all.iter().filter(|map| map.is_open()).map(|map| map.id);
    let map = maps::Id::of(text).filter(|id| open().any(|open| open == id.0));
    map.ok_or_else(|| {
        format!(
            "it has to be one of {}",
            open().collect::<Vec<_>>().join(", ")
        )
    })
}

fn time(text: &str) -> Result<Time, String> {
    let parts = text.split_once(':');
    let parts = parts.and_then(|(h, m)| Some((h.parse::<u32>().ok()?, m.parse::<u32>().ok()?)));
    let time = parts.filter(|(hours, minutes)| *hours < 24 && *minutes < 60);
    let time = time.map(|(hours, minutes)| Time::of_clock(hours, minutes));
    time.ok_or_else(|| "it has to be hours and minutes, from 00:00 to 23:59".into())
}

fn start(text: &str) -> Result<Start, String> {
    let numbers: Vec<f32> = text
        .split(',')
        .map(|part| {
            part.trim()
                .parse()
                .map_err(|error| format!("{part:?}: {error}"))
        })
        .collect::<Result<_, _>>()?;
    match numbers[..] {
        [x, z, yaw, pitch, ref y @ ..] if y.len() < 2 && numbers.iter().all(|n| n.is_finite()) => {
            let y = y.first().copied();
            Ok(Start {
                x,
                z,
                yaw,
                pitch,
                y,
            })
        }
        _ => Err("four numbers are needed: x, z, yaw and pitch, and perhaps y".into()),
    }
}

impl Cli {
    /// What is open at first.
    fn opening(&self) -> Opening {
        match self.screen {
            // They are in the main menu, and whoever asked for them does not wait for the title.
            Opening::Splash | Opening::Title if self.messages => Opening::Main,
            screen => screen,
        }
    }

    /// Whoever takes pictures of it is not sitting there playing, and nothing may wait for a click.
    pub fn is_played(&self) -> bool {
        self.frames.is_none() && self.shot.is_none()
    }

    /// Whether it begins in a raid. Only the command line can say so, and it may ask for what there
    /// is not.
    fn is_raid(&self) -> bool {
        matches!(self.screen, Opening::Room | Opening::Paused) || self.start.is_some()
    }

    fn settings(&self) -> Store {
        let mut store = Store::open();
        store.override_with(|settings| {
            settings.borderless &= !self.windowed;
            settings.sensitivity = self.sensitivity.unwrap_or(settings.sensitivity);
            settings.wobble = self.wobble.unwrap_or(settings.wobble);
            settings.swim = self.swim.unwrap_or(settings.swim);
            settings.map = self.map.unwrap_or(settings.map);
            if !self.is_played() {
                settings.master = 0.0;
            }
        });
        store
    }

    pub fn run(self) -> Result<()> {
        // Kept until the end: dropping it writes out the last lines.
        let _logging = logging::start("game");
        let result = moving::move_in().and_then(|()| self.play());
        if let Err(error) = &result {
            tracing::error!(
                event = logging::events::GAME_FAILED,
                reason = format!("{error:#}")
            );
        }
        tracing::info!(event = logging::events::GAME_CLOSED);
        result
    }

    fn play(&self) -> Result<()> {
        let store = self.settings();
        let settings = store.get();
        let started = SystemTime::now();
        tracing::info!(
            event = logging::events::GAME_STARTED,
            sensitivity = settings.sensitivity,
            field_of_view = settings.field_of_view,
            borderless = settings.borderless,
            wobble = settings.wobble,
            swim = settings.swim,
            bob = settings.bob,
            master = settings.master,
            music = settings.music,
            sfx = settings.sfx,
        );
        let (app, screen) = render::window::open(&settings.look(&Air::default()), &settings)?;
        let manager = app.get_manager();
        let card = manager.get_graphics_card_name();
        tracing::info!(
            event = logging::events::WINDOW_OPENED,
            graphics_card = card,
            vendor = manager.get_graphics_vendor(),
            opengl = manager.get_opengl_version(),
        );
        logging::context::set_graphics(card);
        // Only what is kept here is worth telling anybody. Dropped last, when all is said.
        let is_kept = self.stash == Owned::Saved && self.experience.is_none();
        let folder = is_kept.then(paths::share).transpose().unwrap_or_default();
        let launcher = self.from_launcher.then(Launcher::open).transpose()?;
        let keeper = folder.map_or_else(Keeper::default, |folder| {
            Keeper::open(&folder, launcher, self.here)
        });
        // Whoever has signed in has other things than whoever has not.
        let is_online = keeper.online().is_there();
        let sheet = match (self.experience, self.stash) {
            (None, Owned::Saved) => Sheet::open(is_online)?,
            (experience, _) => Sheet::unsaved(experience.unwrap_or(0)),
        };
        let stage = self.begin((&app, screen), store, sheet, keeper.online());
        let stage = stage.map_err(|error| self.advised(error))?;
        stage.run(&app)?;
        // beam only prints it when a picture cannot be saved.
        match &self.shot {
            Some(path) => {
                ensure!(
                    is_newer(path, started),
                    "no picture was saved to {}",
                    path.display()
                );
                tracing::info!(event = logging::events::SHOT_SAVED, path = %path.display());
                Ok(())
            }
            None => Ok(()),
        }
    }

    /// The same error with what to do about it, if it does not say so itself and it is not about what
    /// the command line has asked for.
    fn advised(&self, error: Error) -> Error {
        let is_asked_for = self.is_raid() || self.screen == Opening::Range;
        if is_asked_for || error.is::<Advice>() || error.is::<Unreadable>() {
            return error;
        }
        error.context(BROKEN)
    }

    /// Everything up to the first frame.
    fn begin(
        &self,
        (app, screen): (&App, ScreenShader),
        store: Store,
        sheet: Sheet,
        online: Online,
    ) -> Result<Stage> {
        let map = store.get().map;
        let frames = Frames::new(self.frames, self.shot.clone(), self.shots_at.clone());
        let is_online = online.is_there();
        let stage = Stage::new((app, screen), store, sheet, frames)?.with_online(online);
        // The menu is there from the start, for the raid to go back to.
        let locker = match self.stash {
            Owned::Saved => Locker::open(is_online)?,
            Owned::New => Locker::unsaved()?,
            Owned::Everything => Locker::with_everything()?,
        };
        let kit = Kit {
            looks: stage.looks(),
            ..locker.kit()
        };
        let (online, character) = (stage.online(), stage.character());
        let going = online.going(Uuid::new_v4(), &locker, &character);
        let going = going.filter(|_| self.friends == 0);
        let pack = locker.taken_along(raid::ROOM)?;
        let opening = self.opening();
        let path = opening.path(map.number());
        // To try it without having built it, but not in a game that is given to anybody.
        let is_open = cfg!(debug_assertions) || recipes::has_range(&locker.made);
        let range = (opening == Opening::Range && is_open).then(|| locker.to_try());
        let menu = menus::scene::new(
            &stage,
            &path,
            self.seed,
            Now::said(self.time),
            locker,
            self.messages,
        )?;
        if let Some(copy) = range {
            stage.add(&menu);
            let setup = Setup {
                aiming: self.aim,
                start: self.start,
                script: self.act.clone(),
                ..Setup::on_the_range(copy, stage.looks())
            };
            stage.show_new(&Loading::at_once(&stage, setup)?);
        } else if self.is_raid() {
            stage.add(&menu);
            let (friends, acting) = match usize::from(self.friends) {
                0 => (Vec::new(), None),
                count => {
                    let script = self.friends_act.clone();
                    let (friends, acting) = Acting::new(count, script, self.friends_turned)?;
                    (friends, Some(acting))
                }
            };
            let setup = Setup {
                mode: "none",
                map: self.map,
                seed: self.seed.unwrap_or(1),
                kit,
                pack: Some(pack),
                going,
                chance: self.chance,
                time: self.time.unwrap_or_default(),
                enemies: self.enemy.clone(),
                who: self.who.clone(),
                waves: self.wave.map(|wave| usize::from(wave) - 1),
                start: self.start,
                hurt: self.hurt.unwrap_or_default(),
                hurt_enemies: self.hurt_enemy.unwrap_or_default(),
                paused: opening == Opening::Paused,
                me: 0,
                // Nobody is told of a raid that somebody made up is in.
                friends,
                acting,
                aiming: self.aim,
                script: self.act.clone(),
                together: None,
                range: None,
            };
            stage.show_new(&Loading::at_once(&stage, setup)?);
        } else if opening == Opening::Splash {
            stage.add(&menu);
            stage.show_new(&splash::new(&stage, menus::scene::NAME)?);
        } else {
            stage.show_new(&menu);
        }
        // Scenes that were added have nobody else to tell.
        stage.failed()?;
        Ok(stage)
    }
}

fn is_newer(path: &Path, than: SystemTime) -> bool {
    // File times are a little coarser than the clock.
    let than = than - std::time::Duration::from_millis(100);
    path.metadata()
        .and_then(|data| data.modified())
        .is_ok_and(|modified| modified >= than)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_start() {
        let read = Cli::parse_from(["backup", "--start", "-1,2.5,-90,10"]).start;
        let (x, z, yaw, pitch) = (-1.0, 2.5, -90.0, 10.0);
        let y = None;
        assert_eq!(
            read,
            Some(Start {
                x,
                z,
                yaw,
                pitch,
                y
            })
        );
        assert_eq!(start("1,2,3,4,5.5").map(|start| start.y), Ok(Some(5.5)));
        assert!(start("1,2,3,4,5,6").is_err());
        assert!(start("1,2,3").is_err());
        assert!(start("1,2,3,nan").is_err());
    }

    #[test]
    fn the_launcher_starts_it_with_a_flag_that_there_is() {
        use crate::online::launcher::{FLAG, MESSAGES};
        let read = Cli::parse_from(["backup", MESSAGES, FLAG]);
        assert!(read.from_launcher && read.messages);
        assert_eq!(read.opening(), Opening::Main);
    }

    #[test]
    fn goes_only_where_there_is_something() {
        let map = |id| Cli::try_parse_from(["backup", "--map", id]);
        assert_eq!(map("factory").unwrap().map, Some(maps::Id::FIRST));
        for id in ["atlantis", "nowhere"] {
            assert!(map(id).unwrap_err().to_string().contains("factory"), "{id}");
        }
    }

    #[test]
    fn a_player_is_told_what_to_do_before_the_cause() {
        let error = Error::msg("it is in use").context("moving a stash");
        let told = explain(&error.context("Close it and start again"));
        let (told, log) = told.rsplit_once("\n\n").unwrap();
        let before = "Close it and start again\n\nmoving a stash\n\nit is in use";
        assert_eq!(told, before);
        let logs = paths::state().unwrap().join("logs");
        assert_eq!(log, format!("The log is in {}", logs.display()));
    }

    #[test]
    fn nobody_is_told_to_install_it_again_for_something_else() {
        let told = |args: &[&str], error: Error| {
            let cli = Cli::parse_from([&["backup"], args].concat());
            cli.advised(error).to_string()
        };
        let broken = || Error::msg("npc.json is not there").context("reading the pack");
        assert_eq!(told(&[], broken()), BROKEN);
        for asked in [["--screen", "room"], ["--screen", "range"]] {
            assert_eq!(told(&asked, broken()), "reading the pack");
        }
        // Whatever is said around it.
        let own = Error::msg("in use").context(Advice("Close it"));
        assert_eq!(
            told(&[], own.context("opening the stash")),
            "opening the stash"
        );
        // What the stash says of a save that cannot be used.
        let folder = std::env::temp_dir().join(format!("backup-cli-{}", uuid::Uuid::new_v4()));
        let path = folder.join("stash2.json");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(&path, r#"{"version": 99, "money": 1, "things": []}"#).unwrap();
        let newer = Locker::at(path.clone()).unwrap_err();
        assert!(told(&[], newer).starts_with("What you own was saved by a newer"));
        std::fs::remove_file(&path).unwrap();
        std::fs::create_dir(&path).unwrap();
        let shut = Locker::at(path).unwrap_err();
        assert!(told(&[], shut).starts_with("Your stash cannot be read"));
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn only_the_command_line_begins_in_a_raid() {
        let is_raid = |args: &[&str]| Cli::parse_from([&["backup"], args].concat()).is_raid();
        assert!(!is_raid(&[]));
        assert!(!is_raid(&["--from-launcher", "--messages"]));
        assert!(is_raid(&["--start", "2,6,0,0"]));
        assert!(is_raid(&["--screen", "room"]));
        assert!(is_raid(&["--screen", "paused"]));
    }

    #[test]
    fn nothing_waits_for_somebody_who_only_takes_pictures() {
        let is_played = |args: &[&str]| Cli::parse_from([&["backup"], args].concat()).is_played();
        assert!(is_played(&[]));
        assert!(is_played(&["--from-launcher", "--messages"]));
        assert!(!is_played(&["--frames", "60"]));
        assert!(!is_played(&["--shot", "x.png"]));
    }

    #[test]
    fn refuses_what_cannot_work() {
        for args in [["--frames", "0"], ["--shot", "picture.gif"]] {
            assert!(
                Cli::try_parse_from(["backup"].iter().chain(&args)).is_err(),
                "{args:?}"
            );
        }
    }
}
