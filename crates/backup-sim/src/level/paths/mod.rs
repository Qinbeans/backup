//! Finding the way around what stands in a level, up and down its steps, for one kind of body.
//!
//! It goes from corner to corner of the blocks: a body narrower than two of them that stands
//! on a corner is only in the four around it. Where floors are above each other, a corner has
//! a place to stand on each.

mod field;

use field::{Field, TOO_FAR};

use super::collision::Body;
use super::{BLOCK_SIZE, Cell, Level};
use crate::utils::rng::Rng;
use crate::utils::vec3::Vec3;

/// From one corner to the next, and across a block. As near to the square root of two as it
/// has to be, and whole, so that no two machines disagree.
const STRAIGHT: u32 = 5;
const ACROSS: u32 = 7;
/// How far apart the places are at which a straight way is tried, in metres.
const TRIED: f32 = 0.1;
/// Whoever goes past something leaves so much room beside it, in metres, as between two places
/// that are tried an edge could be grazed.
const BESIDE_IT: f32 = 0.05;
/// How far ahead a straight way is looked for, in corners, and to the goal in metres.
const AHEAD: [usize; 7] = [24, 16, 10, 6, 3, 2, 1];
const IN_REACH: f32 = 12.0;
/// How far around somebody a place is looked for, in corners.
const AROUND: i32 = 12;
/// So many corners near somebody are tried until there is a place at one.
const TRIES: usize = 24;
/// The ways to so many places are remembered, for all who go there. Whoever looks around goes
/// somewhere of their own, and there can be many of them.
const FIELDS: usize = 64;
/// From so many metres away on, one does not go exactly to where somebody is, but to the nearest
/// corner of squares this wide. So whoever walks about does not change every way across a
/// large level with each step.
const ROUGHLY: [(f32, f32); 2] = [(64.0, 4.0), (32.0, 2.0)];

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
const NONE: u32 = u32::MAX;

/// Somewhere to stand: a corner, and how many blocks it is up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Place {
    x: i16,
    y: i16,
    z: i16,
    /// The places one gets to from here, by [`BESIDE`].
    beside: [u32; 8],
}

impl Place {
    fn at(&self) -> Vec3 {
        Vec3::new(self.x.into(), self.y.into(), self.z.into()) * BLOCK_SIZE
    }
}

/// Where a kind of body can stand, and how it gets from there to somewhere else.
#[derive(Clone, Debug)]
pub struct Paths {
    body: Body,
    wide: i32,
    long: i32,
    /// Those that can be reached from where the player starts, row by row and from the lowest
    /// up, and for each corner which is its first.
    places: Vec<Place>,
    first: Vec<u32>,
    fields: Vec<Field>,
    asked: u64,
}

impl Paths {
    /// # Panics
    /// If the body is as wide as two blocks, and would not fit between the corners.
    pub fn new(level: &Level, body: Body) -> Self {
        assert!(body.half_width < BLOCK_SIZE, "too wide to find its way");
        let [wide, _, long] = level.size().map(|n| n + 1);
        let mut paths = Self {
            body,
            wide,
            long,
            places: Vec::new(),
            first: Vec::new(),
            fields: Vec::new(),
            asked: 0,
        };
        let grounds = Grounds::new(level, body);
        for z in 0..long {
            for x in 0..wide {
                paths.first.push(paths.places.len() as u32);
                paths.places.extend(grounds.places((x, z)));
            }
        }
        paths.first.push(paths.places.len() as u32);
        paths.join(&grounds);
        // Whoever is too large for where the player starts may be next to it in some corner that
        // they do not get out of. They belong where there is the most room.
        let start = match body.is_stuck(level, level.spawn) {
            true => paths.in_the_largest(),
            false => paths.nearest(level, level.spawn),
        };
        if let Some(start) = start {
            paths.keep_what_is_reached_from(start);
        }
        paths
    }

    /// Those at a corner, by their numbers.
    fn at_corner(&self, x: i32, z: i32) -> std::ops::Range<usize> {
        if !(0..self.wide).contains(&x) || !(0..self.long).contains(&z) {
            return 0..0;
        }
        let corner = (z * self.wide + x) as usize;
        self.first[corner] as usize..self.first[corner + 1] as usize
    }

    /// Find out for every place where one gets to from there.
    fn join(&mut self, grounds: &Grounds) {
        for i in 0..self.places.len() {
            let from = self.places[i];
            for (way, (x, z)) in BESIDE.into_iter().take(4).enumerate() {
                let (x, z) = (i32::from(from.x) + x, i32::from(from.z) + z);
                let mut there = self.at_corner(x, z);
                let joined = there.find(|&to| {
                    let to = &self.places[to];
                    let high = i32::from(from.y.max(to.y));
                    // Whoever goes up has to have room above them before that, and back.
                    (from.y - to.y).abs() <= 1
                        && grounds.is_free((from.x.into(), from.z.into()), high)
                        && grounds.is_free((x, z), high)
                });
                self.places[i].beside[way] = joined.map_or(NONE, |to| to as u32);
            }
        }
        let after = |places: &[Place], at: u32, way: usize| {
            let place = places.get(at as usize);
            place.map_or(NONE, |place| place.beside[way])
        };
        for i in 0..self.places.len() {
            for (way, across) in BESIDE.into_iter().enumerate().skip(4) {
                // Going across, it must not cut a corner either.
                let along = usize::from(across.0 < 0);
                let aside = 2 + usize::from(across.1 < 0);
                let beside = self.places[i].beside;
                let to = after(&self.places, beside[along], aside);
                let other = after(&self.places, beside[aside], along);
                if to == other
                    && let Some(there) = self.places.get(to as usize)
                    && (there.y - self.places[i].y).abs() <= 1
                {
                    self.places[i].beside[way] = to;
                }
            }
        }
    }

    /// One of those from which one gets to the most others.
    fn in_the_largest(&self) -> Option<usize> {
        let mut seen = vec![false; self.places.len()];
        let mut best = (0, None);
        for start in 0..self.places.len() {
            if seen[start] {
                continue;
            }
            seen[start] = true;
            let (mut count, mut open) = (0, vec![start]);
            while let Some(place) = open.pop() {
                count += 1;
                for to in self.places[place].beside {
                    if let Some(is_seen) = seen.get_mut(to as usize)
                        && !*is_seen
                    {
                        *is_seen = true;
                        open.push(to as usize);
                    }
                }
            }
            if count > best.0 {
                best = (count, Some(start));
            }
        }
        best.1
    }

    fn keep_what_is_reached_from(&mut self, start: usize) {
        let field = Field::new(self.places.len(), start, None);
        let mut number = 0;
        let new: Vec<u32> = field
            .whole(&self.places)
            .iter()
            .map(|far| {
                let reached = *far != TOO_FAR;
                number += u32::from(reached);
                if reached { number - 1 } else { NONE }
            })
            .collect();
        // The first that is kept of a corner, or of whatever comes after it.
        let mut next = number;
        let mut firsts = vec![number; new.len() + 1];
        for (first, new) in firsts.iter_mut().zip(&new).rev() {
            next = if *new == NONE { next } else { *new };
            *first = next;
        }
        for first in &mut self.first {
            *first = firsts[*first as usize];
        }
        let mut old = new.iter();
        self.places
            .retain(|_| old.next().is_some_and(|new| *new != NONE));
        for beside in self.places.iter_mut().flat_map(|place| &mut place.beside) {
            *beside = new.get(*beside as usize).copied().unwrap_or(NONE);
        }
    }

    /// Every place to stand at that can be reached.
    pub fn places(&self) -> impl Iterator<Item = Vec3> + '_ {
        self.places.iter().map(Place::at)
    }

    /// The nearest place to stand at, if there is one that near.
    pub fn stands(&self, at: Vec3, near: f32) -> Option<Vec3> {
        let away = |place: &Vec3| (*place - at).length();
        let [x, z] = [at.x, at.z].map(|n| (n / BLOCK_SIZE).round() as i32);
        let far = (near / BLOCK_SIZE) as i32 + 1;
        // Row by row, as they are listed.
        let corners = (z - far..=z + far).flat_map(|z| (x - far..=x + far).map(move |x| (x, z)));
        let all = corners.flat_map(|(x, z)| &self.places[self.at_corner(x, z)]);
        let all = all.map(Place::at).filter(|place| away(place) <= near);
        all.min_by(|a, b| away(a).total_cmp(&away(b)))
    }

    /// Any place to stand at.
    pub fn anywhere(&self, rng: &mut Rng) -> Option<Vec3> {
        let any = rng.below(self.places.len() as u32) as usize;
        self.places.get(any).map(Place::at)
    }

    /// Any place at most so many metres to each side of somebody.
    pub fn anywhere_near(&self, near: Vec3, far: f32, rng: &mut Rng) -> Option<Vec3> {
        let far = (far / BLOCK_SIZE) as i32;
        let middle = [near.x, near.z].map(|n| (n / BLOCK_SIZE).round() as i32);
        (0..TRIES).find_map(|_| {
            let [x, z] = middle.map(|n| n - far + rng.below(far as u32 * 2 + 1) as i32);
            self.places.get(self.at_corner(x, z)).and_then(|all| {
                let any = rng.below(all.len().max(1) as u32) as usize;
                all.get(any).map(Place::at)
            })
        })
    }

    /// Whether one can walk straight there.
    pub fn is_clear(&self, level: &Level, from: Vec3, to: Vec3) -> bool {
        fits_along(self.body, level, from, to)
    }

    /// The same, and nothing is grazed on the way.
    fn is_wide(&self, level: &Level, from: Vec3, to: Vec3) -> bool {
        let half_width = self.body.half_width + BESIDE_IT;
        let body = Body {
            half_width,
            ..self.body
        };
        fits_along(body, level, from, to)
    }

    /// The same, and nothing goes up or down on the way.
    pub fn is_flat(&self, level: &Level, from: Vec3, to: Vec3) -> bool {
        let tries = ((to - from).length() / TRIED).ceil().max(1.0);
        from.y == to.y
            && (0..=tries as u32).all(|i| {
                let at = from.lerp(to, i as f32 / tries);
                !self.body.is_stuck(level, at) && self.body.is_held(level, at)
            })
    }

    /// The nearest place, and one with a clear way to it if there is any close by. For whoever
    /// is up on something, that is below them.
    fn nearest(&self, level: &Level, at: Vec3) -> Option<usize> {
        let [x, z] = [at.x, at.z].map(|n| (n / BLOCK_SIZE).round() as i32);
        let mut near: Vec<(f32, usize)> = Vec::new();
        for around in 0..=AROUND {
            for (dx, dz) in ring(around) {
                for i in self.at_corner(x + dx, z + dz) {
                    let mut to = self.places[i].at() - at;
                    // Another floor is further off than it looks, most of all one above.
                    to.y *= if to.y > BLOCK_SIZE { 6.0 } else { 1.5 };
                    near.push((to.length(), i));
                }
            }
            if around >= 1 && !near.is_empty() {
                break;
            }
        }
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut close = near.iter().take(4);
        let reached = close.find(|(_, i)| self.is_clear(level, at, self.places[*i].at()));
        reached.or(near.first()).map(|(_, i)| *i)
    }

    /// The ways to a place, which are only looked for if nobody went there lately.
    fn field(&mut self, goal: usize) -> &mut Field {
        self.asked += 1;
        let known = self.fields.iter().position(|field| field.goal == goal);
        let i = known.unwrap_or_else(|| {
            let mut old = None;
            if self.fields.len() >= FIELDS {
                let oldest = (0..FIELDS).min_by_key(|i| self.fields[*i].asked);
                old = Some(self.fields.swap_remove(oldest.unwrap_or(0)));
            }
            self.fields.push(Field::new(self.places.len(), goal, old));
            self.fields.len() - 1
        });
        self.fields[i].asked = self.asked;
        &mut self.fields[i]
    }

    /// A place near somebody who is far away, which stays the same while they walk about.
    fn roughly(&self, level: &Level, from: Vec3, to: Vec3) -> Option<usize> {
        let away = (to - from).length();
        let (_, wide) = ROUGHLY.into_iter().find(|(far, _)| away > *far)?;
        let [x, z] = [to.x, to.z].map(|n| (n / wide).round() * wide);
        self.nearest(level, Vec3::new(x, to.y, z))
    }

    /// How far it is to walk from one place to another, in metres.
    pub fn far(&mut self, level: &Level, from: Vec3, to: Vec3) -> Option<f32> {
        let (from, to) = (self.nearest(level, from)?, self.nearest(level, to)?);
        self.field(to);
        let field = self.fields.iter_mut().find(|field| field.goal == to)?;
        let far = field.from(&self.places, from);
        (far != TOO_FAR).then(|| far as f32 * (BLOCK_SIZE / STRAIGHT as f32))
    }

    /// Where to walk to in a straight line, to end up at `to`, or as near to it as one can get
    /// on foot. None if one is there, or if there is no way.
    pub fn next(&mut self, level: &Level, from: Vec3, to: Vec3) -> Option<Vec3> {
        if (to - from).length() < IN_REACH && self.is_wide(level, from, to) {
            return Some(to);
        }
        let start = self.nearest(level, from)?;
        let goal = self.roughly(level, from, to);
        let goal = goal.or_else(|| self.nearest(level, to))?;
        self.field(goal);
        let field = self.fields.iter_mut().find(|field| field.goal == goal)?;
        if field.from(&self.places, start) == TOO_FAR {
            return None;
        }
        // Not from corner to corner, but as far ahead as one can go straight.
        let mut way = [start; AHEAD[0] + 1];
        for i in 1..way.len() {
            let beside = self.places[way[i - 1]].beside.into_iter();
            let beside = beside.filter_map(|to| Some((field.known(to)?, to)));
            let here = field.known(way[i - 1] as u32);
            let nearer = beside.min().filter(|(far, _)| Some(*far) < here);
            way[i] = nearer.map_or(way[i - 1], |(_, to)| to as usize);
        }
        let place = |i: usize| self.places[way[i]].at();
        let away = |at: Vec3| Vec3::new(at.x - from.x, 0.0, at.z - from.z).length();
        let straight = AHEAD.into_iter().map(place);
        let next = straight
            .filter(|at| away(*at) > 0.05)
            .find(|at| self.is_wide(level, from, *at));
        // Where there is just enough room, one goes from corner to corner.
        let is_apart = |at: &Vec3| away(*at) > 0.05;
        let beside = || Some(place(1)).filter(|at| is_apart(at) && self.is_clear(level, from, *at));
        let one_by_one = || [0, 1].map(place).into_iter().find(is_apart);
        next.or_else(beside).or_else(one_by_one)
    }
}

fn fits_along(body: Body, level: &Level, from: Vec3, to: Vec3) -> bool {
    let way = Vec3::new(to.x - from.x, 0.0, to.z - from.z);
    let tries = (way.length() / TRIED).ceil().max(1.0);
    let step = way * (1.0 / tries);
    let mut at = from;
    for _ in 0..tries as u32 {
        let mut next = at + step;
        if body.is_stuck(level, next) {
            // Perhaps it is a step up, with room above it.
            let up = ((at.y / BLOCK_SIZE).floor() + 1.0) * BLOCK_SIZE;
            next.y = up;
            let above = Vec3::new(at.x, up, at.z);
            if body.is_stuck(level, next) || body.is_stuck(level, above) {
                return false;
            }
        }
        let Some(ground) = body.ground(level, next) else {
            return false;
        };
        at = ground;
    }
    // Not above or below it.
    (at.y - to.y).abs() < BLOCK_SIZE
}

/// The corners at most so far from the middle that are not nearer than that.
fn ring(around: i32) -> impl Iterator<Item = (i32, i32)> {
    let all = (-around..=around).flat_map(move |z| (-around..=around).map(move |x| (x, z)));
    all.filter(move |(x, z)| x.abs().max(z.abs()) == around)
}

/// Which corners have room for a body, by height.
struct Grounds<'a> {
    level: &'a Level,
    /// Which blocks are solid, a bit for each, column by column from the bottom up.
    solid: Vec<u64>,
    /// How many numbers a column takes.
    words: usize,
    /// Blocks that it needs above its feet.
    high: i32,
    /// How much room it needs beside its middle, in metres.
    wide: f32,
}

impl<'a> Grounds<'a> {
    fn new(level: &'a Level, body: Body) -> Self {
        let high = (body.height / BLOCK_SIZE).floor() as i32 + 1;
        let wide = body.half_width + BESIDE_IT;
        let [sx, sy, sz] = level.size();
        let words = (sy as usize).div_ceil(64);
        let mut solid = vec![0; (sx * sz) as usize * words];
        for ([x, y, z], block) in level.blocks() {
            if block.is_solid() {
                let column = (z * sx + x) as usize * words;
                solid[column + y as usize / 64] |= 1 << (y % 64);
            }
        }
        Self {
            level,
            solid,
            words,
            high,
            wide,
        }
    }

    fn is_block(&self, [x, y, z]: Cell) -> bool {
        let [sx, sy, sz] = self.level.size();
        if !(0..sx).contains(&x) || !(0..sy).contains(&y) || !(0..sz).contains(&z) {
            return self.level.block([x, y, z]).is_solid();
        }
        let column = (z * sx + x) as usize * self.words;
        self.solid[column + y as usize / 64] >> (y % 64) & 1 == 1
    }

    /// Whether any of the four blocks around a corner is solid, or a tree is too near.
    fn is_solid(&self, (x, z): (i32, i32), y: i32) -> bool {
        let around = [(x - 1, z - 1), (x, z - 1), (x - 1, z), (x, z)];
        let mut around = around.into_iter();
        around.any(|(x, z)| self.is_block([x, y, z])) || {
            let at = Vec3::new(x as f32, y as f32, z as f32) * BLOCK_SIZE;
            self.level.uprights.near(at).iter().any(|tree| {
                let (out, apart) = (tree.out_to(at), tree.thick + self.wide);
                // Half way to the next corner, across a block, one is nearer to it than at both.
                let nearer = BLOCK_SIZE * BLOCK_SIZE / 2.0;
                tree.is_beside(at.y, at.y) && out.dot(out) < apart * apart + nearer
            })
        }
    }

    fn is_free(&self, corner: (i32, i32), feet: i32) -> bool {
        (feet..feet + self.high).all(|y| !self.is_solid(corner, y))
    }

    fn places(&self, (x, z): (i32, i32)) -> impl Iterator<Item = Place> {
        let top = self.level.size()[1];
        let mut free = if self.is_solid((x, z), top) {
            0
        } else {
            self.high
        };
        let mut all = Vec::new();
        // From the top down, counting how much room there is above.
        for y in (-1..top).rev() {
            if !self.is_solid((x, z), y) {
                free += 1;
                continue;
            }
            if free >= self.high {
                all.push(Place {
                    x: x as i16,
                    y: (y + 1) as i16,
                    z: z as i16,
                    beside: [NONE; 8],
                });
            }
            free = 0;
        }
        all.into_iter().rev()
    }
}

#[cfg(test)]
mod tests;
