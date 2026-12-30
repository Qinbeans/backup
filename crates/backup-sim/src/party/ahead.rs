//! One's own player, ahead of what is known of the raid. Whoever plays far from where the raid is
//! runs does not wait for the answer: they let their own player do at once what the raid will let
//! them do, and put it right when they hear how it really went.

use std::collections::VecDeque;

use super::Member;
use crate::level::Level;
use crate::player::{InTheWay, Player};
use crate::protocol::{Change, Command, Event, Snapshot};
use crate::raid::{self, Leaves, Shots};

/// Whoever has heard nothing for so many steps does not remember any more of them.
const MOST: usize = crate::STEP_RATE as usize * 4;

#[derive(Clone, Debug, PartialEq)]
enum Deed {
    Command(Command),
    /// With its number, from 1.
    Change(u32, Box<Change>),
}

/// It only ever says what will happen to the player themselves: how they move, what their hands do
/// and that they fire. Whom that hits, and who hits them, is up to the raid.
#[derive(Clone, Debug)]
pub struct Ahead {
    who: u8,
    seed: u64,
    player: Player,
    /// What the raid has not answered yet, with the number of the step it belongs to.
    waiting: VecDeque<(u32, Deed)>,
    step: u32,
    /// How many changes there have been.
    changes: u32,
    /// What has left their hands in the last step, and all that is on its way.
    leaves: Vec<Leaves>,
    shots: Shots,
}

impl Ahead {
    /// Begin with the player of this number as they are in a view. The seed is that of the raid.
    /// None if there is nobody with this number.
    pub fn new(view: &Snapshot, who: u8, seed: u64) -> Option<Self> {
        Some(Self {
            who,
            seed,
            player: view.players.get(who)?.player,
            waiting: VecDeque::new(),
            step: 0,
            changes: 0,
            leaves: Vec::new(),
            shots: Shots::default(),
        })
    }

    /// The same, but it goes on after this step and with as many changes made before, for whoever
    /// gives commands the numbers of the raid's own steps.
    pub fn after(self, step: u32, changes: u32) -> Self {
        Self {
            step,
            changes,
            ..self
        }
    }

    /// As they are after all that they have done.
    pub fn player(&self) -> &Player {
        &self.player
    }

    /// How many steps they have made. The next command has the number after that.
    pub fn steps(&self) -> u32 {
        self.step
    }

    /// How many changes they have made. The last one has this number.
    pub fn changes(&self) -> u32 {
        self.changes
    }

    /// Do one step with this command, among all who are in the last view. Returns what happened to
    /// them in it.
    pub fn step(&mut self, level: &Level, view: &Snapshot, command: &Command) -> Vec<Event> {
        self.step += 1;
        self.wait(Deed::Command(*command));
        self.leaves.clear();
        self.act(level, view, command)
    }

    /// Let what they have fired and struck at meet what they see, once after each [`Self::step`]. Returns
    /// which walls and enemies that hits there. What it really does, and to whom else, the raid says.
    pub fn hits(&mut self, level: &Level, seen: &Snapshot) -> Vec<Event> {
        let leaves = std::mem::take(&mut self.leaves);
        self.shots.step((level, seen), self.who, self.step, leaves)
    }

    /// Let whoever was hit be seen to feel it, until `at`, the step of the raid that is seen, is as far.
    pub fn show_hits(&mut self, seen: &mut Snapshot, at: f64) {
        self.shots.show(seen, at);
    }

    /// Let what they have fired be where it is for them, and not where the raid last had it.
    pub fn show_shots(&self, seen: &mut Snapshot) {
        self.shots.show_flying(self.who, seen);
    }

    /// Do something with their things, before the next step. The raid has to do it at the same place.
    pub fn change(&mut self, change: &Change) -> bool {
        let is_done = self.player.change(change);
        if is_done {
            self.changes += 1;
            // It belongs to the step that comes.
            let deed = Deed::Change(self.changes, Box::new(change.clone()));
            self.waiting.push_back((self.step + 1, deed));
        }
        is_done
    }

    /// Hear from the raid how things are after it has done the first `done` steps of theirs, and do
    /// everything since then once more from there. Returns how far they were wrong, in metres.
    pub fn correct(&mut self, level: &Level, view: &Snapshot, done: u32) -> f32 {
        self.put_right(level, view, |step, _| step <= done)
    }

    /// The same where changes can arrive later than the step they were made for. The raid has done the
    /// first `changed` of those.
    pub fn correct_both(
        &mut self,
        level: &Level,
        view: &Snapshot,
        [done, changed]: [u32; 2],
    ) -> f32 {
        self.put_right(level, view, |step, change| match change {
            Some(number) => number <= changed,
            None => step <= done,
        })
    }

    fn put_right(
        &mut self,
        level: &Level,
        view: &Snapshot,
        is_done: impl Fn(u32, Option<u32>) -> bool,
    ) -> f32 {
        let Some(member) = view.players.get(self.who) else {
            return 0.0;
        };
        let before = self.player.position;
        self.player = member.player;
        self.waiting.retain(|(step, deed)| match deed {
            Deed::Command(_) => !is_done(*step, None),
            Deed::Change(number, _) => !is_done(*step, Some(*number)),
        });
        let waiting = std::mem::take(&mut self.waiting);
        for (_, deed) in &waiting {
            match deed {
                Deed::Command(command) => drop(self.act(level, view, command)),
                Deed::Change(_, change) => drop(self.player.change(change)),
            }
        }
        self.waiting = waiting;
        // All of that has left their hands before.
        self.leaves.clear();
        (self.player.position - before).length()
    }

    fn wait(&mut self, deed: Deed) {
        if self.waiting.len() >= MOST {
            self.waiting.pop_front();
        }
        self.waiting.push_back((self.step, deed));
    }

    fn act(&mut self, level: &Level, view: &Snapshot, command: &Command) -> Vec<Event> {
        let mut events = Vec::new();
        let is_out = |member: &Member| member.out.is_some();
        if self.player.health.is_dead() || view.players.get(self.who).is_none_or(is_out) {
            return events;
        }
        let others = InTheWay::enemies(&view.enemies).chain(view.players.beside(self.who));
        let acts = self.player.act(level, command, others, &mut events);
        if let Some((shot, pointed)) = acts.shot {
            let eye = self.player.eye();
            let (fired, volley) = raid::fire(self.seed, self.who, shot, eye, &pointed);
            events.push(fired);
            // What goes off is only seen once it is there for everybody.
            if shot.round.bursts.is_none() {
                self.leaves.push(Leaves::Shot(Box::new(volley)));
            }
        }
        if let Some(strike) = acts.strike {
            let eye = self.player.eye();
            self.leaves.push(Leaves::Strike(strike, eye, *command));
        }
        events
    }
}
