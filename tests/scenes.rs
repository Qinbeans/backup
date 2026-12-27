//! Going between the menu and raids. It needs a window, and so a display:
//!
//!     cargo test --test scenes -- --ignored

use std::cell::Cell;
use std::rc::Rc;

use backup::config::settings::Settings;
use backup::logging::context;
use backup::menus::scene as menu;
use backup::menus::screens::Screen;
use backup::raid::{self, Setup};
use backup::render::window;
use backup::stage::Stage;
use backup::storage::settings::Store;
use backup::storage::stash::Locker;
use backup::utils::frames::Frames;
use beam::{Manager, Node, NodeBehavior};

/// Goes somewhere else every ten frames, and notes whether that is in a raid.
struct Walk {
    stage: Stage,
    frame: u32,
    in_raid: Rc<Cell<u32>>,
}

impl NodeBehavior for Walk {
    fn update(&mut self, _: &Node, _: f32, manager: &Manager) {
        self.frame += 1;
        if self.frame % 10 == 5 {
            let expected = self.frame / 10 % 2 == 1;
            assert_eq!(context::raid().is_some(), expected, "frame {}", self.frame);
            assert_eq!(manager.is_mouse_captured(), expected, "the mouse");
            self.in_raid.set(self.in_raid.get() + u32::from(expected));
        }
        match self.frame {
            10 | 30 | 50 => {
                let setup = Setup {
                    mode: "test",
                    seed: 1,
                    weapons: [Some("weapons/pistol"), Some("weapons/smg")],
                    start: None,
                    paused: false,
                    red_dot: false,
                    aiming: false,
                };
                let raid = raid::new(&self.stage, setup).unwrap();
                self.stage.show_new(&raid);
            }
            20 | 40 => self.stage.show(menu::NAME),
            60 => manager.close(),
            _ => {}
        }
    }
}

#[test]
#[ignore = "opens a window"]
fn raids_can_be_entered_again_and_again() {
    let app = window::open(&Settings::default().look(), false).unwrap();
    let stage = Stage::new(&app, Store::unsaved(), Frames::new(None, None)).unwrap();
    stage.show_new(&menu::new(&stage, &[Screen::Title], 1, Locker::unsaved()).unwrap());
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
