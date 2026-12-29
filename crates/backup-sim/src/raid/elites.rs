//! The best of the raiders: so many of them at once at most, and in a level whose waves are only over
//! after kills they come by the time that has passed.

use super::Raid;
use crate::STEP_RATE;
use crate::enemies::{Kind, Role};
use crate::protocol::MOST_ENEMIES;

/// After one of them has died nobody else of them comes for so many steps.
const BREATH: u16 = (STEP_RATE * 20) as u16;
/// Whether it is time for one of them is looked at every so many steps.
const LOOKS: u64 = 30;

#[derive(Clone, Debug, PartialEq)]
pub struct Elites {
    /// So many are there at once at most, also of those in the waves. The others wait.
    pub most: usize,
    /// Who comes after how many steps from the beginning, whatever wave it is.
    pub who: Vec<(Kind, u64)>,
    /// The number of the first of these.
    first: usize,
}

impl Default for Elites {
    fn default() -> Self {
        Self::new(usize::MAX, Vec::new())
    }
}

impl Elites {
    pub fn new(most: usize, who: Vec<(Kind, u64)>) -> Self {
        let first = 0;
        Self { most, who, first }
    }

    /// Whether an enemy with this number is one of those who come by time.
    pub(super) fn has(&self, number: usize) -> bool {
        (self.first..self.first + self.who.len()).contains(&number)
    }
}

fn is_elite(kind: &Kind) -> bool {
    kind.stalks.is_some_and(|stalks| stalks.role == Role::Elite)
}

impl Raid {
    /// With a rule for the elite. Only once everybody else is known.
    ///
    /// # Panics
    /// If there are too many.
    pub fn with_elites(mut self, mut elites: Elites) -> Self {
        self.know_ways(elites.who.iter().map(|(kind, _)| kind.body));
        elites.first = self.in_waves() + super::MOST_OF_FLOOD + self.roamers.who.len();
        assert!(
            elites.first + elites.who.len() <= MOST_ENEMIES,
            "too many enemies"
        );
        self.elites = elites;
        self
    }

    /// Whether somebody of this kind has to wait, as there are enough of the elite.
    pub(super) fn waits(&self, kind: &Kind) -> bool {
        let there = || {
            let all = self.state.enemies.iter().flatten();
            let all = all.filter(|one| !one.is_dead() || one.since < BREATH);
            all.filter(|one| is_elite(one.kind())).count()
        };
        is_elite(kind) && there() >= self.elites.most
    }

    /// The next one comes whose time it is.
    pub(super) fn send_elites(&mut self) {
        let step = self.state.step;
        if step % LOOKS != 0 {
            return;
        }
        let first = self.elites.first;
        let mut all = (first..).zip(&self.elites.who);
        let is_due =
            |(i, (_, at)): &(usize, &(Kind, u64))| *at <= step && self.state.enemies[*i].is_none();
        let Some((i, kind)) = all.find(is_due).map(|(i, (kind, _))| (i, *kind)) else {
            return;
        };
        if self.waits(&kind) {
            return;
        }
        let whom = self.whom_for(i);
        let one = self.somewhere(kind, i, &whom);
        let goal = whom.first().map(|(_, at)| *at);
        self.put(i, one.zip(goal).map(|(one, goal)| one.sent_to(goal)));
    }
}
