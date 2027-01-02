//! What is remembered of the hits on the range: the last few, and what each gun has done in all.

use std::collections::{BTreeMap, VecDeque};

use backup_sim::STEP_RATE;
use backup_sim::enemies::Enemy;
use backup_sim::health::{Limb, Side, Wound};
use backup_sim::utils::vec3::Vec3;

/// So many hits are remembered, and so many guns.
const HITS: usize = 4;
pub const GUNS: usize = 8;

/// What is left of the armour at one place, and what a new one takes, in damage.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Left {
    pub is: u16,
    pub was: u16,
}

/// What stands in the way of a hit there that flies `along`: what is worn, and the plate on that
/// side.
pub fn left(enemy: &Enemy, limb: Limb, along: Vec3) -> Left {
    let (now, new) = (&enemy.health, &enemy.kind().health);
    let region = limb.region() as usize;
    let mut left = Left {
        is: now.armour[region].holds,
        was: new.armour[region].holds,
    };
    if limb == Limb::Torso {
        let side = Side::hit(along, enemy.facing) as usize;
        left.is += now.plates[side].holds;
        left.was += new.plates[side].holds;
    }
    left
}

/// How long it took from the first hit until a target was down.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Down {
    pub hits: u32,
    /// With those that missed.
    pub shots: u32,
    pub steps: u64,
}

impl Down {
    pub fn seconds(self) -> f32 {
        self.steps as f32 / STEP_RATE as f32
    }
}

/// What one shot did, with all of its pellets.
#[derive(Clone, Debug, PartialEq)]
pub enum Note {
    Target {
        who: u8,
        name: String,
        /// In metres.
        away: f32,
        limb: Limb,
        damage: u32,
        stopped: u32,
        /// That was the end of the armour there.
        broke: bool,
        left: Left,
        down: Option<Down>,
    },
    /// So far to the right of the middle and above it, in metres.
    Board { away: f32, off: [f32; 2] },
}

/// What was done to a target since it stands.
#[derive(Clone, Copy, Debug)]
struct Run {
    step: u64,
    /// Shots before the first that hit it.
    before: u32,
    hits: u32,
}

/// What a gun has done with one kind of round.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tally {
    pub gun: String,
    pub shots: u32,
    pub hits: u32,
    pub damage: u32,
    pub downs: u32,
    /// Of those that are down, all together.
    pub shots_down: u32,
    pub steps_down: u64,
}

impl Tally {
    /// How many shots it takes until a target is down, and how many seconds.
    pub fn on_average(&self) -> Option<(f32, f32)> {
        let downs = self.downs as f32;
        let seconds = self.steps_down as f32 / STEP_RATE as f32;
        (self.downs > 0).then_some((self.shots_down as f32 / downs, seconds / downs))
    }
}

#[derive(Debug, Default)]
pub struct Notes {
    /// The newest first, each with its step.
    hits: VecDeque<(u64, Note)>,
    /// The gun in the hands is the last.
    guns: Vec<Tally>,
    runs: BTreeMap<u8, Run>,
    shots: u32,
}

impl Notes {
    /// Whatever is fired from now on is fired with this.
    pub fn takes(&mut self, gun: &str) {
        let known = self.guns.iter().position(|one| one.gun == gun);
        if known.is_some_and(|known| known + 1 == self.guns.len()) {
            return;
        }
        // Between two guns nothing is compared that both had a part in.
        self.runs.clear();
        // One that has done nothing is not worth a line.
        let tally = known.map(|known| self.guns.remove(known));
        self.guns.retain(|one| one.shots > 0);
        if self.guns.len() == GUNS {
            self.guns.remove(0);
        }
        self.guns.push(tally.unwrap_or_else(|| Tally {
            gun: gun.into(),
            ..Tally::default()
        }));
    }

    /// Those that have fired, the last first.
    pub fn guns(&self) -> impl Iterator<Item = &Tally> {
        self.guns.iter().rev().filter(|one| one.shots > 0)
    }

    pub fn hits(&self) -> impl Iterator<Item = &Note> {
        self.hits.iter().map(|(_, note)| note)
    }

    /// The targets stand again.
    pub fn begin_anew(&mut self) {
        self.runs.clear();
    }

    pub fn has_fired(&mut self) {
        self.shots += 1;
        if let Some(gun) = self.guns.last_mut() {
            gun.shots += 1;
        }
    }

    fn add(&mut self, step: u64, note: Note) {
        self.hits.push_front((step, note));
        self.hits.truncate(HITS);
    }

    pub fn is_hit(
        &mut self,
        (who, name): (u8, &str),
        step: u64,
        away: f32,
        wound: &Wound,
        left: Left,
    ) {
        let shots = self.shots;
        // Pellets of one shot do not all get there in the same step.
        let same = self.hits.front_mut().filter(|(before, note)| {
            let is_it =
                matches!(note, Note::Target { who: other, down: None, .. } if *other == who);
            is_it && step <= before + 1 && shots > 0
        });
        let is_same = same.is_some();
        let run = self.runs.entry(who).or_insert(Run {
            step,
            before: shots.saturating_sub(1),
            hits: 0,
        });
        run.hits += u32::from(!is_same);
        let down = wound.killed.then(|| Down {
            hits: run.hits,
            shots: shots.saturating_sub(run.before).max(run.hits),
            steps: step - run.step,
        });
        if let Some(gun) = self.guns.last_mut() {
            gun.hits += u32::from(!is_same);
            gun.damage += u32::from(wound.damage);
            if let Some(down) = down {
                gun.downs += 1;
                gun.shots_down += down.shots;
                gun.steps_down += down.steps;
            }
        }
        if wound.killed {
            self.runs.remove(&who);
        }
        if let Some((
            _,
            Note::Target {
                damage,
                stopped,
                broke,
                left: now,
                down: is_down,
                limb,
                ..
            },
        )) = same
        {
            // It is told of where the most of it went.
            if u32::from(wound.damage) > *damage {
                *limb = wound.limb;
            }
            *damage += u32::from(wound.damage);
            *stopped += u32::from(wound.stopped);
            *broke |= wound.broke;
            (*now, *is_down) = (left, down);
            return;
        }
        let note = Note::Target {
            who,
            name: name.into(),
            away,
            limb: wound.limb,
            damage: wound.damage.into(),
            stopped: wound.stopped.into(),
            broke: wound.broke,
            left,
            down,
        };
        self.add(step, note);
    }

    pub fn is_on_board(&mut self, step: u64, away: f32, off: [f32; 2]) {
        // Of a load of shot, one pellet is enough.
        let is_same =
            |(before, note): &(u64, Note)| matches!(note, Note::Board { .. }) && step <= before + 1;
        if self.hits.front().is_some_and(is_same) {
            return;
        }
        if let Some(gun) = self.guns.last_mut() {
            gun.hits += 1;
        }
        self.add(step, Note::Board { away, off });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wound(damage: u16, stopped: u16, killed: bool) -> Wound {
        Wound {
            limb: Limb::Torso,
            damage,
            stopped,
            broke: false,
            killed,
        }
    }

    #[test]
    fn shots_are_counted_from_the_first_hit_until_it_is_down() {
        let mut notes = Notes::default();
        notes.takes("G9");
        let none = Left::default();
        notes.has_fired();
        for (step, is_hit, killed) in [(10, true, false), (30, false, false), (52, true, true)] {
            notes.has_fired();
            if is_hit {
                notes.is_hit((3, "IV"), step, 15.0, &wound(30, 5, killed), none);
            }
        }
        let Some(Note::Target {
            down: Some(down), ..
        }) = notes.hits().next()
        else {
            panic!("{notes:?}");
        };
        assert_eq!((down.hits, down.shots, down.seconds()), (2, 3, 0.7));
        let gun = notes.guns().next().unwrap();
        assert_eq!((gun.shots, gun.hits, gun.damage, gun.downs), (4, 2, 60, 1));
        assert_eq!(gun.on_average(), Some((3.0, 0.7)));
    }

    #[test]
    fn the_pellets_of_a_shot_are_one_hit() {
        let mut notes = Notes::default();
        notes.takes("ADD");
        notes.has_fired();
        for step in [7, 7, 8] {
            notes.is_hit(
                (0, "IIA"),
                step,
                9.0,
                &wound(12, 3, step == 8),
                Left::default(),
            );
        }
        assert_eq!(notes.hits().count(), 1);
        let Some(Note::Target {
            damage,
            stopped,
            down,
            ..
        }) = notes.hits().next()
        else {
            panic!("{notes:?}");
        };
        assert_eq!((*damage, *stopped), (36, 9));
        assert_eq!(down.map(|down| (down.hits, down.shots)), Some((1, 1)));
    }

    #[test]
    fn each_gun_has_a_line_once_it_has_fired() {
        let mut notes = Notes::default();
        for gun in ["one", "two", "one", "three"] {
            notes.takes(gun);
            if gun != "two" {
                notes.has_fired();
            }
        }
        let guns: Vec<_> = notes.guns().map(|one| (&*one.gun, one.shots)).collect();
        assert_eq!(guns, [("three", 1), ("one", 2)]);
        for i in 0..20 {
            notes.takes(&i.to_string());
            notes.has_fired();
        }
        assert_eq!(notes.guns().count(), GUNS);
    }
}
