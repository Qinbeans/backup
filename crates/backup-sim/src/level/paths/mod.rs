//! Finding the way around what stands in a level, up and down its steps, for one kind of body.
//!
//! It goes from corner to corner of the blocks: a body narrower than two of them that stands
//! on a corner is only in the four around it. Where floors are above each other, a corner has
//! a place to stand on each.

//!
//! In a large level whoever goes far only knows roughly how: from one square of it to the next. The
//! exact way is only looked for as far as a few of those.

mod field;
mod grounds;
mod net;
mod regions;

use field::{Field, TOO_FAR};
use grounds::Grounds;
use net::Net;
use regions::Regions;

use super::collision::Body;
use super::{BLOCK_SIZE, Level};
use crate::utils::rng::Rng;
use crate::utils::vec3::Vec3;

/// From one corner to the next, and across a block. As near to the square root of two as it
/// has to be, and whole, so that no two machines disagree.
const STRAIGHT: u32 = 5;
const ACROSS: u32 = 7;
/// How far apart the places are at which a straight way is tried, in metres.
const TRIED: f32 = 0.1;
/// At so many of them in a row there may be no ground: that is a gap which one steps over.
const GAPS: u32 = 2;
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
/// Whoever goes further than this in a large level, in metres, first goes to a place so many squares
/// ahead.
const FAR: f32 = 40.0;
const SQUARES: usize = 4;
/// So is somewhere near, if the way there is longer than this, in the measure of a field: below a rock
/// face it may lead around half a mountain, and working it out in full again for each step that
/// somebody takes up there is slow.
const LONG_WAY: u32 = (60.0 / BLOCK_SIZE) as u32 * STRAIGHT;

/// Where a kind of body can stand, and how it gets from there to somewhere else.
#[derive(Clone, Debug)]
pub struct Paths {
    body: Body,
    /// All that can be reached from where the player starts.
    net: Net,
    fields: Vec<Field>,
    asked: u64,
    /// Only in a large level.
    regions: Option<Regions>,
}

impl Paths {
    /// # Panics
    /// If the body is as wide as two blocks, and would not fit between the corners.
    pub fn new(level: &Level, body: Body) -> Self {
        assert!(body.half_width < BLOCK_SIZE, "too wide to find its way");
        let [wide, _, long] = level.size().map(|n| n + 1);
        let net = Net::new(&Grounds::new(level, body), [wide, long]);
        let mut paths = Self {
            body,
            net,
            fields: Vec::new(),
            asked: 0,
            regions: None,
        };
        // Whoever is too large for where the player starts may be next to it in some corner that
        // they do not get out of. They belong where there is the most room.
        let start = match body.is_stuck(level, level.spawn) {
            true => paths.net.in_the_largest(),
            false => paths.nearest(level, level.spawn),
        };
        if let Some(start) = start {
            paths.net.keep_what_is_reached_from(start);
        }
        if paths.net.is_large() {
            paths.regions = Some(Regions::new(&paths.net));
        }
        paths
    }

    /// Every place to stand at that can be reached.
    pub fn places(&self) -> impl Iterator<Item = Vec3> + '_ {
        self.net.places.iter().map(|place| place.at())
    }

    /// The nearest place to stand at, if there is one that near.
    pub fn stands(&self, at: Vec3, near: f32) -> Option<Vec3> {
        let away = |place: &Vec3| (*place - at).length();
        let [x, z] = [at.x, at.z].map(|n| (n / BLOCK_SIZE).round() as i32);
        let far = (near / BLOCK_SIZE) as i32 + 1;
        // Row by row, as they are listed.
        let corners = (z - far..=z + far).flat_map(|z| (x - far..=x + far).map(move |x| (x, z)));
        let all = corners.flat_map(|(x, z)| &self.net.places[self.net.at_corner(x, z)]);
        let all = all
            .map(|place| place.at())
            .filter(|place| away(place) <= near);
        all.min_by(|a, b| away(a).total_cmp(&away(b)))
    }

    /// Any place to stand at.
    pub fn anywhere(&self, rng: &mut Rng) -> Option<Vec3> {
        let any = rng.below(self.net.places.len() as u32) as usize;
        self.net.places.get(any).map(|place| place.at())
    }

    /// Any place at most so many metres to each side of somebody.
    pub fn anywhere_near(&self, near: Vec3, far: f32, rng: &mut Rng) -> Option<Vec3> {
        let far = (far / BLOCK_SIZE) as i32;
        let middle = [near.x, near.z].map(|n| (n / BLOCK_SIZE).round() as i32);
        (0..TRIES).find_map(|_| {
            let [x, z] = middle.map(|n| n - far + rng.below(far as u32 * 2 + 1) as i32);
            let all = &self.net.places[self.net.at_corner(x, z)];
            let any = rng.below(all.len().max(1) as u32) as usize;
            all.get(any).map(|place| place.at())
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
        // It can have ground at its side where the body itself has none.
        fits_along(body, level, from, to) && self.is_clear(level, from, to)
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
                for i in self.net.at_corner(x + dx, z + dz) {
                    let mut to = self.net.places[i].at() - at;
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
        let reached = close.find(|(_, i)| self.is_clear(level, at, self.net.places[*i].at()));
        reached.or(near.first()).map(|(_, i)| *i)
    }

    /// Whether the way from one place to another, `away` from it, is too long to work it out in full.
    fn is_far(&mut self, away: f32, from: usize, to: usize) -> bool {
        let regions = self.regions.as_mut();
        away > FAR || regions.is_some_and(|regions| regions.far(from, to) > LONG_WAY)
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
            self.fields
                .push(Field::new(self.net.places.len(), goal, old));
            self.fields.len() - 1
        });
        self.fields[i].asked = self.asked;
        &mut self.fields[i]
    }

    /// How far it is to walk from one place to another, in metres. In a large level that is only
    /// about right for whatever is far away.
    pub fn far(&mut self, level: &Level, from: Vec3, to: Vec3) -> Option<f32> {
        let away = (to - from).length();
        let (from, to) = (self.nearest(level, from)?, self.nearest(level, to)?);
        let is_far = self.is_far(away, from, to);
        let far = match self.regions.as_mut().filter(|_| is_far) {
            Some(regions) => regions.far(from, to),
            None => {
                self.field(to);
                let field = self.fields.iter_mut().find(|field| field.goal == to)?;
                field.from(&self.net, from)
            }
        };
        (far != TOO_FAR).then_some(far as f32 * (BLOCK_SIZE / STRAIGHT as f32))
    }

    /// Where to walk to in a straight line, to end up at `to`, or as near to it as one can get
    /// on foot. None if one is there, or if there is no way.
    pub fn next(&mut self, level: &Level, from: Vec3, to: Vec3) -> Option<Vec3> {
        let away = (to - from).length();
        if away < IN_REACH && self.is_wide(level, from, to) {
            return Some(to);
        }
        let start = self.nearest(level, from)?;
        let mut goal = self.nearest(level, to)?;
        let is_far = self.is_far(away, start, goal);
        if let Some(regions) = self.regions.as_mut().filter(|_| is_far) {
            goal = regions.ahead(start, goal, SQUARES).unwrap_or(goal);
        }
        self.field(goal);
        let field = self.fields.iter_mut().find(|field| field.goal == goal)?;
        if field.from(&self.net, start) == TOO_FAR {
            return None;
        }
        // Not from corner to corner, but as far ahead as one can go straight.
        let mut way = [start; AHEAD[0] + 1];
        for i in 1..way.len() {
            let beside = self.net.beside(way[i - 1]);
            let beside = beside.map(|(to, _)| (field.known(to), to));
            let here = field.known(way[i - 1] as u32);
            let nearer = beside.min().filter(|(far, _)| *far < here);
            way[i] = nearer.map_or(way[i - 1], |(_, to)| to as usize);
        }
        let place = |i: usize| self.net.places[way[i]].at();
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
    let (mut at, mut gaps) = (from, 0);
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
        match body.ground(level, next) {
            Some(ground) => (at, gaps) = (ground, 0),
            None if gaps < GAPS => (at, gaps) = (next, gaps + 1),
            None => return false,
        }
    }
    // Not above or below it.
    gaps == 0 && (at.y - to.y).abs() < BLOCK_SIZE
}

/// The corners at most so far from the middle that are not nearer than that.
fn ring(around: i32) -> impl Iterator<Item = (i32, i32)> {
    let all = (-around..=around).flat_map(move |z| (-around..=around).map(move |x| (x, z)));
    all.filter(move |(x, z)| x.abs().max(z.abs()) == around)
}

#[cfg(test)]
mod tests;
