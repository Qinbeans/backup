use std::fmt::Write as _;
use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{RecvTimeoutError, sync_channel};
use std::thread::Builder;
use std::time::{Duration, Instant};

use anyhow::{Context, anyhow, ensure};
use sha2::{Digest, Sha256};

use super::{Build, Far, Stopped};
use crate::web;

/// How much is read at once.
const PIECE: usize = 1 << 16;
/// After how long without anything it is given up, and how soon it is noticed that it was
/// cancelled.
const STALLS: Duration = Duration::from_secs(30);
const LOOKS: Duration = Duration::from_millis(100);

const BROKE_OFF: &str = "The download broke off";

/// Get the archive. It is good if there is no error: its size and hash are those of the manifest.
pub fn download(
    build: &Build,
    to: &Path,
    cancel: &AtomicBool,
    tell: &mut dyn FnMut(Far),
) -> Result<(), Stopped> {
    let mut file = File::create(to).context("The folder of the launcher cannot be written to")?;
    let (send, pieces) = sync_channel::<std::io::Result<Vec<u8>>>(4);
    let agent = web::patient(&build.url, 5);
    let url = build.url.clone();
    // Reading can take forever if nobody sends anything, so it is not waited for.
    Builder::new().name("download".into()).spawn(move || {
        let read = || -> Result<(), ureq::Error> {
            let mut answer = agent.get(&url).call()?;
            if answer.status() != 200 {
                return Err(ureq::Error::StatusCode(answer.status().as_u16()));
            }
            let mut body = answer.body_mut().as_reader();
            loop {
                let mut piece = vec![0; PIECE];
                let long = body.read(&mut piece)?;
                piece.truncate(long);
                // An empty one is the end.
                if send.send(Ok(piece)).is_err() || long == 0 {
                    return Ok(());
                }
            }
        };
        if let Err(error) = read() {
            let _ = send.send(Err(error.into_io()));
        }
    })?;

    let (mut here, mut hash) = (0, Sha256::new());
    let mut heard = Instant::now();
    tell(Far::Downloading(0, build.size));
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err(Stopped::Cancelled);
        }
        let piece = match pieces.recv_timeout(LOOKS) {
            Ok(piece) => piece.context(BROKE_OFF)?,
            Err(RecvTimeoutError::Timeout) if heard.elapsed() < STALLS => continue,
            Err(_) => return Err(anyhow!("nothing came any more").context(BROKE_OFF).into()),
        };
        heard = Instant::now();
        if piece.is_empty() {
            break;
        }
        here += piece.len() as u64;
        // Whoever sends more is not to fill the disk.
        ensure_whole(here <= build.size)?;
        hash.update(&piece);
        let written = file.write_all(&piece);
        written.context("The download could not be saved. Is the disk full?")?;
        tell(Far::Downloading(here, build.size));
    }
    ensure_whole(here == build.size)?;
    let hash = hash.finalize().iter().fold(String::new(), |mut all, byte| {
        let _ = write!(all, "{byte:02x}");
        all
    });
    ensure_whole(hash.eq_ignore_ascii_case(&build.sha256))?;
    file.sync_all()?;
    Ok(())
}

fn ensure_whole(is_whole: bool) -> anyhow::Result<()> {
    ensure!(is_whole, "The download is broken");
    Ok(())
}
