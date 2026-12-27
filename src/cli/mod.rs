//! The command line.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use anyhow::{Result, ensure};
use clap::Parser;

use crate::config::settings::Settings;
use crate::raid::{self, Start};
use crate::utils::frames::Frames;
use crate::{logging, render};

/// Backup: a small first-person extraction shooter.
#[derive(Debug, Parser)]
#[command(version)]
pub struct Cli {
    /// Close after this many frames
    #[arg(long, value_name = "N", value_parser = clap::value_parser!(u32).range(1..))]
    frames: Option<u32>,
    /// Save a picture of the window as a PNG: of the last frame, or without --frames of
    /// the 60th
    #[arg(long, value_name = "PATH", value_parser = png)]
    shot: Option<PathBuf>,
    /// What the room is made from
    #[arg(long, default_value_t = 1)]
    seed: u64,
    /// Start here instead, in metres and degrees; more pitch is up
    #[arg(long, value_name = "X,Z,YAW,PITCH", value_parser = start, allow_hyphen_values = true)]
    start: Option<Start>,
    /// Open an ordinary window and not one that covers the screen
    #[arg(long)]
    windowed: bool,
    /// Degrees turned for each pixel the mouse moves
    #[arg(long, value_name = "DEGREES", default_value_t = Settings::default().sensitivity)]
    sensitivity: f32,
    /// How coarsely vertices jump, in pixels; 0 is off
    #[arg(long, value_name = "PIXELS", default_value_t = Settings::default().look.wobble)]
    wobble: f32,
    /// How much textures swim, from 0 to 1
    #[arg(long, value_name = "SHARE", default_value_t = Settings::default().look.swim)]
    swim: f32,
}

fn png(text: &str) -> Result<PathBuf, String> {
    let path = PathBuf::from(text);
    match path.extension() {
        Some(kind) if kind.eq_ignore_ascii_case("png") => Ok(path),
        _ => Err("the name has to end in .png".into()),
    }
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
        [x, z, yaw, pitch] if numbers.iter().all(|n| n.is_finite()) => {
            Ok(Start { x, z, yaw, pitch })
        }
        _ => Err("four numbers are needed: x, z, yaw and pitch".into()),
    }
}

impl Cli {
    fn settings(&self) -> Settings {
        let mut settings = Settings {
            sensitivity: self.sensitivity,
            borderless: !self.windowed,
            ..Settings::default()
        };
        settings.look.wobble = self.wobble.max(0.0);
        settings.look.swim = self.swim.clamp(0.0, 1.0);
        settings
    }

    pub fn run(self) -> Result<()> {
        // Kept until the end: dropping it writes out the last lines.
        let _logging = logging::start("game");
        let result = self.play();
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
        let settings = self.settings();
        let started = SystemTime::now();
        tracing::info!(
            event = logging::events::GAME_STARTED,
            sensitivity = settings.sensitivity,
            field_of_view = settings.field_of_view,
            borderless = settings.borderless,
            wobble = settings.look.wobble,
            swim = settings.look.swim,
        );
        let app = render::window::open(&settings.look, settings.borderless)?;
        let frames = Frames::new(self.frames, self.shot.clone());
        raid::play(&app, settings, self.seed, self.start, frames)?;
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
        assert_eq!(read, Some(Start { x, z, yaw, pitch }));
        assert!(start("1,2,3").is_err());
        assert!(start("1,2,3,nan").is_err());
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
