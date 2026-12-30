//! Going between the menu and raids. It needs a window, and so a display:
//!
//!     cargo test --test scenes -- --ignored

use std::cell::Cell;
use std::rc::Rc;

use backup::config::settings::Settings;
use backup::content::kit::Kit;
use backup::content::looks::{Kind, Looks};
use backup::content::pack::Air;
use backup::content::placeholders;
use backup::logging::context;
use backup::menus::scene as menu;
use backup::menus::screens::Screen;
use backup::raid::{self, Appears, Loading, Setup};
use backup::render::window;
use backup::stage::Stage;
use backup::storage::character::Sheet;
use backup::storage::settings::Store;
use backup::storage::stash::Locker;
use backup::utils::frames::Frames;
use backup::utils::now::Now;
use beam::{Manager, Node, NodeBehavior, Scene, SceneBehavior};

/// What is worn, raid by raid. Each comes twice in a row, as meshes have the names of the guns.
const WORN: [[Option<&str>; 2]; 6] = [
    [Some("weapons/g9"), Some("weapons/bernard")],
    [Some("weapons/g9"), Some("weapons/bernard")],
    [Some("weapons/smg9"), Some("weapons/add")],
    [Some("weapons/smg9"), Some("weapons/add")],
    [None, None],
    [None, None],
];

/// Goes somewhere else every thirty frames, and notes whether that is in a raid. In each a
/// shot is fired, and what the player carries is looked at and thrown on the floor.
struct Walk {
    stage: Stage,
    frame: u32,
    in_raid: Rc<Cell<u32>>,
}

impl NodeBehavior for Walk {
    fn update(&mut self, _: &Node, _: f32, manager: &Manager) {
        self.frame += 1;
        let (at, raids) = (self.frame / 30, WORN.len() as u32);
        if self.frame % 30 == 25 {
            let expected = at % 2 == 1;
            assert_eq!(context::raid().is_some(), expected, "frame {}", self.frame);
            assert_eq!(manager.is_mouse_captured(), expected, "the mouse");
            self.in_raid.set(self.in_raid.get() + u32::from(expected));
        }
        match self.frame % 30 {
            0 if at == 2 * raids => manager.close(),
            0 if at % 2 == 1 => self.stage.show(READY),
            0 => self.stage.show(menu::NAME),
            _ => {}
        }
    }
}

const READY: &str = "ready";

/// Starts a raid from its own update, as the menu does. What happens to scenes meanwhile
/// waits until the update is over, so a raid that is still there then is in the way.
struct Ready {
    stage: Stage,
    raids: usize,
}

impl SceneBehavior for Ready {
    fn update(&mut self, _: &Scene, _: f32, _: &Manager) {
        let locker = Locker::unsaved().unwrap();
        let setup = Setup {
            pack: Some(locker.taken_along(raid::ROOM).unwrap()),
            mode: "test",
            seed: self.raids as u64,
            kit: Kit {
                goggles: None,
                looks: Looks::default().with(Kind::Shirt, self.raids + 1),
                gloves: Some("items/work_gloves"),
                weapons: WORN[self.raids]
                    .map(|folder| folder.map(|folder| placeholders::new_gun(folder).unwrap())),
                magazines: vec![("core:g9_magazine", "core:9mm")],
                shells: Vec::new(),
                armour: Default::default(),
            },
            enemies: vec![Appears::Somewhere; 2],
            script: Some("4:fire,8:inventory,10:drop*3,14:inventory".parse().unwrap()),
            ..Setup::default()
        };
        self.raids += 1;
        let raid = Loading::at_once(&self.stage, setup).unwrap();
        self.stage.show_new(&raid);
    }
}

#[test]
#[ignore = "opens a window"]
fn raids_can_be_entered_again_and_again() {
    let windowed = Settings {
        borderless: false,
        ..Settings::default()
    };
    let (app, screen) =
        window::open(&Settings::default().look(&Air::default()), &windowed).unwrap();
    let mut store = Store::unsaved();
    store.override_with(|settings| settings.master = 0.0);
    let stage = Stage::new(
        (&app, screen),
        store,
        Sheet::default(),
        Frames::new(None, None, Vec::new()),
    )
    .unwrap();
    stage.show_new(
        &menu::new(
            &stage,
            &[Screen::Title],
            None,
            Now::default(),
            Locker::unsaved().unwrap(),
            false,
        )
        .unwrap(),
    );
    let ready = Ready {
        stage: stage.clone(),
        raids: 0,
    };
    stage.add(&Scene::with_behavior(READY, ready));
    let in_raid = Rc::new(Cell::new(0));
    let walk = Walk {
        stage: stage.clone(),
        frame: 0,
        in_raid: in_raid.clone(),
    };
    app.get_event().add(&Node::with_behavior("walk", walk));
    stage.run(&app).unwrap();
    assert_eq!(in_raid.get(), WORN.len() as u32);
}
