//! How far it is to one place from everywhere else.

use super::ACROSS;
use super::net::Net;

/// One more than the longest way between two places beside each other.
const BUCKETS: usize = ACROSS as usize + 1;
pub const TOO_FAR: u32 = u32::MAX;

/// It is only worked out as far from the goal as somebody has asked.
#[derive(Clone, Debug)]
pub struct Field {
    pub goal: usize,
    /// For each place. Those further than `away` may still turn out to be nearer.
    far: Pages,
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
        far.clear(places);
        far.set(goal, 0);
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
    pub fn from(&mut self, net: &Net, at: usize) -> u32 {
        while self.left > 0 && self.far.get(at) >= self.away {
            self.go_on(net);
        }
        self.far.get(at)
    }

    /// What is known so far.
    pub fn known(&self, at: u32) -> u32 {
        self.far.get(at as usize)
    }

    /// The nearest places are taken first, and as ways are short and whole, a few lists by
    /// length do instead of sorting.
    fn go_on(&mut self, net: &Net) {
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
            if far.get(at as usize) != away_now {
                continue;
            }
            for (beside, long) in net.beside(at as usize) {
                let long = away_now + long;
                if long < far.get(beside as usize) {
                    far.set(beside as usize, long);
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

const PAGE: usize = 256;
const NO_PAGE: u32 = u32::MAX;

/// A number for each place, of which only those take room that are near one that was set. In a large
/// level there are millions of places, and most ways are short.
#[derive(Clone, Debug, Default)]
struct Pages {
    /// Which page has the numbers of so many places in a row.
    which: Vec<u32>,
    pages: Vec<[u32; PAGE]>,
    used: usize,
}

impl Pages {
    fn clear(&mut self, places: usize) {
        self.which.clear();
        self.which.resize(places.div_ceil(PAGE), NO_PAGE);
        self.used = 0;
    }

    fn get(&self, at: usize) -> u32 {
        match self.which[at / PAGE] {
            NO_PAGE => TOO_FAR,
            page => self.pages[page as usize][at % PAGE],
        }
    }

    fn set(&mut self, at: usize, far: u32) {
        let mut page = self.which[at / PAGE] as usize;
        if page == NO_PAGE as usize {
            page = self.used;
            self.used += 1;
            self.which[at / PAGE] = page as u32;
            match self.pages.get_mut(page) {
                Some(old) => *old = [TOO_FAR; PAGE],
                None => self.pages.push([TOO_FAR; PAGE]),
            }
        }
        self.pages[page][at % PAGE] = far;
    }
}
