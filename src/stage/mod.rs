//! What all scenes share, and moving between them.

use std::cell::{Cell, RefCell, RefMut};
use std::rc::Rc;

use anyhow::{Error, Result};
use backup_sim::character::Character;
use beam::{App, Color, Manager, Scene, SceneManager};

use crate::audio::{self, Bank, Music};
use crate::config::bindings::{Action, Bind, Bindings};
use crate::config::paths;
use crate::config::settings::Settings;
use crate::content::looks::{Kind, Looks};
use crate::content::pack::Air;
use crate::menus::screens::Setting;
use crate::online::Online;
use crate::render::shaders::{Look, ScreenShader, WorldShader};
use crate::render::vision::Vision;
use crate::render::window;
use crate::storage::character::Sheet;
use crate::storage::settings::Store;
use crate::storage::stash::Locker;
use crate::utils::frames::Frames;

/// Seconds between two of the shots that tell how loud sound effects are.
const BETWEEN_TESTS: f32 = 0.4;

/// Handles to the same few things; cloning it copies none of them.
#[derive(Clone)]
pub struct Stage {
    pub manager: Manager,
    pub shader: Rc<WorldShader>,
    /// What everything goes through on its way to the screen.
    pub screen: Rc<ScreenShader>,
    has_sound: bool,
    scenes: SceneManager,
    settings: Rc<RefCell<Store>>,
    sheet: Rc<RefCell<Sheet>>,
    frames: Rc<RefCell<Frames>>,
    /// What the scene that is shown now is seen through.
    air: Rc<Cell<Air>>,
    vision: Rc<Cell<Vision>>,
    music: Rc<RefCell<Music>>,
    /// To hear how loud sound effects are while that is changed, and how long not to yet.
    test: Rc<(Bank, Cell<f32>)>,
    /// What a trader's deals sound like.
    shop: Rc<Bank>,
    /// What somebody had with them when they got out of a raid.
    pack: Rc<RefCell<Option<Locker>>>,
    online: Online,
    failure: Rc<RefCell<Option<Error>>>,
}

impl Stage {
    pub fn new(
        (app, screen): (&App, ScreenShader),
        settings: Store,
        sheet: Sheet,
        frames: Frames,
    ) -> Result<Self> {
        let manager = app.get_manager();
        let sound = audio::device(&manager);
        let test = paths::core_pack()?.join("weapons/g9/sounds");
        let test = sound.map_or_else(|| Ok(Bank::default()), |sound| Bank::load(&test, sound))?;
        let shop = paths::core_pack()?.join("sounds/shop");
        let shop = sound.map_or_else(|| Ok(Bank::default()), |sound| Bank::load(&shop, sound))?;
        Ok(Self {
            shop: Rc::new(shop),
            music: Rc::new(RefCell::new(Music::load(sound)?)),
            test: Rc::new((test, Cell::new(0.0))),
            has_sound: sound.is_some(),
            manager,
            shader: Rc::new(WorldShader::new()?),
            screen: Rc::new(screen),
            scenes: app.get_scene_manager(),
            settings: Rc::new(RefCell::new(settings)),
            sheet: Rc::new(RefCell::new(sheet)),
            frames: Rc::new(RefCell::new(frames)),
            air: Rc::default(),
            vision: Rc::default(),
            pack: Rc::default(),
            online: Online::default(),
            failure: Rc::default(),
        })
    }

    /// The same, and what happens in it is told to somebody.
    pub fn with_online(self, online: Online) -> Self {
        Self { online, ..self }
    }

    pub fn online(&self) -> &Online {
        &self.online
    }

    /// What plays sounds, if anything can.
    pub fn sound(&self) -> Option<&Manager> {
        self.has_sound.then_some(&self.manager)
    }

    pub fn settings(&self) -> Settings {
        self.settings.borrow().get()
    }

    /// Fill what is shown from now on with this air.
    pub fn set_air(&self, air: Air) {
        self.air.set(air);
        // Where nothing is drawn, the fog is complete.
        let [r, g, b] = self.vision.get().furthest(&air);
        self.manager.set_background_color(Color::rgb(r, g, b));
    }

    pub fn air(&self) -> Air {
        self.air.get()
    }

    /// How everything is drawn now.
    pub fn look(&self) -> Look {
        self.vision
            .get()
            .look(self.settings().look(&self.air.get()))
    }

    /// Everything is seen through this from now on. `time` is in seconds.
    pub fn see(&self, vision: Vision, time: f32) {
        self.vision.set(vision);
        self.shader.see(&vision, time);
        self.screen.see(&vision);
    }

    pub fn store(&self) -> RefMut<'_, Store> {
        self.settings.borrow_mut()
    }

    /// Who the player is now.
    pub fn character(&self) -> Character {
        self.sheet.borrow().character
    }

    /// Let something become of them. It is kept with the next [`Self::save_character`].
    pub fn change_character<T>(&self, change: impl FnOnce(&mut Character) -> T) -> T {
        change(&mut self.sheet.borrow_mut().character)
    }

    /// What they look like.
    pub fn looks(&self) -> Looks {
        self.sheet.borrow().looks
    }

    /// Have one of these from now on, by its number.
    pub fn wear(&self, kind: Kind, number: usize) {
        let mut sheet = self.sheet.borrow_mut();
        sheet.looks = sheet.looks.with(kind, number);
        sheet.save();
    }

    pub fn save_character(&self) {
        self.sheet.borrow().save();
    }

    /// Turn a setting up or down, and let it take effect.
    pub fn adjust(&self, setting: Setting, up: bool) {
        if setting == Setting::Monitor {
            window::count_screens(&self.manager);
        }
        self.store().change(|settings| setting.adjust(settings, up));
        let settings = self.settings();
        match setting {
            Setting::Borderless => self.manager.set_borderless(settings.borderless),
            Setting::Monitor => window::choose_screen(&self.manager, settings.screen),
            Setting::FrameLimit => self.manager.set_target_fps(settings.frame_limit as i32),
            _ => {}
        }
        self.test(setting);
    }

    /// Put a slider somewhere.
    pub fn slide(&self, setting: Setting, percent: u8) {
        self.store()
            .change(|settings| setting.slide(settings, percent));
        self.test(setting);
    }

    /// Put something on another key.
    ///
    /// Returns what had that one, and has the old one or none now.
    pub fn bind(&self, action: Action, bind: Bind) -> Option<Action> {
        let moved = self.settings().keys.set(action, bind);
        self.store().change(|settings| {
            settings.keys.set(action, bind);
        });
        moved
    }

    pub fn usual_keys(&self) {
        self.store()
            .change(|settings| settings.keys = Bindings::default());
    }

    fn test(&self, setting: Setting) {
        let (bank, wait) = &*self.test;
        if setting == Setting::Sfx && wait.get() <= 0.0 {
            let (_, volume) = self.settings().volumes();
            bank.play("fire", volume);
            wait.set(BETWEEN_TESTS);
        }
    }

    /// The sound of a deal, or of one that is refused.
    pub fn deal_sound(&self, name: &str) {
        let (_, volume) = self.settings().volumes();
        self.shop.play(name, volume);
    }

    /// Stop the music at once, until a scene with music follows one without.
    pub fn hush(&self) {
        self.music.borrow_mut().hush();
    }

    /// Leave a raid with this. The menu puts it into the stash.
    pub fn bring_home(&self, pack: Locker) {
        self.pack.replace(Some(pack));
    }

    pub fn brought_home(&self) -> Option<Locker> {
        self.pack.take()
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

    /// Let go of a scene that is over, with all it has. It must not be the one shown now. In
    /// an update or when a scene is entered, it only goes once that is done for all scenes.
    pub fn forget(&self, name: &str) {
        self.scenes.add(&Scene::new(name));
    }

    pub fn show(&self, name: &str) {
        self.scenes.switch_to_scene(name, &self.manager);
    }

    /// The part of every frame's update that is the same in all scenes. `music` is whether
    /// there is any in this one.
    pub fn frame(&self, delta: f32, music: bool) {
        let (volume, _) = self.settings().volumes();
        let mut songs = self.music.borrow_mut();
        songs.update(delta, music, volume, &self.manager);
        let (_, wait) = &*self.test;
        wait.set((wait.get() - delta).max(0.0));
        self.shader.apply(&self.look(), &self.manager);
        self.frames.borrow_mut().tick(delta, &self.manager);
    }

    /// How many pictures there are in a second, if that is to be seen.
    pub fn fps(&self) -> Option<u32> {
        let shown = self.settings().show_fps;
        self.frames.borrow().per_second().filter(|_| shown)
    }

    /// Close the game because of an error, for whom there is nobody to return it to.
    pub fn fail(&self, error: Error) {
        self.failure.borrow_mut().get_or_insert(error);
        self.manager.close();
    }

    /// What has gone wrong in a scene, if anything has.
    pub fn failed(&self) -> Result<()> {
        self.failure.take().map_or(Ok(()), Err)
    }

    /// Run the game until it closes.
    pub fn run(&self, app: &App) -> Result<()> {
        app.run();
        // The window can be closed in the middle of a raid.
        self.save_character();
        self.failed()
    }
}
