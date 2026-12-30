use std::io::{self, Write};
use std::process::ExitCode;

use backup::cli::Cli;
use clap::Parser;

/// Windows closes the console together with the game, and the launcher shows none.
#[cfg(windows)]
fn complain(why: &str) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        MB_ICONERROR, MB_OK, MB_SETFOREGROUND, MessageBoxW,
    };
    let wide = |text: &str| text.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (why, title) = (wide(why), wide("Backup"));
    // SAFETY: both end with a zero, and are there until it returns.
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            why.as_ptr(),
            title.as_ptr(),
            MB_OK | MB_ICONERROR | MB_SETFOREGROUND,
        );
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    #[cfg(windows)]
    let is_played = cli.is_played();
    match cli.run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            // Nobody may be listening any more.
            let _ = writeln!(io::stderr(), "error: {error:#}");
            // The log is written by now, however long this stays open.
            #[cfg(windows)]
            if is_played {
                complain(&backup::cli::explain(&error));
            }
            ExitCode::FAILURE
        }
    }
}
