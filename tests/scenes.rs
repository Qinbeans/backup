//! Going between the menu and raids. It needs a window, and so a display:
//!
//!     cargo test --test scenes -- --ignored

use std::cell::Cell;
use std::rc::Rc;

use backup::config::settings::Settings;
use backup::content::kit::{Gun, Kit};
use backup::logging::context;
use backup::menus::scene as menu;
use backup::menus::screens::Screen;
use backup::raid::{self, Appears, Setup};
use backup::render::window;
use backup::stage::Stage;
use backup::storage::settings::Store;
use backup::storage::stash::Locker;
use backup::utils::frames::Frames;
use beam::{Manager, Node, NodeBehavior};

/// Goes somewhere else every thirty frames, and notes whether that is in a raid. In each a
/// shot is fired, and what the player carries is looked at.
struct Walk {
    stage: Stage,
    frame: u32,
    in_raid: Rc<Cell<u32>>,
}

impl NodeBehavior for Walk {
    fn update(&mut self, _: &Node, _: f32, manager: &Manager) {
        self.frame += 1;
        if self.frame % 30 == 25 {
            let expected = self.frame / 30 % 2 == 1;
            assert_eq!(context::raid().is_some(), expected, "frame {}", self.frame);
            assert_eq!(manager.is_mouse_captured(), expected, "the mouse");
            self.in_raid.set(self.in_raid.get() + u32::from(expected));
        }
        match self.frame {
            30 | 90 | 150 => {
                let locker = Locker::unsaved().unwrap();
                let setup = Setup {
                    pack: Some(locker.taken_along(raid::ROOM).unwrap()),
                    mode: "test",
                    seed: 1,
                    kit: Kit {
                        weapons: ["weapons/g9", "weapons/bernard"]
                            .map(|folder| Some(Gun::plain(folder))),
                        magazines: vec!["core:g9_magazine"],
                        shells: Vec::new(),
                        armour: Vec::new(),
                    },
                    enemies: vec![Appears::Somewhere; 2],
                    script: Some("10:inventory,12:inventory,14:fire".parse().unwrap()),
                    ..Setup::default()
                };
                let raid = raid::new(&self.stage, setup).unwrap();
                self.stage.show_new(&raid);
            }
            60 | 120 => self.stage.show(menu::NAME),
            180 => manager.close(),
            _ => {}
        }
    }
}

#[test]
#[ignore = "opens a window"]
fn raids_can_be_entered_again_and_again() {
    let app = window::open(&Settings::default().look(), false).unwrap();
    let mut store = Store::unsaved();
    store.override_with(|settings| settings.master = 0.0);
    let stage = Stage::new(&app, store, Frames::new(None, None)).unwrap();
    stage.show_new(&menu::new(&stage, &[Screen::Title], 1, Locker::unsaved().unwrap()).unwrap());
    let in_raid = Rc::new(Cell::new(0));
    let walk = Walk {
        stage: stage.clone(),
        frame: 0,
        in_raid: in_raid.clone(),
    };
    app.get_event().add(&Node::with_behavior("walk", walk));
    stage.run(&app).unwrap();
    assert_eq!(in_raid.get(), 3);
}
