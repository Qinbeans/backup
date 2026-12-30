//! What flies, rolls or lies there and will go off.

use super::blast::Burst;
use super::carried::Grenade;
use crate::enemies::Foe;
use crate::utils::rng::Rng;
use crate::utils::vec3::Vec3;
use crate::wire::{rounded, wire};

/// How many there can be at once.
pub const MOST_LIVE: usize = 32;
/// How fast everything falls, in metres a second, faster by this much every second.
const FALLS: f32 = 9.81;
/// What never happens by itself.
pub(super) const NEVER: u16 = u16::MAX;

/// What it is, by its number among those of its sort.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Explosive {
    Grenade(u8),
    Round(u8),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Live {
    /// Whose it is.
    pub(super) by: Foe,
    pub what: Explosive,
    pub(super) burst: Burst,
    pub at: Vec3,
    /// Metres a second.
    pub velocity: Vec3,
    /// Steps until it goes off by itself.
    pub(super) left: u16,
    /// Steps until it goes off by what it hits.
    pub(super) wakes: u16,
    /// What it does to whoever it hits, besides bursting, and what it gets through armour with.
    pub(super) direct: [u16; 2],
    /// Whether it lies on something.
    pub rests: bool,
    /// Metres it has come, which it turns by.
    pub flown: f32,
    /// Draws where its splinters fly, the same every time.
    pub(super) rng: Rng,
}

impl Live {
    /// A grenade that has just left a hand, with so many steps until it goes off.
    pub(crate) fn thrown(grenade: &Grenade, left: u16, by: Foe, rng: Rng) -> Self {
        Self {
            by,
            what: Explosive::Grenade(grenade.kind),
            burst: grenade.burst,
            at: Vec3::ZERO,
            velocity: Vec3::ZERO,
            left,
            wakes: if grenade.wakes > 0 {
                grenade.wakes
            } else {
                NEVER
            },
            direct: [0; 2],
            rests: false,
            flown: 0.0,
            rng,
        }
    }

    pub(crate) fn from(self, at: Vec3, velocity: Vec3) -> Self {
        Self {
            at,
            velocity,
            ..self
        }
    }

    /// Whether this player has only just let go of it, with its lever still on until then.
    pub fn has_just_begun(&self, who: u8, fuse: u16) -> bool {
        self.by == Foe::Player(who) && self.left.saturating_add(2) >= fuse
    }

    /// Whether it is the same one, perhaps at another moment.
    pub fn is_same(&self, other: &Self) -> bool {
        self.rng == other.rng && self.what == other.what
    }

    /// How far off one had better be, in metres.
    pub fn fears(&self) -> f32 {
        self.burst.fears()
    }

    /// The same as one gets to know it who only sees it.
    pub(crate) fn as_seen(&self) -> Self {
        Self {
            at: self.at.map(rounded),
            velocity: self.velocity.map(rounded),
            flown: rounded(self.flown),
            ..*self
        }
    }

    /// Everything about it as numbers, to compare it by.
    pub(crate) fn numbers(&self) -> impl Iterator<Item = u32> + use<> {
        let Self {
            by,
            what,
            burst,
            at,
            velocity,
            left,
            wakes,
            direct: [hits, pierces],
            rests,
            flown,
            rng,
        } = *self;
        let what = match what {
            Explosive::Grenade(kind) => u32::from(kind),
            Explosive::Round(kind) => 256 | u32::from(kind),
        };
        let floats = [at.x, at.y, at.z, velocity.x, velocity.y, velocity.z, flown];
        let state = rng.state();
        floats
            .map(f32::to_bits)
            .into_iter()
            .chain(burst.numbers())
            .chain([
                by.number(),
                what << 1 | u32::from(rests),
                u32::from(left) << 16 | u32::from(wakes),
                u32::from(hits) << 16 | u32::from(pierces),
                state as u32,
                (state >> 32) as u32,
            ])
    }
}

/// What a step does to how fast something flies.
pub(crate) fn gravity(velocity: Vec3) -> Vec3 {
    velocity - Vec3::new(0.0, FALLS * crate::STEP, 0.0)
}

/// Put one among the others. There is room, but if there were none, the one that has come furthest
/// gives way.
pub(crate) fn put(live: &mut [Option<Live>; MOST_LIVE], one: Live) {
    let free = live.iter().position(Option::is_none);
    let flown = |i: &usize| live[*i].map_or(0.0, |one| one.flown);
    let oldest = || (0..MOST_LIVE).max_by(|a, b| flown(a).total_cmp(&flown(b)));
    if let Some(i) = free.or_else(oldest) {
        live[i] = Some(one);
    }
}

wire!(
    enum Explosive {
        Grenade(kind),
        Round(kind),
    }
);
wire!(struct Live { by, what, burst, at, velocity, left, wakes, direct, rests, flown, rng });
