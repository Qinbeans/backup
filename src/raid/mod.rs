//! Playing a raid on this machine: input goes to the rules, and what they answer is shown.

mod clock;
mod input;

use anyhow::Result;
use backup_sim::level::rooms::test_room;
use backup_sim::player::{BODY, WALK_SPEED};
use backup_sim::protocol::{Event, Snapshot};
use backup_sim::raid::Raid;
use beam::{App, Camera3D, Manager, Scene, SceneBehavior, Vector3};
use uuid::Uuid;

use crate::config::keys;
use crate::config::settings::Settings;
use crate::logging::{context, events};
use crate::render::hands::Hands;
use crate::render::level::{self, Lights};
use crate::render::shaders::WorldShader;
use crate::render::view;
use crate::utils::frames::Frames;
use clock::Clock;
use input::{Aim, Keys};

/// Where to start instead of the level's own place, in metres and degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Start {
    pub x: f32,
    pub z: f32,
    pub yaw: f32,
    pub pitch: f32,
}

/// Play in the test room until the window closes.
pub fn play(
    app: &App,
    settings: Settings,
    seed: u64,
    start: Option<Start>,
    frames: Frames,
) -> Result<()> {
    let manager = app.get_manager();
    let mut room = test_room(seed);
    // The room is long in x, so look along it.
    let mut aim = Aim::new(90.0, 0.0);
    if let Some(start) = start {
        let mut spawn = room.spawn;
        (spawn.x, spawn.z) = (start.x, start.z);
        anyhow::ensure!(
            !BODY.is_stuck(&room, spawn),
            "there is no room to stand at {start:?}"
        );
        room.spawn = spawn;
        aim = Aim::new(start.yaw, start.pitch);
    }
    let raid = Raid::new(room);

    let shader = WorldShader::new()?;
    let lights = Lights::of(raid.level());
    let camera = Camera3D::new("world", Vector3::default(), Vector3::default());
    camera.set_fovy(settings.field_of_view);
    level::show(raid.level(), &lights, &camera, &shader, &manager)?;
    let hands = Hands::new(&shader, &manager)?;

    let cameras = [camera.clone(), hands.camera().clone()];
    let scene = Scene::with_behavior(
        "raid",
        Playing {
            before: raid.snapshot(),
            raid,
            clock: Clock::default(),
            aim,
            settings,
            shader,
            lights,
            camera,
            hands,
            frames,
        },
    );
    for camera in &cameras {
        scene.add(camera);
    }
    let scenes = app.get_scene_manager();
    scenes.add(&scene);

    let _in_raid = context::enter_raid(Uuid::new_v4());
    tracing::info!(event = events::RAID_STARTED, mode = "test_room", seed);
    scenes.switch_to_scene("raid", &manager);
    drop(scene);
    app.init();
    app.run();
    tracing::info!(
        event = events::RAID_ENDED,
        mode = "test_room",
        outcome = "closed"
    );
    Ok(())
}

struct Playing {
    raid: Raid,
    /// The state one step ago: what is shown lies between that and the present one.
    before: Snapshot,
    clock: Clock,
    aim: Aim,
    settings: Settings,
    shader: WorldShader,
    lights: Lights,
    camera: Camera3D,
    hands: Hands,
    frames: Frames,
}

impl Playing {
    fn input(&mut self, manager: &Manager) -> Keys {
        if !manager.is_mouse_captured() {
            if manager.is_key_pressed(keys::LEAVE) {
                manager.close();
            } else if manager.is_mouse_button_pressed(keys::TAKE_MOUSE) {
                manager.set_mouse_captured(true);
            }
            return Keys::default();
        }
        if manager.is_key_pressed(keys::LEAVE) {
            manager.set_mouse_captured(false);
            return Keys::default();
        }
        let moved = manager.get_mouse_delta();
        self.aim.turn(moved.x, moved.y, self.settings.sensitivity);
        Keys::read(manager)
    }

    fn step(&mut self, keys: Keys) {
        self.before = self.raid.snapshot();
        for event in self.raid.step(&keys.command(&self.aim)) {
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

    fn show(&self) {
        let (before, now) = (self.before.player, self.raid.snapshot().player);
        let eye = before.eye().lerp(now.eye(), self.clock.part());
        let walked = before.walked + (now.walked - before.walked) * self.clock.part();
        // Straight from the mouse and not from the rules, so that aiming never lags.
        view::aim(&self.camera, eye, self.aim.yaw, self.aim.pitch);
        let speed = now.velocity.length() / WALK_SPEED;
        self.hands.update(eye, walked, speed, &self.lights);
    }
}

impl SceneBehavior for Playing {
    fn on_enter(&mut self, _: &Scene, manager: &Manager) {
        manager.set_mouse_captured(true);
    }

    fn update(&mut self, scene: &Scene, delta: f32, manager: &Manager) {
        let keys = self.input(manager);
        for _ in 0..self.clock.advance(delta) {
            self.step(keys);
        }
        self.show();
        self.shader.apply(&self.settings.look, manager);
        self.frames.tick(delta, manager);
        scene.update_children(delta, manager);
    }

    fn on_exit(&mut self, _: &Scene, manager: &Manager) {
        manager.set_mouse_captured(false);
    }
}
