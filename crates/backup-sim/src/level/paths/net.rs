//! All places where a kind of body can stand, and which are beside each other.

use std::ops::Range;
use std::thread;

use super::grounds::Grounds;
use super::{ACROSS, STRAIGHT};
use crate::level::BLOCK_SIZE;
use crate::utils::vec3::Vec3;

/// Along x and z, those straight ahead first.
const BESIDE: [(i32, i32); 8] = [
    (1, 0),
    (-1, 0),
    (0, 1),
    (0, -1),
    (1, 1),
    (1, -1),
    (-1, 1),
    (-1, -1),
];
/// There is no place there.
const NONE: u8 = u8::MAX;
/// A level with more corners than this is worked out in so many parts at a time.
const LARGE: i32 = 1 << 18;
const PARTS: i32 = 8;

/// Somewhere to stand: a corner, and how many blocks it is up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub x: i16,
    pub y: i16,
    pub z: i16,
}

impl Place {
    pub fn at(self) -> Vec3 {
        Vec3::new(self.x.into(), self.y.into(), self.z.into()) * BLOCK_SIZE
    }
}

#[derive(Clone, Debug)]
pub struct Net {
    wide: i32,
    long: i32,
    /// Row by row and from the lowest up, and for each corner which is its first.
    pub places: Vec<Place>,
    first: Vec<u32>,
    /// The places one gets to from each, by [`BESIDE`]: which of those at that corner it is.
    beside: Vec<[u8; 8]>,
}

impl Net {
    pub fn new(grounds: &Grounds, [wide, long]: [i32; 2]) -> Self {
        let rows = |rows: Range<i32>| {
            let (mut counts, mut places) = (Vec::new(), Vec::new());
            for (z, x) in rows.flat_map(|z| (0..wide).map(move |x| (z, x))) {
                let before = places.len();
                places.extend(grounds.places((x, z)));
                counts.push((places.len() - before) as u32);
            }
            (counts, places)
        };
        let mut net = Self {
            wide,
            long,
            places: Vec::new(),
            first: vec![0],
            beside: Vec::new(),
        };
        for (counts, places) in in_parts(wide, long, rows) {
            for count in counts {
                let last = net.first[net.first.len() - 1];
                net.first.push(last + count);
            }
            net.places.extend(places);
        }
        net.join(grounds);
        net
    }

    /// How many corners there are.
    pub fn is_large(&self) -> bool {
        self.wide * self.long > LARGE
    }

    /// Those at a corner, by their numbers.
    pub fn at_corner(&self, x: i32, z: i32) -> Range<usize> {
        if !(0..self.wide).contains(&x) || !(0..self.long).contains(&z) {
            return 0..0;
        }
        let corner = (z * self.wide + x) as usize;
        self.first[corner] as usize..self.first[corner + 1] as usize
    }

    /// The places one gets to from here, and how far each is.
    pub fn beside(&self, from: usize) -> impl Iterator<Item = (u32, u32)> + '_ {
        let place = self.places[from];
        let corner = i32::from(place.z) * self.wide + i32::from(place.x);
        let ways = (0..).zip(self.beside[from]);
        ways.filter(|(_, which)| *which != NONE)
            .map(move |(way, which)| {
                let (x, z): (i32, i32) = BESIDE[way];
                let there = (corner + z * self.wide + x) as usize;
                let long = if way < 4 { STRAIGHT } else { ACROSS };
                (self.first[there] + u32::from(which), long)
            })
    }

    /// Find out for every place where one gets to from there.
    fn join(&mut self, grounds: &Grounds) {
        let net = &*self;
        let of_rows = |rows: Range<i32>| {
            let corner = |z: i32| net.first[(z * net.wide) as usize] as usize;
            corner(rows.start)..corner(rows.end)
        };
        let straight = in_parts(net.wide, net.long, |rows| {
            let all = of_rows(rows).map(|i| net.straight(grounds, i));
            all.collect::<Vec<[u8; 4]>>()
        });
        let straight = straight.concat();
        let beside = in_parts(net.wide, net.long, |rows| {
            let all = of_rows(rows).map(|i| net.with_across(&straight, i));
            all.collect::<Vec<[u8; 8]>>()
        });
        self.beside = beside.concat();
    }

    fn straight(&self, grounds: &Grounds, i: usize) -> [u8; 4] {
        let from = self.places[i];
        std::array::from_fn(|way| {
            let (x, z) = BESIDE[way];
            let (x, z) = (i32::from(from.x) + x, i32::from(from.z) + z);
            let mut there = (0..).zip(self.at_corner(x, z));
            let joined = there.find(|&(_, to)| {
                let to = &self.places[to];
                let high = i32::from(from.y.max(to.y));
                // Whoever goes up has to have room above them before that, and back.
                (from.y - to.y).abs() <= 1
                    && grounds.is_free((from.x.into(), from.z.into()), high)
                    && grounds.is_free((x, z), high)
            });
            joined.map_or(NONE, |(which, _)| which)
        })
    }

    /// Going across, it must not cut a corner either.
    fn with_across(&self, straight: &[[u8; 4]], i: usize) -> [u8; 8] {
        let from = self.places[i];
        let after = |at: Option<usize>, way: usize| {
            let at = at?;
            let which = straight[at][way];
            let (x, z) = BESIDE[way];
            let place = self.places[at];
            let there = self.at_corner(i32::from(place.x) + x, i32::from(place.z) + z);
            (which != NONE).then(|| there.start + usize::from(which))
        };
        std::array::from_fn(|way| {
            if way < 4 {
                return straight[i][way];
            }
            let (x, z) = BESIDE[way];
            let (along, aside) = (usize::from(x < 0), 2 + usize::from(z < 0));
            let to = after(after(Some(i), along), aside);
            let other = after(after(Some(i), aside), along);
            let to = to.filter(|to| Some(*to) == other && (self.places[*to].y - from.y).abs() <= 1);
            let first = self.at_corner(i32::from(from.x) + x, i32::from(from.z) + z);
            to.map_or(NONE, |to| (to - first.start) as u8)
        })
    }

    /// One of those from which one gets to the most others.
    pub fn in_the_largest(&self) -> Option<usize> {
        let mut seen = vec![false; self.places.len()];
        let mut best = (0, None);
        for start in 0..self.places.len() {
            if seen[start] {
                continue;
            }
            let count = self.reach(start, &mut seen);
            if count > best.0 {
                best = (count, Some(start));
            }
        }
        best.1
    }

    /// Mark all that one gets to from a place. Returns how many of them were not yet.
    fn reach(&self, start: usize, seen: &mut [bool]) -> usize {
        seen[start] = true;
        let (mut count, mut open) = (0, vec![start as u32]);
        while let Some(place) = open.pop() {
            count += 1;
            for (to, _) in self.beside(place as usize) {
                if !seen[to as usize] {
                    seen[to as usize] = true;
                    open.push(to);
                }
            }
        }
        count
    }

    pub fn keep_what_is_reached_from(&mut self, start: usize) {
        let mut is_kept = vec![false; self.places.len()];
        self.reach(start, &mut is_kept);
        // How many are left out before each of those at the same corner.
        let mut before = vec![0u8; self.places.len()];
        let mut first = vec![0];
        let mut count = 0;
        for corner in self.first.windows(2) {
            let mut out = 0;
            for i in corner[0] as usize..corner[1] as usize {
                before[i] = out;
                out += u8::from(!is_kept[i]);
                count += u32::from(is_kept[i]);
            }
            first.push(count);
        }
        let mut beside = Vec::with_capacity(count as usize);
        for i in (0..self.places.len()).filter(|i| is_kept[*i]) {
            let place = self.places[i];
            let corner = i32::from(place.z) * self.wide + i32::from(place.x);
            let mut ways = self.beside[i];
            for (which, (x, z)) in ways.iter_mut().zip(BESIDE) {
                if *which != NONE {
                    let there = (corner + z * self.wide + x) as usize;
                    *which -= before[self.first[there] as usize + usize::from(*which)];
                }
            }
            beside.push(ways);
        }
        let mut kept = is_kept.iter();
        self.places
            .retain(|_| kept.next().is_some_and(|kept| *kept));
        (self.first, self.beside) = (first, beside);
    }
}

/// Work on all rows, those of a large level in several parts at a time. They come back in order,
/// so it does not matter how fast each of them was.
fn in_parts<T: Send>(wide: i32, long: i32, work: impl Fn(Range<i32>) -> T + Sync) -> Vec<T> {
    if wide * long <= LARGE {
        return vec![work(0..long)];
    }
    let work = &work;
    thread::scope(|scope| {
        let part = |i: i32| i * long / PARTS..(i + 1) * long / PARTS;
        let working: Vec<_> = (0..PARTS)
            .map(|i| scope.spawn(move || work(part(i))))
            .collect();
        let done = working.into_iter().map(|one| one.join());
        // A panic there is one here too.
        done.map(|part| part.unwrap_or_else(|why| std::panic::resume_unwind(why)))
            .collect()
    })
}
