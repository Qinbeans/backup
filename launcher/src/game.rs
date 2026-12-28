//! Starting the game, and answering it while it runs.

use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Command, ExitStatus, Stdio};

use anyhow::{Context, Result};
use backup::online::launcher::{Asks, FLAG, Tells};
use backup::online::messages::Session;

/// Start it and wait until it is closed. `session` makes a new one whenever the game asks. Without
/// it, the game does not know that there is a launcher.
///
/// A session goes through the game's standard input and nowhere else.
pub fn play(
    program: &Path,
    flags: &[&str],
    session: Option<&mut dyn FnMut() -> Option<Session>>,
) -> Result<ExitStatus> {
    let mut command = Command::new(program);
    command.args(flags);
    if let Some(folder) = program.parent() {
        command.current_dir(folder);
    }
    let Some(session) = session else {
        command.stdin(Stdio::null()).stdout(Stdio::null());
        let mut game = hidden(&mut command)
            .spawn()
            .context("The game does not start")?;
        return Ok(game.wait()?);
    };
    command
        .arg(FLAG)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped());
    let mut game = hidden(&mut command)
        .spawn()
        .context("The game does not start")?;
    let (to, from) = (game.stdin.take(), game.stdout.take());
    if let (Some(mut to), Some(from)) = (to, from) {
        let mut from = BufReader::new(from);
        let mut line = Vec::new();
        // Until the game closes it. Reading everything keeps it from ever waiting for us.
        while from.read_until(b'\n', &mut line).is_ok_and(|long| long > 0) {
            match Asks::read(&String::from_utf8_lossy(&line)) {
                Some(Asks::Session) => {
                    let tells = session().map_or(Tells::Nothing, Tells::Session);
                    // If it does not listen any more, it is about to close.
                    let _ = tells.write(&mut to);
                }
                None => {}
            }
            line.clear();
        }
    }
    Ok(game.wait()?)
}

/// Without the black window that Windows opens for programs that write something.
fn hidden(command: &mut Command) -> &mut Command {
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(command, 0x0800_0000);
    command
}
