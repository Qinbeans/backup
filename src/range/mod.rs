//! The range in the Workshop: guns are tried there on targets, by the same rules as in a raid.
//!
//! Everything in it is a copy. What the player owns goes in as a [`Locker`](crate::storage::stash::Locker)
//! that is kept nowhere, and nothing ever comes back out: no things, no experience, no numbers, and
//! nobody is told of it.

mod lane;
mod notes;
mod panel;
mod rack;
mod signs;
mod targets;

pub use lane::level;
pub use notes::Notes;
pub use rack::{Armed, Rack};
pub use signs::Signs;
pub use targets::Targets;

use anyhow::Result;
use backup_sim::health::Wound;
use backup_sim::level::Hit;
use backup_sim::raid::Raid;
use backup_sim::utils::vec3::Vec3;
use beam::Scene;

use crate::content::pack;
use crate::menus::Boxes;
use crate::menus::stash::Words;
use crate::stage::Stage;

/// All that a range has beside what a raid has too.
pub struct Range {
    pub rack: Rack,
    pub targets: Targets,
    pub notes: Notes,
    boards: Vec<pack::Board>,
    panel: Option<Boxes>,
    _signs: Signs,
}

impl Range {
    pub fn new(rack: Rack, targets: Targets, boards: Vec<pack::Board>, signs: Signs) -> Self {
        let mut range = Self {
            rack,
            targets,
            notes: Notes::default(),
            boards,
            panel: None,
            _signs: signs,
        };
        range.holds(0);
        range
    }

    /// Before the words are, which go over it.
    pub fn init(&mut self, scene: &Scene, stage: &Stage) -> Result<()> {
        self.panel = Some(Boxes::new(scene, panel::BOXES));
        self.rack.init(scene, stage)
    }

    /// The gun at this place is out now, with what it fires.
    pub fn holds(&mut self, place: u8) {
        if let Some(label) = self.rack.label(place) {
            self.notes.takes(&label);
        }
    }

    /// A target was hit there, by somebody whose eye is here.
    pub fn is_hit(&mut self, raid: &Raid, who: u8, (eye, at): (Vec3, Vec3), wound: &Wound) {
        let step = raid.state().step;
        self.targets.is_hit(who, step);
        let Some(enemy) = raid.state().enemies[usize::from(who)].as_ref() else {
            return;
        };
        let name = self.targets.name(who);
        let left = notes::left(enemy, wound.limb, at - eye);
        self.notes
            .is_hit((who, name), step, (at - eye).length(), wound, left);
    }

    /// Something else was hit. That is told if it is one of the boards.
    pub fn is_struck(&mut self, step: u64, eye: Vec3, hit: &Hit) {
        let board = self
            .boards
            .iter()
            .find_map(|one| lane::on_board(one, hit.at));
        if let Some(off) = board {
            self.notes.is_on_board(step, (hit.at - eye).length(), off);
        }
    }

    /// What is told of the last hits, unless something else is `open`.
    pub fn show(&mut self, open: bool) -> Vec<Words> {
        let Some(boxes) = &mut self.panel else {
            return Vec::new();
        };
        boxes.clear();
        if open {
            return Vec::new();
        }
        panel::show(&self.notes, boxes)
    }

    /// What is told of each gun, in place of that.
    pub fn compare(&mut self) -> Vec<Words> {
        let Some(boxes) = &mut self.panel else {
            return Vec::new();
        };
        boxes.clear();
        panel::guns(&self.notes, boxes)
    }
}
