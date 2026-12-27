use anyhow::{Result, ensure};
use backup_sim::STEP_RATE;
use backup_sim::level::rooms::test_room;
use backup_sim::player::{BODY, WALK_SPEED, Weapon};
use backup_sim::protocol::{Event, Snapshot};
use backup_sim::raid::Raid;
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Manager, Scene, SceneBehavior, Vector3};
use uuid::Uuid;

use super::clock::Clock;
use super::input::{Aim, Keys, Weapons};
use crate::config::keys;
use crate::content::handling;
use crate::logging::context::{self, InRaid};
use crate::logging::events;
use crate::menus::input::Input;
use crate::menus::pages::{Outcome, Pages};
use crate::menus::screens::Screen;
use crate::menus::{self, Writing};
use crate::render::hands::{Hands, Holding};
use crate::render::level::{self, Lights};
use crate::render::view;
use crate::stage::Stage;

pub const NAME: &str = "raid";

/// How much of the usual field of view is left while aiming.
const CLOSER: f32 = 0.72;

/// Where to start instead of the level's own place, in metres and degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Start {
    pub x: f32,
    pub z: f32,
    pub yaw: f32,
    pub pitch: f32,
}

/// What a raid begins with.
#[derive(Clone, Copy, Debug)]
pub struct Setup {
    pub mode: &'static str,
    /// What the room is made from.
    pub seed: u64,
    /// The models of the two weapons, by their folders in the core pack.
    pub weapons: [Option<&'static str>; 2],
    pub start: Option<Start>,
    /// Open its menu at once.
    pub paused: bool,
    /// Put the red dot on the guns that have a place for it.
    pub red_dot: bool,
    /// Keep aiming, to look at it.
    pub aiming: bool,
}

/// A raid in the test room, which is the only place there is so far.
pub fn new(stage: &Stage, setup: Setup) -> Result<Scene> {
    let Setup {
        mode,
        seed,
        weapons,
        start,
        paused,
        red_dot,
        aiming,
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
    let rules = weapons.map(|folder| {
        let raise = handling::of(folder?)?.raise;
        let aim_steps = (raise * STEP_RATE as f32).round() as u16;
        Some(Weapon { aim_steps })
    });
    let raid = Raid::new(room, rules);

    let (shader, manager) = (&stage.shader, &stage.manager);
    let lights = Lights::of(raid.level());
    let camera = Camera3D::new("world", Vector3::default(), Vector3::default());
    let name = format!("test room {seed}");
    level::show(&name, raid.level(), &lights, &camera, shader, manager)?;
    let hands = Hands::new(weapons, red_dot, manager)?;

    let cameras = [camera.clone(), hands.camera().clone()];
    let scene = Scene::with_behavior(
        NAME,
        Playing {
            stage: stage.clone(),
            under_way: None,
            mode,
            seed,
            before: raid.snapshot(),
            weapons: Weapons {
                out: raid.snapshot().player.hands.out(),
                aiming: false,
            },
            always_aiming: aiming,
            raid,
            clock: Clock::default(),
            aim,
            lights,
            camera,
            hands,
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
    lights: Lights,
    camera: Camera3D,
    hands: Hands,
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
        let command = keys.command(&self.looking(), weapons);
        for event in self.raid.step(&command) {
            match event {
                Event::Footstep { surface } => {
                    tracing::trace!(event = events::FOOTSTEP, surface = ?surface);
                }
                Event::Bumped { speed } => {
                    tracing::debug!(event = events::PLAYER_BUMPED, speed_mps = speed);
                }
            }
        }
        context::set_step(self.raid.snapshot().step);
    }

    fn show(&mut self) {
        let settings = self.stage.settings();
        let (before, now) = (self.before.player, self.raid.snapshot().player);
        let eye = before.eye().lerp(now.eye(), self.clock.part());
        let (part, aimed, looking) = (self.clock.part(), self.aimed(), self.looking());
        let closer = 1.0 + (CLOSER - 1.0) * aimed;
        self.camera.set_fovy(settings.field_of_view * closer);
        // Straight from the mouse and not from the rules, so that aiming never lags.
        view::aim(&self.camera, eye, looking.yaw, looking.pitch);
        let holding = Holding {
            out: now.hands.out().into(),
            raised: if before.hands.out() == now.hands.out() {
                between(before.hands.raised(), now.hands.raised(), part)
            } else {
                now.hands.raised()
            },
            aimed,
            walked: between(before.walked, now.walked, part),
            swing: now.velocity.length() / WALK_SPEED * settings.bob,
        };
        let light = self.lights.at(eye, Vec3::new(0.0, 1.0, 0.0));
        let manager = &self.stage.manager;
        self.hands.show(holding, light, &settings.look(), manager);
        if let Some(writing) = &mut self.writing {
            match &self.menu {
                Some(pages) => writing.show(pages, &settings, self.time),
                None => writing.clear(),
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
        self.time += delta;
        let keys = self.input(manager);
        for _ in 0..self.clock.advance(delta) {
            self.step(keys);
        }
        self.show();
        self.stage.frame(delta);
        scene.update_children(delta, manager);
    }

    fn on_exit(&mut self, _: &Scene, manager: &Manager) {
        manager.set_mouse_captured(false);
        self.under_way = None;
    }
}
