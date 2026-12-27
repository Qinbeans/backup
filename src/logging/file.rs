//! The log file: one a day, the last seven kept. All of this runs on the logger's thread.

use std::fs;
use std::io::{self, Write};
use std::path::Path;
use std::sync::{Arc, OnceLock};

use anyhow::{Context, Result};
use tracing::Level;
use tracing_appender::non_blocking::{ErrorCounter, NonBlocking, NonBlockingBuilder, WorkerGuard};
use tracing_appender::rolling::{RollingFileAppender, Rotation};

use super::WAITING;
use super::events;
use super::json::{Stamp, to_line};

const PREFIX: &str = "backup";
const SUFFIX: &str = "jsonl";
const KEPT: usize = 7;

pub fn open(directory: &Path, stamp: &Stamp) -> Result<(NonBlocking, WorkerGuard)> {
    // Or the first start ever prints that there are no old logs to delete.
    fs::create_dir_all(directory)
        .with_context(|| format!("could not create {}", directory.display()))?;
    let file = RollingFileAppender::builder()
        .rotation(Rotation::DAILY)
        .filename_prefix(PREFIX)
        .filename_suffix(SUFFIX)
        .max_log_files(KEPT)
        .build(directory)
        .with_context(|| format!("could not log to {}", directory.display()))?;
    Ok(channel(file, stamp, WAITING))
}

/// A channel of `waiting` lines, and a thread that writes them to `inner`.
fn channel(
    inner: impl Write + Send + 'static,
    stamp: &Stamp,
    waiting: usize,
) -> (NonBlocking, WorkerGuard) {
    let counter = Arc::new(OnceLock::new());
    let writer = Counted {
        inner,
        stamp: stamp.clone(),
        counter: counter.clone(),
        reported: 0,
    };
    let (channel, guard) = NonBlockingBuilder::default()
        .buffered_lines_limit(waiting)
        .thread_name("log-file")
        .finish(writer);
    // The counter only exists once the channel does.
    let _ = counter.set(channel.error_counter());
    (channel, guard)
}

/// Says how many lines were dropped, once there is time for it.
struct Counted<W> {
    inner: W,
    stamp: Stamp,
    counter: Arc<OnceLock<ErrorCounter>>,
    reported: usize,
}

impl<W: Write> Write for Counted<W> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.inner.write(bytes)
    }

    /// The thread calls this whenever it has caught up.
    fn flush(&mut self) -> io::Result<()> {
        let dropped = self.counter.get().map_or(0, ErrorCounter::dropped_lines);
        if dropped > self.reported {
            let mut line = self.stamp.fields(Level::WARN);
            line.insert("event".into(), events::MESSAGES_DROPPED.into());
            line.insert("count".into(), (dropped - self.reported).into());
            self.reported = dropped;
            self.inner.write_all(&to_line(line))?;
        }
        self.inner.flush()
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;
    use std::time::{Duration, Instant};

    use serde_json::Value;
    use uuid::Uuid;

    use super::*;

    /// A disk that hangs for as long as `gate` is locked.
    struct Slow {
        gate: Arc<Mutex<()>>,
        written: Arc<Mutex<Vec<u8>>>,
    }

    impl Write for Slow {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            let _open = self.gate.lock().unwrap();
            self.written.lock().unwrap().write(bytes)
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn a_hanging_disk_loses_lines_but_never_waits() {
        let (gate, written) = (Arc::new(Mutex::new(())), Arc::default());
        let disk = Slow {
            gate: gate.clone(),
            written: Arc::clone(&written),
        };
        let stamp = Stamp::new("test", Uuid::nil());
        let (mut writer, guard) = channel(disk, &stamp, 10);

        let hanging = gate.lock().unwrap();
        let start = Instant::now();
        for _ in 0..100 {
            writer.write_all(b"{\"event\":\"noise\"}\n").unwrap();
        }
        assert!(start.elapsed() < Duration::from_millis(500), "it waited");
        drop(hanging);
        drop(guard);

        let text = String::from_utf8(written.lock().unwrap().clone()).unwrap();
        let lines: Vec<Value> = text
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        let (last, noise) = lines.split_last().unwrap();
        assert_eq!(last["event"], events::MESSAGES_DROPPED);
        assert_eq!(last["count"].as_u64().unwrap() as usize + noise.len(), 100);
    }
}
