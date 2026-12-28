//! The same ways, but only roughly, for whoever goes far: from one square of the land to the next.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use super::field::TOO_FAR;
use super::net::{Net, Place};
use super::{ACROSS, STRAIGHT};

/// How wide the squares are, in corners.
const WIDE: i16 = 16;
/// The ways to so many of them are remembered.
const FIELDS: usize = 24;

/// All places in one square that one gets to from each other without leaving it are a region.
#[derive(Clone, Debug)]
pub struct Regions {
    /// Of which each place is.
    of: Vec<u32>,
    /// The place in each that is the nearest to the middle of its square.
    middles: Vec<u32>,
    /// The regions beside each and how far their middles are, and which are the first of whose.
    beside: Vec<(u32, u32)>,
    first: Vec<u32>,
    fields: Vec<Field>,
    asked: u64,
}

#[derive(Clone, Debug)]
struct Field {
    goal: u32,
    far: Vec<u32>,
    next: BinaryHeap<Reverse<(u32, u32)>>,
    asked: u64,
}

fn between(one: Place, other: Place) -> u32 {
    let [x, z] = [one.x - other.x, one.z - other.z].map(|n| u32::from(n.unsigned_abs()));
    x.max(z) * STRAIGHT + x.min(z) * (ACROSS - STRAIGHT)
}

impl Regions {
    pub fn new(net: &Net) -> Self {
        const NONE: u32 = u32::MAX;
        let square = |at: usize| {
            let place = net.places[at];
            [place.x / WIDE, place.z / WIDE]
        };
        let mut of = vec![NONE; net.places.len()];
        let (mut middles, mut links) = (Vec::new(), Vec::new());
        for start in 0..net.places.len() {
            if of[start] != NONE {
                continue;
            }
            let (this, mine) = (middles.len() as u32, square(start));
            let mut open = vec![start as u32];
            let mut nearest = (i16::MAX, 0);
            of[start] = this;
            while let Some(at) = open.pop() {
                let place = net.places[at as usize];
                let off = |n: i16, square: i16| (n - square * WIDE - WIDE / 2).abs();
                let off = off(place.x, mine[0]) + off(place.z, mine[1]);
                nearest = nearest.min((off, at));
                for (to, _) in net.beside(at as usize) {
                    if of[to as usize] == NONE && square(to as usize) == mine {
                        of[to as usize] = this;
                        open.push(to);
                    }
                }
            }
            middles.push(nearest.1);
        }
        for at in 0..net.places.len() {
            let there = net.beside(at).map(|(to, _)| (of[at], of[to as usize]));
            links.extend(there.filter(|(from, to)| from != to));
        }
        links.sort_unstable();
        links.dedup();
        let mut first = vec![0; middles.len() + 1];
        for (from, _) in &links {
            first[*from as usize + 1] += 1;
        }
        for i in 1..first.len() {
            first[i] += first[i - 1];
        }
        let place = |region: u32| net.places[middles[region as usize] as usize];
        let beside = links
            .iter()
            .map(|(from, to)| (*to, between(place(*from), place(*to)).max(1)));
        Self {
            beside: beside.collect(),
            first,
            of,
            middles,
            fields: Vec::new(),
            asked: 0,
        }
    }

    /// How far it is from one place to another, about, in the same measure as in a field.
    pub fn far(&mut self, from: usize, to: usize) -> u32 {
        let (from, to) = (self.of[from], self.of[to]);
        let field = self.field_from(to, from);
        self.fields[field].far[from as usize]
    }

    /// A place some regions further on the way from one to another, or none if it is not that far.
    pub fn ahead(&mut self, from: usize, to: usize, regions: usize) -> Option<usize> {
        let (mut at, goal) = (self.of[from], self.of[to]);
        let field = self.field_from(goal, at);
        let far = &self.fields[field].far;
        for _ in 0..regions {
            let beside = self.first[at as usize] as usize..self.first[at as usize + 1] as usize;
            let nearest = self.beside[beside]
                .iter()
                .map(|(to, long)| (far[*to as usize].saturating_add(*long), *to))
                .min();
            let (_, next) = nearest.filter(|(long, _)| *long != TOO_FAR)?;
            at = next;
            if at == goal {
                return None;
            }
        }
        Some(self.middles[at as usize] as usize)
    }

    fn field_from(&mut self, goal: u32, from: u32) -> usize {
        let i = self.known(goal);
        let field = &mut self.fields[i];
        while field.far[from as usize] == TOO_FAR
            || field
                .next
                .peek()
                .is_some_and(|Reverse((away, _))| *away <= field.far[from as usize])
        {
            let Some(Reverse((away, at))) = field.next.pop() else {
                break;
            };
            if field.far[at as usize] != away {
                continue;
            }
            let beside = self.first[at as usize] as usize..self.first[at as usize + 1] as usize;
            for (to, long) in &self.beside[beside] {
                let long = away + long;
                if long < field.far[*to as usize] {
                    field.far[*to as usize] = long;
                    field.next.push(Reverse((long, *to)));
                }
            }
        }
        i
    }

    /// Where the field for a goal is.
    fn known(&mut self, goal: u32) -> usize {
        self.asked += 1;
        let known = self.fields.iter().position(|field| field.goal == goal);
        let i = known.unwrap_or_else(|| {
            if self.fields.len() >= FIELDS {
                let oldest = (0..FIELDS).min_by_key(|i| self.fields[*i].asked);
                self.fields.swap_remove(oldest.unwrap_or(0));
            }
            let mut far = vec![TOO_FAR; self.middles.len()];
            far[goal as usize] = 0;
            self.fields.push(Field {
                goal,
                far,
                next: BinaryHeap::from([Reverse((0, goal))]),
                asked: 0,
            });
            self.fields.len() - 1
        });
        self.fields[i].asked = self.asked;
        i
    }
}
