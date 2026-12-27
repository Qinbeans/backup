//! What all scenes share, and moving between them.

use std::cell::{RefCell, RefMut};
use std::rc::Rc;

use anyhow::{Error, Result};
use beam::{App, Manager, Scene, SceneManager};

use crate::config::settings::Settings;
use crate::menus::screens::Setting;
use crate::render::shaders::WorldShader;
use crate::storage::settings::Store;
use crate::utils::frames::Frames;

/// Handles to the same few things; cloning it copies none of them.
#[derive(Clone)]
pub struct Stage {
    pub manager: Manager,
    pub shader: Rc<WorldShader>,
    scenes: SceneManager,
    settings: Rc<RefCell<Store>>,
    frames: Rc<RefCell<Frames>>,
    failure: Rc<RefCell<Option<Error>>>,
}

impl Stage {
    pub fn new(app: &App, settings: Store, frames: Frames) -> Result<Self> {
        Ok(Self {
            manager: app.get_manager(),
            shader: Rc::new(WorldShader::new()?),
            scenes: app.get_scene_manager(),
            settings: Rc::new(RefCell::new(settings)),
            frames: Rc::new(RefCell::new(frames)),
            failure: Rc::default(),
        })
    }

    pub fn settings(&self) -> Settings {
        self.settings.borrow().get()
    }

    pub fn store(&self) -> RefMut<'_, Store> {
        self.settings.borrow_mut()
    }

    /// Turn a setting up or down, and let it take effect.
    pub fn adjust(&self, setting: Setting, up: bool) {
        self.store().change(|settings| setting.adjust(settings, up));
        let borderless = self.settings().borderless;
        if borderless != self.manager.is_borderless() {
            self.manager.set_borderless(borderless);
        }
    }

    /// Add a scene, in place of any other of its name.
    pub fn add(&self, scene: &Scene) {
        // `App::init` is never called, as it would prepare the first scenes twice.
        scene.init(&self.manager);
        self.scenes.add(scene);
    }

    /// Add a scene, and show it once this frame is done.
    pub fn show_new(&self, scene: &Scene) {
        self.add(scene);
        self.show(&scene.get_name());
    }

    pub fn show(&self, name: &str) {
        self.scenes.switch_to_scene(name, &self.manager);
    }

    /// The part of every frame's update that is the same in all scenes.
    pub fn frame(&self, delta: f32) {
        self.shader.apply(&self.settings().look(), &self.manager);
        self.frames.borrow_mut().tick(delta, &self.manager);
    }

    /// Close the game because of an error, for whom there is nobody to return it to.
    pub fn fail(&self, error: Error) {
        self.failure.borrow_mut().get_or_insert(error);
        self.manager.close();
    }

    /// Run the game until it closes.
    pub fn run(&self, app: &App) -> Result<()> {
        app.run();
        self.failure.take().map_or(Ok(()), Err)
    }
}
