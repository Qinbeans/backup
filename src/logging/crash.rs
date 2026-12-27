//! What is left behind when the game panics: a folder with the crash and the last logs.

use std::backtrace::Backtrace;
use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom};
use std::panic::{self, PanicHookInfo};
use std::path::{Path, PathBuf};
use std::thread;

use jiff::Timestamp;
use tracing::Level;

use super::json::Stamp;
use super::{Guards, context, events, finish};

/// How much of the log goes into a report, in bytes.
const LOG_TAIL: u64 = 256 * 1024;

/// Write a crash report on every panic. If it is this thread that panics, the game is
/// over, and the logger also writes everything that is still waiting.
pub fn install_hook(state: PathBuf, stamp: Stamp, guards: Guards) {
    let main = thread::current().id();
    let usual = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        usual(info);
        let name = Timestamp::now()
            .strftime("%Y-%m-%dT%H-%M-%S%.3fZ")
            .to_string();
        let folder = state.join("crashes").join(name);
        // The report first, by itself: the logger may be what is broken.
        match write_report(&folder, &stamp, info) {
            Ok(()) => eprintln!("a crash report is in {}", folder.display()),
            Err(error) => eprintln!("no crash report could be written: {error}"),
        }
        tracing::error!(
            event = events::PANICKED,
            message = message(info),
            location = location(info),
            report = %folder.display(),
        );
        if thread::current().id() == main {
            finish(&guards);
        }
        if let Err(error) = copy_log(&state.join("logs"), &folder.join("log.jsonl")) {
            eprintln!("the log could not be added to the crash report: {error}");
        }
    }));
}

fn message(info: &PanicHookInfo) -> String {
    let payload = info.payload();
    let text = payload.downcast_ref::<&str>().copied();
    let text = text.or_else(|| payload.downcast_ref::<String>().map(String::as_str));
    text.unwrap_or("(no message)").to_owned()
}

fn location(info: &PanicHookInfo) -> String {
    info.location()
        .map_or_else(String::new, ToString::to_string)
}

fn write_report(folder: &Path, stamp: &Stamp, info: &PanicHookInfo) -> io::Result<()> {
    fs::create_dir_all(folder)?;
    let mut crash = stamp.fields(Level::ERROR);
    crash.insert("event".into(), events::PANICKED.into());
    crash.insert("message".into(), message(info).into());
    crash.insert("location".into(), location(info).into());
    let thread = thread::current().name().unwrap_or("(no name)").to_owned();
    crash.insert("thread".into(), thread.into());
    if let Some(card) = context::graphics() {
        crash.insert("graphics_card".into(), card.into());
    }
    fs::write(
        folder.join("crash.json"),
        serde_json::to_vec_pretty(&crash)?,
    )?;
    let backtrace = Backtrace::force_capture().to_string();
    fs::write(folder.join("backtrace.txt"), backtrace)
}

/// Copy the end of the newest log.
fn copy_log(logs: &Path, to: &Path) -> io::Result<()> {
    let files = fs::read_dir(logs)?.flatten().map(|entry| entry.path());
    // Their names sort by date.
    let Some(newest) = files.filter(|path| path.is_file()).max() else {
        return Ok(());
    };
    let mut log = File::open(newest)?;
    let skipped = log.metadata()?.len().saturating_sub(LOG_TAIL);
    log.seek(SeekFrom::Start(skipped))?;
    let mut tail = Vec::new();
    log.read_to_end(&mut tail)?;
    // Not from the middle of a line.
    let whole = match tail.iter().position(|&byte| byte == b'\n') {
        Some(end) if skipped > 0 => &tail[end + 1..],
        _ => &tail[..],
    };
    fs::write(to, whole)
}
