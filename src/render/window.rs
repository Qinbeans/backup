//! Opening the window, with the small picture and its colours set up.

use std::sync::OnceLock;

use anyhow::{Context, Result};
use beam::{App, Color};

use super::shaders::{Look, ScreenShader};
use crate::config::constants::{PICTURE_HEIGHT, TITLE, WINDOW_SIZE};
use crate::config::settings::Settings;

/// The most pictures in a second that the window was opened with. The engine cannot change it
/// later.
static OPENED_WITH: OnceLock<u32> = OnceLock::new();

/// The limit that is in force, once there is a window. 0 is none.
pub fn frame_limit() -> Option<u32> {
    OPENED_WITH.get().copied()
}

/// The shader is what everything goes through on its way to the screen.
pub fn open(look: &Look, settings: &Settings) -> Result<(App, ScreenShader)> {
    let (width, height) = WINDOW_SIZE;
    let limit = settings.frame_limit;
    let _ = OPENED_WITH.set(limit);
    let app = App::with_options(TITLE, width, height, limit as i32, false, true)
        .context("could not open a window")?;
    let manager = app.get_manager();
    if settings.borderless {
        manager.set_borderless(true);
    }
    manager.set_virtual_size(0, PICTURE_HEIGHT);
    let screen = ScreenShader::new()?;
    manager.set_screen_shader(&screen.shader);
    // Where nothing is drawn, the fog is complete.
    let [r, g, b] = look.fog_color;
    manager.set_background_color(Color::rgb(r, g, b));
    Ok((app, screen))
}
