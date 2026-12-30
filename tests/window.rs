//! What needs a window, and so a display:
//!
//!     cargo test --test window -- --ignored
//!
//! There can be one window in a process, so only one test opens any here.

use std::cell::RefCell;
use std::process::Command;
use std::rc::Rc;
use std::{env, fs};

use anyhow::Result;
use backup::config::settings::Settings;
use backup::content::pack::Air;
use backup::render::level::{self, Lights};
use backup::render::shaders::{Look, WorldShader};
use backup::render::voxel::MeshArrays;
use backup::render::{view, window};
use backup_sim::level::Level;
use backup_sim::level::rooms::test_room;
use backup_sim::player::BODY;
use backup_sim::utils::rng::Rng;
use backup_sim::utils::vec3::Vec3;
use beam::{
    App, Camera3D, Color, Manager, Mesh3D, Node, NodeBehavior, Scene, SceneBehavior, Vector3,
};
use uuid::Uuid;

/// Nothing in the game has this colour, so where it shows, one looks through a crack.
const BEHIND: Color = Color::rgb(255, 0, 255);
const VIEWS: usize = 400;

struct Shot {
    eye: Vec3,
    yaw: f32,
    pitch: f32,
    wobble: f32,
}

/// Looks from one place after another, and counts the pixels that show what is behind.
struct Looking {
    shots: Vec<Shot>,
    next: usize,
    camera: Camera3D,
    shader: WorldShader,
}

impl SceneBehavior for Looking {
    fn update(&mut self, _: &Scene, _: f32, manager: &Manager) {
        let shot = &self.shots[self.next];
        let head = view::Head {
            eye: shot.eye,
            yaw: shot.yaw,
            pitch: shot.pitch,
            roll: 0.0,
        };
        view::aim(&self.camera, head);
        let look = Look {
            wobble: shot.wobble,
            // Out of sight: fog could hide a crack.
            fog_range: [1e6, 2e6],
            ..Settings::default().look(&Air::default())
        };
        self.shader.apply(&look, manager);
        self.next += 1;
        if self.next == self.shots.len() {
            manager.close();
        }
    }
}

struct Count(Rc<RefCell<Vec<usize>>>);

impl NodeBehavior for Count {
    fn draw(&mut self, _: &Node, _: &Manager) {
        let pixels = beam::load_image_from_screen().unwrap().pixels().unwrap();
        let behind = |p: &&[u8]| p[..3] == [BEHIND.r, BEHIND.g, BEHIND.b];
        self.0
            .borrow_mut()
            .push(pixels.chunks_exact(4).filter(behind).count());
    }
}

/// How many pixels show what is behind, for each of `shots`.
fn cracks(
    shots: Vec<Shot>,
    fill: impl FnOnce(&App, &Camera3D, &WorldShader) -> Result<()>,
) -> Vec<usize> {
    let windowed = Settings {
        borderless: false,
        ..Settings::default()
    };
    let (app, _screen) =
        window::open(&Settings::default().look(&Air::default()), &windowed).unwrap();
    // There is only ever one, and whoever gets none is told what it takes.
    let none = window::open(&Settings::default().look(&Air::default()), &windowed).err();
    assert!(none.unwrap().to_string().contains("OpenGL 3.3"));
    app.get_manager().set_background_color(BEHIND);
    let shader = WorldShader::new().unwrap();
    let camera = Camera3D::new("camera", Vector3::default(), Vector3::default());
    camera.set_fovy(Settings::default().field_of_view);
    camera.set_fine(true);
    fill(&app, &camera, &shader).unwrap();
    let looking = Looking {
        shots,
        next: 0,
        camera: camera.clone(),
        shader,
    };
    let scene = Scene::with_behavior("looking", looking);
    let counts = Rc::new(RefCell::new(Vec::new()));
    scene.add(&camera);
    scene.add(&Node::with_behavior("count", Count(counts.clone())));
    app.get_scene_manager().add(&scene);
    app.get_scene_manager()
        .switch_to_scene("looking", &app.get_manager());
    app.init();
    app.run();
    counts.take()
}

/// Places all over the room where somebody could stand, looking anywhere.
fn views(level: &Level) -> Vec<Shot> {
    let mut rng = Rng::new(7);
    let mut between = |low: f32, high: f32| low + (high - low) * rng.below(10_000) as f32 / 1e4;
    let mut shots = Vec::new();
    while shots.len() < VIEWS {
        let feet = Vec3::new(between(0.8, 15.2), level.spawn.y, between(0.8, 11.2));
        if !BODY.is_stuck(level, feet) {
            shots.push(Shot {
                eye: feet + Vec3::new(0.0, 1.65, 0.0),
                yaw: between(0.0, 360.0),
                pitch: between(-60.0, 60.0),
                wobble: [0.0, 1.0, 2.0, 6.0][shots.len() % 4],
            });
        }
    }
    shots
}

/// The wrong way to do it, to know that the test would notice: a wall whose left half is
/// one big face, and whose right half is small ones that meet the middle of its edge.
fn merged_wall(app: &App, camera: &Camera3D, shader: &WorldShader) -> Result<()> {
    let mut arrays = MeshArrays::default();
    let mut face = |x: f32, y: f32, width: f32, height: f32| {
        let first = (arrays.vertices.len() / 3) as u16;
        for (dx, dy) in [(0.0, 0.0), (width, 0.0), (width, height), (0.0, height)] {
            arrays.vertices.extend([x + dx, y + dy, 0.0]);
            arrays.texcoords.extend([0.0, 0.0]);
            arrays.colors.extend([0, 90, 0, 255]);
        }
        arrays.indices.extend([0, 1, 2, 0, 2, 3].map(|i| first + i));
    };
    face(-20.0, -20.0, 20.0, 40.0);
    for row in 0..40 {
        face(0.0, row as f32 - 20.0, 20.0, 1.0);
    }
    let manager = app.get_manager();
    let node = Mesh3D::new(
        &manager,
        "wall",
        "wall",
        arrays.upload()?,
        Vector3::default(),
    );
    node.set_shader(&shader.shader);
    camera.add(&node);
    Ok(())
}

#[test]
#[ignore = "opens windows"]
fn wobble_opens_no_cracks() {
    let level = test_room(1);
    let shots = views(&level);
    let wobbles: Vec<f32> = shots.iter().map(|shot| shot.wobble).collect();
    let counts = cracks(shots, |app, camera, shader| {
        level::show(
            "cracks",
            &level,
            &Lights::of(&level, &Air::default()),
            camera,
            shader,
            &app.get_manager(),
        )
        .map(drop)
    });
    assert_eq!(counts.len(), VIEWS);
    let open: Vec<_> = counts
        .iter()
        .zip(&wobbles)
        .enumerate()
        .filter(|(_, (n, _))| **n > 0)
        .collect();
    assert!(open.is_empty(), "view, (pixels, wobble): {open:?}");

    let shots = |wobble| {
        let from_the_side = |i: usize| Shot {
            eye: Vec3::new(1.0 + i as f32 * 0.037, 0.3, 3.0),
            yaw: -30.0,
            pitch: 7.0,
            wobble,
        };
        (0..40).map(from_the_side).collect()
    };
    let still: usize = cracks(shots(0.0), merged_wall).iter().sum();
    let wobbling: usize = cracks(shots(1.0), merged_wall).iter().sum();
    println!("the merged wall shows {still} pixels when still, {wobbling} when wobbling");
    assert!(wobbling > 50, "the test does not notice cracks: {wobbling}");
}

#[test]
#[ignore = "opens windows"]
fn whoever_has_a_broken_pack_is_told_what_to_do() {
    let at = env::temp_dir().join(format!("backup-start-{}", Uuid::new_v4()));
    // Nothing is in its pack.
    fs::create_dir_all(at.join("packs/core")).unwrap();
    let game = at.join(format!("backup{}", env::consts::EXE_SUFFIX));
    fs::copy(env!("CARGO_BIN_EXE_backup"), &game).unwrap();
    let says = |args: &[&str]| {
        let mut command = Command::new(&game);
        command.args(["--windowed", "--frames", "1"]).args(args);
        for folder in ["DATA_HOME", "CONFIG_HOME", "STATE_HOME"] {
            command.env(format!("XDG_{folder}"), at.join("files"));
        }
        for folder in ["LOCALAPPDATA", "APPDATA"] {
            command.env(folder, at.join("files"));
        }
        let output = command.output().unwrap();
        assert_eq!(output.status.code(), Some(1));
        String::from_utf8_lossy(&output.stderr).into_owned()
    };
    let said = says(&[]);
    assert!(said.contains("Install it again"), "{said}");
    // Whoever types that may have asked for what there is not.
    let said = says(&["--start", "2,6,0,0"]);
    assert!(!said.contains("Install it again"), "{said}");
    fs::remove_dir_all(at).unwrap();
}
