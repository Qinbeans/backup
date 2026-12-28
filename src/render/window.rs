//! Opening the window, with the small picture and its colours set up.

use anyhow::{Context, Result};
use beam::{App, Color};

use super::shaders::{Look, ScreenShader};
use crate::config::constants::{FRAME_LIMIT, PICTURE_HEIGHT, TITLE, WINDOW_SIZE};

/// The shader is what everything goes through on its way to the screen.
pub fn open(look: &Look, borderless: bool) -> Result<(App, ScreenShader)> {
    let (width, height) = WINDOW_SIZE;
    let app = App::with_options(TITLE, width, height, FRAME_LIMIT, false, true)
        .context("could not open a window")?;
    let manager = app.get_manager();
    if borderless {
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
