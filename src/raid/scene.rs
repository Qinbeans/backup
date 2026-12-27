use anyhow::{Result, ensure};
use backup_sim::STEP;
use backup_sim::level::rooms::test_room;
use backup_sim::player::{BODY, WALK_SPEED};
use backup_sim::protocol::{Event, Snapshot};
use backup_sim::raid::Raid;
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Manager, Scene, SceneBehavior, Vector3};
use uuid::Uuid;

use super::clock::Clock;
use super::effects::Effects;
use super::input::{Aim, Keys, Weapons};
use super::recoil::Recoil;
use super::script::Script;
use crate::audio::Sounds;
use crate::config::keys;
use crate::content::kit::Kit;
use crate::logging::context::{self, InRaid};
use crate::logging::events;
use crate::menus::input::Input;
use crate::menus::pages::{Outcome, Pages};
use crate::menus::screens::Screen;
use crate::menus::{self, Writing};
use crate::render::hands::{Hands, Holding, Motion};
use crate::render::level::{self, Lights, Marks};
use crate::render::view;
use crate::stage::Stage;

pub const NAME: &str = "raid";

/// How much of the usual field of view is left while aiming.
const CLOSER: f32 = 0.72;

/// Degrees that the view tilts when leaning over all the way.
const ROLL: f32 = 10.0;

/// Where to start instead of the level's own place, in metres and degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Start {
    pub x: f32,
    pub z: f32,
    pub yaw: f32,
    pub pitch: f32,
}

/// What a raid begins with.
#[derive(Clone, Debug, Default)]
pub struct Setup {
    pub mode: &'static str,
    /// What the room is made from.
    pub seed: u64,
    pub kit: Kit,
    pub start: Option<Start>,
    /// Open its menu at once.
    pub paused: bool,
    /// Keep aiming, to look at it.
    pub aiming: bool,
    /// Play by itself.
    pub script: Option<Script>,
}

/// A raid in the test room, which is the only place there is so far.
pub fn new(stage: &Stage, setup: Setup) -> Result<Scene> {
    let Setup {
        mode,
        seed,
        kit,
        start,
        paused,
        aiming,
        script,
    } = setup;
    let mut room = test_room(seed);
    // The room is long in x, so look along it.
    let mut aim = Aim::new(90.0, 0.0);
    if let Some(start) = start {
        let mut spawn = room.spawn;
        (spawn.x, spawn.z) = (start.x, start.z);
        ensure!(
            !BODY.is_stuck(&room, spawn),
            "there is no room to stand at {start:?}"
        );
        room.spawn = spawn;
        aim = Aim::new(start.yaw, start.pitch);
    }
    let raid = Raid::new(room, seed, &kit.rules()?);

    let (shader, manager) = (&stage.shader, &stage.manager);
    let lights = Lights::of(raid.level());
    let camera = Camera3D::new("world", Vector3::default(), Vector3::default());
    let name = format!("test room {seed}");
    level::show(&name, raid.level(), &lights, &camera, shader, manager)?;
    let marks = Marks::new(&camera, shader, manager)?;
    let hands = Hands::new(&kit.weapons, manager)?;
    let sounds = Sounds::new(&kit.weapons, stage.sound())?;

    let cameras = [camera.clone(), hands.camera().clone()];
    let scene = Scene::with_behavior(
        NAME,
        Playing {
            stage: stage.clone(),
            under_way: None,
            mode,
            seed,
            before: raid.snapshot(),
            weapons: Weapons::with(raid.snapshot().player.hands.out()),
            always_aiming: aiming,
            script,
            recoil: Recoil::default(),
            effects: Effects::default(),
            casing: false,
            marks,
            raid,
            clock: Clock::default(),
            aim,
            lights,
            camera,
            hands,
            sounds,
            writing: None,
            menu: paused.then(|| Pages::new(&[Screen::Paused])),
            time: 0.0,
        },
    );
    for camera in &cameras {
        scene.add(camera);
    }
    Ok(scene)
}

/// While there is one of these, a raid is being played. Its end is logged however it ends.
struct UnderWay {
    outcome: &'static str,
    _in_raid: InRaid,
}

impl Drop for UnderWay {
    fn drop(&mut self) {
        tracing::info!(event = events::RAID_ENDED, outcome = self.outcome);
    }
}

struct Playing {
    stage: Stage,
    under_way: Option<UnderWay>,
    mode: &'static str,
    seed: u64,
    raid: Raid,
    /// The state one step ago: what is shown lies between that and the present one.
    before: Snapshot,
    clock: Clock,
    aim: Aim,
    weapons: Weapons,
    always_aiming: bool,
    script: Option<Script>,
    recoil: Recoil,
    effects: Effects,
    /// Whether a casing has yet to be thrown out.
    casing: bool,
    marks: Marks,
    lights: Lights,
    camera: Camera3D,
    hands: Hands,
    sounds: Sounds,
    writing: Option<Writing>,
    /// What Escape opens. The raid goes on behind it.
    menu: Option<Pages>,
    time: f32,
}

impl Playing {
    fn input(&mut self, manager: &Manager) -> Keys {
        if let Some(pages) = &mut self.menu {
            let outcome = pages.update(&Input::read(manager));
            if let Some(outcome) = outcome {
                self.follow(outcome, manager);
            }
            return Keys::default();
        }
        if manager.is_key_pressed(keys::ESCAPE) {
            self.menu = Some(Pages::new(&[Screen::Paused]));
            self.weapons.let_go();
            manager.set_mouse_captured(false);
            return Keys::default();
        }
        let settings = self.stage.settings();
        self.weapons.read(manager, settings.aim_stays);
        let moved = manager.get_mouse_delta();
        // As much slower as things look larger.
        let slower = 1.0 + (CLOSER - 1.0) * self.aimed();
        self.aim
            .turn(moved.x, moved.y, settings.sensitivity * slower);
        Keys::read(manager)
    }

    /// How near the eye is to the sights right now, from 0 to 1.
    fn aimed(&self) -> f32 {
        let (before, now) = (self.before.player.hands, self.raid.snapshot().player.hands);
        between(before.aimed(), now.aimed(), self.clock.part())
    }

    /// Where the player really looks. While aiming, that is not quite where they want to.
    fn looking(&self) -> Aim {
        self.aim.breathing(self.time, self.aimed())
    }

    fn follow(&mut self, outcome: Outcome, manager: &Manager) {
        match outcome {
            Outcome::Opened(screen) => {
                tracing::info!(event = events::SCREEN_OPENED, screen = screen.name());
                self.stage.store().save();
            }
            Outcome::Adjust(setting, up) => self.stage.adjust(setting, up),
            Outcome::Slide(setting, percent) => self.stage.slide(setting, percent),
            Outcome::Resume => {
                self.menu = None;
                manager.set_mouse_captured(true);
            }
            Outcome::Abandon => {
                if let Some(under_way) = &mut self.under_way {
                    under_way.outcome = "abandoned";
                }
                self.under_way = None;
                self.stage.show(menus::scene::NAME);
            }
            Outcome::Exit => manager.close(),
            Outcome::Start(_) => {}
        }
    }

    fn step(&mut self, keys: Keys) {
        self.before = self.raid.snapshot();
        let mut weapons = self.weapons;
        // Not behind the menu.
        weapons.aiming = (weapons.aiming && self.menu.is_none()) || self.always_aiming;
        let mut command = keys.command(&self.looking(), weapons);
        let step = self.before.step + 1;
        if let Some(script) = &self.script {
            script.press(step, &mut command);
        }
        self.weapons.seen();
        let events = self.raid.step(&command);
        let (_, volume) = self.stage.settings().volumes();
        let (before, now) = (&self.before, self.raid.snapshot());
        self.sounds
            .step(before, &now, &events, command.fire, volume);
        for event in events {
            self.effects.follow(&event, step);
            match event {
                Event::Footstep { surface } => {
                    tracing::trace!(event = events::FOOTSTEP, surface = ?surface);
                }
                Event::Bumped { speed } => {
                    tracing::debug!(event = events::PLAYER_BUMPED, speed_mps = speed);
                }
                Event::Fired { weapon, kick, last } => {
                    self.recoil.add(kick);
                    tracing::debug!(event = events::SHOT_FIRED, weapon, last);
                }
                Event::Struck { hit } => {
                    let marked = self.marks.add(&hit, &self.lights, &self.stage.manager);
                    if let Err(error) = marked {
                        self.stage.fail(error);
                    }
                    tracing::trace!(event = events::SHOT_STRUCK, block = ?hit.block);
                }
                Event::Ejected => self.casing = true,
                Event::DryFired => tracing::debug!(event = events::DRY_FIRED),
                Event::Handled { stage } => {
                    tracing::debug!(event = events::GUN_HANDLED, stage = ?stage);
                }
                Event::Checked { magazine } => {
                    tracing::debug!(event = events::MAGAZINE_CHECKED, magazine = ?magazine);
                }
                Event::ModeChanged { mode } => {
                    tracing::debug!(event = events::FIRE_MODE_CHANGED, mode = ?mode);
                }
                Event::Refused { why } => {
                    tracing::debug!(event = events::GUN_REFUSED, why = ?why);
                }
            }
        }
        context::set_step(self.raid.snapshot().step);
    }

    fn show(&mut self, delta: f32) {
        let settings = self.stage.settings();
        let (before, now) = (self.before.player, self.raid.snapshot().player);
        let step = self.raid.snapshot().step;
        let eye = before.eye().lerp(now.eye(), self.clock.part());
        let (part, aimed, looking) = (self.clock.part(), self.aimed(), self.looking());
        let closer = 1.0 + (CLOSER - 1.0) * aimed;
        self.camera.set_fovy(settings.field_of_view * closer);
        // Straight from the mouse and not from the rules, so that aiming never lags.
        let over = between(before.leaning.over(), now.leaning.over(), part);
        let roll = if settings.lean_tilts {
            over * ROLL
        } else {
            0.0
        };
        view::aim(&self.camera, eye, looking.yaw, looking.pitch, roll);
        // As far as it has come, also between two steps.
        let doing = now.hands.doing().map(|doing| {
            let done = (f32::from(doing.done) - 1.0 + part).max(0.0);
            (doing.stage, done / f32::from(doing.takes))
        });
        let fired = self.effects.fired(step, now.hands.out());
        let ejects = std::mem::take(&mut self.casing).then(|| self.effects.shots());
        let holding = Holding {
            out: now.hands.out().into(),
            raised: if before.hands.out() == now.hands.out() {
                between(before.hands.raised(), now.hands.raised(), part)
            } else {
                now.hands.raised()
            },
            aimed,
            aiming: now.hands.aimed() > before.hands.aimed(),
            walked: between(before.walked, now.walked, part),
            swing: now.velocity.length() / WALK_SPEED * settings.bob,
            thrown: between(before.hands.recoiling(), now.hands.recoiling(), part),
            above: between(before.hands.above(), now.hands.above(), part),
            doing,
            nudged: self.effects.nudged(),
            motion: Motion::of(&now.hands, fired, doing),
            flash: self.effects.flash(step),
            ejects,
        };
        let flash = self.effects.light(step);
        self.stage.shader.flash(flash);
        // The gun is behind its own flash, and only catches some of it.
        let light = self.lights.at(eye, Vec3::new(0.0, 1.0, 0.0));
        let light = light.map(|channel| channel + flash * 0.5);
        let manager = &self.stage.manager;
        let look = settings.look();
        self.hands.show(holding, delta, light, &look, manager);
        if let Some(writing) = &mut self.writing {
            match &self.menu {
                Some(pages) => writing.show(pages, &settings, self.time),
                None => match self.effects.said() {
                    Some(words) => writing.say(words),
                    None => writing.clear(),
                },
            }
        }
    }
}

fn between(before: f32, now: f32, part: f32) -> f32 {
    before + (now - before) * part
}

impl SceneBehavior for Playing {
    fn init(&mut self, scene: &Scene, manager: &Manager) {
        self.writing = Some(Writing::new(scene));
        scene.init_children(manager);
    }

    fn on_enter(&mut self, _: &Scene, manager: &Manager) {
        manager.set_mouse_captured(self.menu.is_none());
        self.under_way = Some(UnderWay {
            outcome: "closed",
            _in_raid: context::enter_raid(Uuid::new_v4()),
        });
        let (mode, seed) = (self.mode, self.seed);
        tracing::info!(
            event = events::RAID_STARTED,
            mode,
            level = "test_room",
            seed
        );
    }

    fn update(&mut self, scene: &Scene, delta: f32, manager: &Manager) {
        let delta = if self.script.is_some() { STEP } else { delta };
        self.time += delta;
        let keys = self.input(manager);
        let steps = match self.script {
            Some(_) => 1,
            None => self.clock.advance(delta),
        };
        for _ in 0..steps {
            self.step(keys);
        }
        self.recoil.push(&mut self.aim, delta);
        self.effects.update(delta);
        self.marks.update(delta);
        self.show(delta);
        // Whoever hears a song does not hear what comes for them.
        self.stage.frame(delta, false);
        scene.update_children(delta, manager);
    }

    fn on_exit(&mut self, _: &Scene, manager: &Manager) {
        manager.set_mouse_captured(false);
        // The menu is drawn with the same shader.
        self.stage.shader.flash(0.0);
        self.under_way = None;
    }
}
