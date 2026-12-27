//! Changing the magazine of a gun by hand. At home that is done at once, and in a raid it takes
//! as long as a reload does, so that the inventory is never the quicker way.

use backup_sim::STEP_RATE;
use backup_sim::player::Weapon;
use backup_sim::stash::{Catalogue, Id, Refusal, Stash};

use super::context::{Choice, choose};
use super::drag::{Target, go};

/// What the player did, which is only carried out once the time is over.
#[derive(Clone, Debug, PartialEq)]
pub enum Deed {
    Go(Id, Target),
    Choose(Choice, Id),
}

impl Deed {
    pub fn carry_out(&self, stash: &mut Stash, catalogue: &Catalogue) -> Result<(), Refusal> {
        match self {
            Self::Go(id, to) => go(*id, *to, stash, catalogue),
            Self::Choose(choice, id) => choose(choice, *id, stash, catalogue),
        }
    }
}

/// What becomes of the magazine in one gun.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Change {
    pub gun: Id,
    /// One comes out, and one goes in.
    pub out: bool,
    pub back_in: bool,
}

/// Something that is heard on the way, from one of the guns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Heard {
    pub gun: Id,
    pub sound: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Stage {
    heard: Heard,
    /// In seconds from the beginning.
    ends: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Swap {
    deed: Deed,
    pub changes: Vec<Change>,
    /// One after the other, once it is known how long they take.
    stages: Vec<Stage>,
    /// How many of them have been heard.
    heard: usize,
    gone: f32,
}

impl Swap {
    /// None if it can be done at once, or cannot be done at all.
    pub fn new(deed: Deed, stash: &Stash, catalogue: &Catalogue) -> Option<Self> {
        let mut after = stash.clone();
        deed.carry_out(&mut after, catalogue).ok()?;
        let inside = |stash: &Stash, gun| stash.magazine_in(gun, catalogue).map(|(id, _)| id);
        let changes = stash.things().filter_map(|(gun, _)| {
            let (before, now) = (inside(stash, gun), inside(&after, gun));
            (before != now).then_some(Change {
                gun,
                out: before.is_some(),
                back_in: now.is_some(),
            })
        });
        let mut changes: Vec<_> = changes.collect();
        // One that goes from a gun to another has to come out first.
        changes.sort_by_key(|change| change.back_in);
        (!changes.is_empty()).then_some(Self {
            deed,
            changes,
            stages: Vec::new(),
            heard: 0,
            gone: 0.0,
        })
    }

    /// Whether it still has to be told how long it takes.
    pub fn is_new(&self) -> bool {
        self.stages.is_empty()
    }

    /// The guns that are changed, as they are in the player's hands and in the same order.
    pub fn takes(&mut self, guns: &[Weapon]) {
        let mut ends = 0.0;
        for (change, gun) in self.changes.iter().zip(guns) {
            let [out, back_in] = gun.by_hand();
            let gun = change.gun;
            let stages = [
                (change.out, out, "magazine_out"),
                (change.back_in, back_in, "magazine_in"),
            ];
            for (_, steps, sound) in stages.into_iter().filter(|(is_done, ..)| *is_done) {
                ends += f32::from(steps) / STEP_RATE as f32;
                let heard = Heard { gun, sound };
                self.stages.push(Stage { heard, ends });
            }
        }
    }

    /// Go on. Returns what is to be done now that it is over.
    pub fn update(&mut self, delta: f32) -> Option<Deed> {
        self.gone += delta;
        let whole = self.stages.last()?.ends;
        (self.gone >= whole).then(|| self.deed.clone())
    }

    /// What is heard now, once: a magazine clicks at the end of its stage.
    pub fn heard(&mut self) -> Option<Heard> {
        let stage = self.stages.get(self.heard)?;
        // Just before the end, as nothing is left of this after it.
        (self.gone >= stage.ends - CLICKS).then(|| {
            self.heard += 1;
            stage.heard
        })
    }

    /// How long all of it takes.
    pub fn seconds(&self) -> f32 {
        self.stages.last().map_or(0.0, |stage| stage.ends)
    }

    /// How far it is, from 0 to 1.
    pub fn part(&self) -> f32 {
        if self.is_new() {
            return 0.0;
        }
        (self.gone / self.seconds()).min(1.0)
    }
}

/// How long before the end of its stage a magazine is heard, in seconds.
const CLICKS: f32 = 0.13;
