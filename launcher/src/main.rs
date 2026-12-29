//! The launcher's window. The page in it only shows what it is told and says what was pressed.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::process::ExitCode;
use std::sync::Arc;

use backup::config::paths;
use backup_launcher::config::Config;
use backup_launcher::desk::{Desk, Doors};
use backup_launcher::folder::Folder;
use backup_launcher::sign_in::Keep;
use backup_launcher::view::{Does, View};
use tauri::{Emitter, Manager};

type Known<'a> = tauri::State<'a, Arc<Desk>>;

#[tauri::command]
fn view(desk: Known) -> View {
    desk.view()
}

/// `said` is what the button said when it was pressed.
#[tauri::command]
fn press(desk: Known, said: Does) {
    desk.press(said);
}

#[tauri::command]
fn messages(desk: Known) {
    desk.messages();
}

#[tauri::command]
fn play_offline(desk: Known) {
    desk.play_offline();
}

#[tauri::command]
fn newer_launcher(desk: Known) {
    desk.newer_launcher();
}

#[tauri::command]
fn sign_out(desk: Known) {
    desk.sign_out();
}

/// Windows has nowhere else to say it, and otherwise nothing at all would happen.
#[cfg(windows)]
fn complain(why: &str) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};
    let wide = |text: &str| text.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (why, title) = (wide(why), wide("Backup"));
    // SAFETY: both end with a zero, and are there until it returns.
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            why.as_ptr(),
            title.as_ptr(),
            MB_OK | MB_ICONERROR,
        );
    }
}

fn run() -> anyhow::Result<()> {
    // Windows 11 has it, and Windows 10 nearly always. Without it, tauri would just end.
    #[cfg(windows)]
    anyhow::Context::context(
        tauri::webview_version(),
        "The launcher needs WebView2 by Microsoft, which this computer does not have. It is at \
         https://developer.microsoft.com/microsoft-edge/webview2",
    )?;
    let config = Config::built();
    let folder = Folder::usual()?;
    let server = config.online.as_ref().map(|online| online.server.clone());
    let keep = server.map_or(Keep::Nowhere, |server| Keep::System { server });
    tauri::Builder::default()
        .setup(move |app| {
            let handle = app.handle().clone();
            let changed = move |view: &View| {
                let _ = handle.emit("view", view);
                let Some(window) = handle.get_webview_window("main") else {
                    return;
                };
                // It is in nobody's way while the game runs, and is there again after it.
                let is_playing = view.button == "PLAYING";
                if is_playing == window.is_visible().unwrap_or(!is_playing) {
                    let _ = if is_playing {
                        window.hide()
                    } else {
                        window.show()
                    };
                }
            };
            let doors = Doors {
                browser: Box::new(|address| Ok(open::that_detached(address)?)),
                changed: Box::new(changed),
                share: Box::new(|| paths::share().ok()),
            };
            let desk = Desk::new(config, folder, keep, doors);
            desk.open();
            app.manage(desk);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            view,
            press,
            messages,
            play_offline,
            newer_launcher,
            sign_out
        ])
        .run(tauri::generate_context!())?;
    Ok(())
}

fn main() -> ExitCode {
    // Until the end: dropping it writes out the last lines.
    let _logging = backup::logging::start("launcher");
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error:#}");
            #[cfg(windows)]
            complain(&error.to_string());
            tracing::error!(event = "launcher_failed", reason = format!("{error:#}"));
            ExitCode::FAILURE
        }
    }
}
