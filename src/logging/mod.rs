//! Logging that never holds up the game: see docs/LOGGING.md.
//!
//! Whoever logs puts a line in a channel and carries on. A thread of its own writes them
//! to a file, as JSON. In development a second one prints readable text to the terminal.

pub mod context;
mod crash;
pub mod events;
mod file;
mod json;

use std::sync::{Arc, Mutex, PoisonError};

use tracing::level_filters::LevelFilter;
use tracing_appender::non_blocking::{NonBlockingBuilder, WorkerGuard};
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::{Layer, fmt};
use uuid::Uuid;

use crate::config::paths;
use json::{JsonLayer, Stamp};

/// Lines that can wait to be written. When they are this many, more are dropped.
const WAITING: usize = 8192;

const LEVEL: LevelFilter = if cfg!(debug_assertions) {
    LevelFilter::DEBUG
} else {
    LevelFilter::INFO
};

/// The logger threads. Taking them out and dropping them makes each write what is still
/// waiting, for at most a second.
type Guards = Arc<Mutex<Vec<WorkerGuard>>>;

/// Keeps logging going. When dropped, the last lines are written.
#[must_use = "logging stops when this is dropped"]
pub struct Logging(Guards);

impl Drop for Logging {
    fn drop(&mut self) {
        finish(&self.0);
    }
}

fn finish(guards: &Guards) {
    let guards = std::mem::take(&mut *guards.lock().unwrap_or_else(PoisonError::into_inner));
    drop(guards);
}

/// Start logging, and writing crash reports. Neither is worth not playing for, so if it
/// fails that is only printed.
///
/// To be called once, from the main thread.
pub fn start(service: &'static str) -> Logging {
    let guards = Guards::default();
    let stamp = Stamp::new(service, Uuid::new_v4());
    let state = paths::state();
    let keep = |guard| {
        let mut guards = guards.lock().unwrap_or_else(PoisonError::into_inner);
        guards.push(guard);
    };

    let file = state
        .as_ref()
        .map_err(|error| format!("{error:#}"))
        .and_then(|state| file::open(&state.join("logs"), &stamp).map_err(|e| format!("{e:#}")))
        .map_err(|error| eprintln!("warning: nothing is logged to a file: {error}"))
        .ok()
        .map(|(writer, guard)| {
            keep(guard);
            JsonLayer::new(stamp.clone(), writer).with_filter(LEVEL)
        });
    let terminal = cfg!(debug_assertions).then(|| {
        let (writer, guard) = NonBlockingBuilder::default()
            .buffered_lines_limit(WAITING)
            .thread_name("log-terminal")
            .finish(std::io::stderr());
        keep(guard);
        fmt::layer()
            .with_writer(writer)
            .with_target(false)
            .with_filter(LEVEL)
    });
    if let Err(error) = tracing_subscriber::registry()
        .with(file)
        .with(terminal)
        .try_init()
    {
        eprintln!("warning: logging was already started: {error}");
    }

    if let Ok(state) = state {
        crash::install_hook(state, stamp, guards.clone());
    }
    Logging(guards)
}
