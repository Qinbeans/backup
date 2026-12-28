//! How far it is to one place from everywhere else.

use super::{ACROSS, Place, STRAIGHT};

/// One more than the longest way between two places beside each other.
const BUCKETS: usize = ACROSS as usize + 1;
pub const TOO_FAR: u32 = u32::MAX;

/// It is only worked out as far from the goal as somebody has asked.
#[derive(Clone, Debug)]
pub struct Field {
    pub goal: usize,
    /// For each place. Those further than `away` may still turn out to be nearer.
    far: Vec<u32>,
    /// The places that are next, by how far they are, and how many there are of them.
    buckets: [Vec<u32>; BUCKETS],
    left: usize,
    away: u32,
    /// When somebody last asked for it.
    pub asked: u64,
}

impl Field {
    /// To so many places from `goal`, in the room that an `old` one had.
    pub fn new(places: usize, goal: usize, old: Option<Self>) -> Self {
        let (mut far, mut buckets) =
            old.map_or_else(Default::default, |old| (old.far, old.buckets));
        far.clear();
        far.resize(places, TOO_FAR);
        far[goal] = 0;
        buckets.iter_mut().for_each(Vec::clear);
        buckets[0].push(goal as u32);
        Self {
            goal,
            far,
            buckets,
            left: 1,
            away: 0,
            asked: 0,
        }
    }

    /// How far the goal is from a place, by the shortest way. After that it is also known from
    /// all places that are nearer to it.
    pub fn from(&mut self, places: &[Place], at: usize) -> u32 {
        while self.left > 0 && self.far[at] >= self.away {
            self.go_on(places);
        }
        self.far[at]
    }

    /// The same for all that is reached.
    pub fn whole(mut self, places: &[Place]) -> Vec<u32> {
        while self.left > 0 {
            self.go_on(places);
        }
        self.far
    }

    /// What is known so far.
    pub fn known(&self, at: u32) -> Option<u32> {
        self.far.get(at as usize).copied()
    }

    /// The nearest places are taken first, and as ways are short and whole, a few lists by
    /// length do instead of sorting.
    fn go_on(&mut self, places: &[Place]) {
        let Self {
            far,
            buckets,
            left,
            away,
            ..
        } = self;
        let away_now = *away;
        let mut nearest = std::mem::take(&mut buckets[away_now as usize % BUCKETS]);
        *left -= nearest.len();
        for at in nearest.drain(..) {
            if far[at as usize] != away_now {
                continue;
            }
            for (i, beside) in places[at as usize].beside.into_iter().enumerate() {
                let long = away_now + if i < 4 { STRAIGHT } else { ACROSS };
                let Some(known) = far.get_mut(beside as usize) else {
                    continue;
                };
                if long < *known {
                    *known = long;
                    buckets[long as usize % BUCKETS].push(beside);
                    *left += 1;
                }
            }
        }
        // It keeps its room for the next time around.
        buckets[away_now as usize % BUCKETS] = nearest;
        *away += 1;
    }
}
