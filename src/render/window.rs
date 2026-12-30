//! Opening the window, with the small picture and its colours set up.

use std::sync::atomic::{AtomicU8, Ordering};

use anyhow::{Context, Result};
use beam::{App, Color, Manager};

use super::shaders::{Look, ScreenShader};
use crate::config::constants::{PICTURE_HEIGHT, TITLE, WINDOW_SIZE, WORLD_HEIGHT};
use crate::config::settings::Settings;

/// How many screens there were when it was last looked.
static SCREENS: AtomicU8 = AtomicU8::new(1);

/// How many screens one can choose from.
pub fn screens() -> u8 {
    SCREENS.load(Ordering::Relaxed)
}

/// Look again how many screens there are: they come and go.
pub fn count_screens(manager: &Manager) {
    let count = u8::try_from(manager.monitor_names().len()).unwrap_or(9);
    SCREENS.store(count.clamp(1, 9), Ordering::Relaxed);
}

/// Go to the screen that was chosen. One that is not there any more is as good as none.
pub fn choose_screen(manager: &Manager, screen: u8) {
    let chosen = (1..=screens()).contains(&screen);
    manager.set_monitor(chosen.then(|| usize::from(screen) - 1));
}

/// The shader is what everything goes through on its way to the screen.
pub fn open(look: &Look, settings: &Settings) -> Result<(App, ScreenShader)> {
    let (width, height) = WINDOW_SIZE;
    let limit = settings.frame_limit;
    let app = App::with_options(TITLE, width, height, limit as i32, false, true).context(
        "The window did not open. The game needs a graphics card with OpenGL 3.3, and a newer driver for it may help",
    )?;
    let manager = app.get_manager();
    count_screens(&manager);
    choose_screen(&manager, settings.screen);
    if settings.borderless {
        manager.set_borderless(true);
    }
    manager.set_virtual_size(0, PICTURE_HEIGHT);
    manager.set_fine_height(WORLD_HEIGHT);
    let screen = ScreenShader::new()?;
    manager.set_screen_shader(&screen.shader);
    // Where nothing is drawn, the fog is complete.
    let [r, g, b] = look.fog_color;
    manager.set_background_color(Color::rgb(r, g, b));
    Ok((app, screen))
}
