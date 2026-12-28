//! How far it is to one place from everywhere else.

use super::{ACROSS, Place, STRAIGHT};

/// One more than the longest way between two places beside each other.
const BUCKETS: usize = ACROSS as usize + 1;
pub const TOO_FAR: u32 = u32::MAX;

#[derive(Clone, Debug)]
pub struct Field {
    pub goal: usize,
    /// For each place.
    pub far: Vec<u32>,
    /// When somebody last asked for it.
    pub asked: u64,
}

impl Field {
    /// To all of `places` from `goal`, by the shortest ways. The nearest are taken first, and
    /// as ways are short and whole, a few lists by length do instead of sorting.
    pub fn new(places: &[Place], goal: usize, mut far: Vec<u32>) -> Self {
        far.clear();
        far.resize(places.len(), TOO_FAR);
        far[goal] = 0;
        let mut buckets: [Vec<u32>; BUCKETS] = Default::default();
        buckets[0].push(goal as u32);
        let (mut left, mut away) = (1, 0u32);
        while left > 0 {
            let mut nearest = std::mem::take(&mut buckets[away as usize % BUCKETS]);
            left -= nearest.len();
            for at in nearest.drain(..) {
                if far[at as usize] != away {
                    continue;
                }
                for (i, beside) in places[at as usize].beside.into_iter().enumerate() {
                    let long = away + if i < 4 { STRAIGHT } else { ACROSS };
                    let Some(known) = far.get_mut(beside as usize) else {
                        continue;
                    };
                    if long < *known {
                        *known = long;
                        buckets[long as usize % BUCKETS].push(beside);
                        left += 1;
                    }
                }
            }
            // It keeps its room for the next time around.
            buckets[away as usize % BUCKETS] = nearest;
            away += 1;
        }
        Self {
            goal,
            far,
            asked: 0,
        }
    }
}
