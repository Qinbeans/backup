//! Who made the game, for a moment before its title.

use anyhow::{Context, Result};
use beam::{Color, Manager, Rectangle, Scene, SceneBehavior, Sprite, Text, Vector2};

use crate::config::constants::PICTURE_HEIGHT;
use crate::config::paths;
use crate::content::pack::Air;
use crate::menus::input::Input;
use crate::stage::Stage;

const NAME: &str = "splash";
const MAKER: &str = "Qinbeans";
/// Seconds until the title comes by itself.
const LASTS: f32 = 3.3;
/// Seconds that its eyes are open, and closed after that, over and over.
const OPEN: f32 = 1.0;
const CLOSED: f32 = 0.15;

/// How high the pictures are that there are of it, in pixels.
const SIZES: [u32; 4] = [320, 480, 640, 960];
/// Each has it with its eyes open, and closed beside that.
const BUN: &str = "sad_bun";
/// Where the engine cuts sprites out of. It takes just one picture for that.
const SHEET: &str = "textureMap";

/// Light enough for black lines to be seen.
const BEHIND: Color = Color::rgb(58, 66, 62);
const WORDS: Color = Color::rgb(232, 236, 226);
/// raylib's own letters are only sharp at multiples of this.
const LETTERS: f32 = 10.0;

/// The scene that comes before the one of this name.
pub fn new(stage: &Stage, then: &'static str) -> Result<Scene> {
    let manager = &stage.manager;
    // Smooth lines need every pixel of the window, and not the small picture.
    manager.set_virtual_size(0, 0);
    manager.set_background_color(BEHIND);
    let size = fitting(manager.get_screen_height());
    let path = paths::core_pack()?.join(format!("splash/{BUN}_{size}.png"));
    let path = path.to_str().context("the path is not UTF-8")?;
    manager.set_asset(SHEET, beam::load_image(path)?)?;
    let size = size as f32;
    let eyes = |name, at| {
        let part = Rectangle::new(at, 0.0, size, size);
        Sprite::new(manager, name, Vector2::new(0.0, 0.0), part)
    };
    let splash = Splash {
        stage: stage.clone(),
        then,
        size,
        eyes: [eyes("eyes open", 0.0)?, eyes("eyes closed", size)?],
        words: Text::new(MAKER, 0.0, 0.0),
        time: 0.0,
        is_over: false,
    };
    let nodes = (splash.eyes.clone(), splash.words.clone());
    splash.place(manager);
    let scene = Scene::with_behavior(NAME, splash);
    for eyes in &nodes.0 {
        scene.add(eyes);
    }
    scene.add(&nodes.1);
    Ok(scene)
}

struct Splash {
    stage: Stage,
    then: &'static str,
    size: f32,
    /// With its eyes open, and closed.
    eyes: [Sprite; 2],
    words: Text,
    time: f32,
    is_over: bool,
}

/// The largest picture that takes no more than half of a window this high.
fn fitting(height: i32) -> u32 {
    let fits = |&&size: &&u32| i64::from(size) * 2 <= i64::from(height);
    *SIZES.iter().rev().find(fits).unwrap_or(&SIZES[0])
}

fn blinks(time: f32) -> bool {
    time % (OPEN + CLOSED) >= OPEN
}

impl Splash {
    /// In the middle, whatever has become of the window.
    fn place(&self, manager: &Manager) {
        let (width, height) = (
            manager.get_screen_width() as f32,
            manager.get_screen_height() as f32,
        );
        let letters = (self.size / 8.0 / LETTERS).round() * LETTERS;
        let spacing = letters / LETTERS;
        // Only wrong if there is no font at all.
        let wide = beam::measure_text_ex(MAKER, letters, spacing, None).map_or(0.0, |size| size.x);
        let top = ((height - self.size - letters * 1.5) / 2.0).round();
        let closed = blinks(self.time);
        for (eyes, shown) in self.eyes.iter().zip([!closed, closed]) {
            eyes.set_position(Vector2::new(((width - self.size) / 2.0).round(), top));
            eyes.set_active(shown);
        }
        self.words.set_font_size(letters);
        self.words.set_font_spacing(spacing);
        self.words.set_color(WORDS);
        let below = top + self.size + letters * 0.5;
        self.words
            .set_position(((width - wide) / 2.0).round(), below);
    }
}

impl SceneBehavior for Splash {
    fn update(&mut self, _: &Scene, delta: f32, manager: &Manager) {
        self.stage.frame(delta, false);
        // The first frame has all the time in it that loading took.
        self.time += delta.min(0.1);
        self.place(manager);
        let input = Input::read(manager, &self.stage.settings().keys);
        if !self.is_over && (input.any || self.time >= LASTS) {
            self.is_over = true;
            self.stage.show(self.then);
        }
    }

    fn on_exit(&mut self, _: &Scene, manager: &Manager) {
        manager.set_virtual_size(0, PICTURE_HEIGHT);
        self.stage.set_air(Air::default());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_never_stretched_nor_larger_than_half_the_window() {
        assert_eq!(fitting(720), 320);
        assert_eq!(fitting(1080), 480);
        assert_eq!(fitting(1440), 640);
        assert_eq!(fitting(2160), 960);
        // There is none smaller.
        assert_eq!(fitting(400), 320);
    }

    #[test]
    fn there_is_a_picture_of_every_size() {
        let folder = paths::core_pack().unwrap().join("splash");
        for size in SIZES {
            let data = std::fs::read(folder.join(format!("{BUN}_{size}.png"))).unwrap();
            // Width and height are the first things in a PNG.
            let number = |at: usize| u32::from_be_bytes(data[at..at + 4].try_into().unwrap());
            assert_eq!((number(16), number(20)), (2 * size, size));
        }
    }

    #[test]
    fn it_cries_for_a_second_and_blinks_shortly() {
        assert!(!blinks(0.0) && !blinks(0.99));
        assert!(blinks(1.05));
        assert!(!blinks(1.2) && !blinks(2.1));
        assert!(blinks(2.2));
        // It ends with its eyes open.
        assert!(!blinks(LASTS - 0.01));
    }
}
