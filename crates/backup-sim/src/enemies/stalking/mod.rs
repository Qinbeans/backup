//! Whoever hunts the player over a large level: they are never sure at once that somebody is there,
//! remember where they last were, and shoot from so far off that their bullets take a while.

mod hunter;
mod placing;
mod sniper;
mod trail;

pub use trail::Trail;

use super::behaviour::{Around, Blow, aim};
use super::{Enemy, Mood};
use crate::health::Region;
use crate::level::BLOCK_SIZE;
use crate::player::{EYE_HEIGHT, Player};
use crate::protocol::{Did, Event};
use crate::utils::rng::Rng;
use crate::utils::vec3::Vec3;
use crate::{STEP, STEP_RATE};

/// How somebody hunts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// Watches from a height, shoots seldom and well, and then goes to another one.
    Sniper,
    /// Roams, follows tracks and sounds, and comes from the side.
    Hunter,
}

/// What the rules have to know about whoever hunts. Times are in steps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stalks {
    pub role: Role,
    /// How long they have to look at somebody who walks upright 100 m away until they are sure.
    pub notices: u16,
    /// How much further off they hear a shot than others do, in percent.
    pub hears_shots: u16,
    /// They leave a place after so many shots from it.
    pub leaves_after: u8,
    /// How fast the rounds of their gun are, in metres a second, how many go into it, and how long
    /// it takes them to load it again.
    pub speed: u16,
    pub holds: u8,
    pub reloads: u16,
}

/// Whoever is as sure as that knows it.
const SURE: u16 = 1000;
/// How sure a shot makes them that they hear.
const HEARD: u16 = 450;
/// They look for the player every so many steps, and need so many to forget somebody whom they do
/// not see any more.
const LOOKS: u64 = 6;
const FORGETS: u16 = (STEP_RATE * 14) as u16;
/// How long they take to notice somebody right before them, as a part of what it takes at 100 m.
const AT_ONCE: f32 = 0.12;
/// How much sooner they notice somebody who runs, and how much later one who does not move.
const RUNS: f32 = 1.9;
const STILL: f32 = 0.45;
/// How far off the place is where they believe a shot to have come from, as a part of how far away
/// it was.
const UNSURE: f32 = 0.07;
/// The share of the first shots from a place that hit, in percent.
const FIRST: [u32; 3] = [30, 70, 100];
/// A shot does not hit whoever is this far from where it was meant to, in metres.
const DODGED: f32 = 0.75;
/// How long they take to aim at somebody close by, as a part of what it takes as far as they shoot.
const QUICKLY: f32 = 0.35;
/// The furthest that a shot goes past whoever it misses, in metres and about.
const PAST: f32 = 20.0;

/// What is on the mind of whoever hunts.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Stalk {
    /// How sure they are that somebody is there, up to [`SURE`], and whether they see them.
    sure: u16,
    sees: bool,
    /// Where they believe the player to be, and the steps since they learned that.
    last: Vec3,
    age: u16,
    /// Shots from this place, and what is left in the gun.
    shots: u8,
    left: u8,
    /// Places they have looked into since they lost them.
    tried: u8,
    /// They were hit in this step.
    is_hit: bool,
    /// The footprint they have found last, by when it was made.
    followed: u32,
    /// Those with the same number belong together, if it is not 0.
    party: u8,
    bullet: Option<Bullet>,
}

/// One that has not arrived yet.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Bullet {
    from: Vec3,
    to: Vec3,
    /// In steps.
    arrives: u16,
    is_good: bool,
}

impl Stalk {
    /// Told where somebody was, and not that they are still there.
    pub(super) fn sent_to(self, last: Vec3) -> Self {
        Self { last, ..self }
    }

    pub fn new(party: u8, holds: u8) -> Self {
        Self {
            party,
            left: holds,
            age: u16::MAX,
            ..Self::default()
        }
    }

    /// Everything about it as numbers, to compare it by.
    pub fn numbers(&self) -> impl Iterator<Item = u32> + '_ {
        let Self {
            sure,
            sees,
            last,
            age,
            shots,
            left,
            tried,
            is_hit,
            followed,
            party,
            bullet,
        } = self;
        let small = [
            (*sure).into(),
            (*sees).into(),
            (*age).into(),
            (*shots).into(),
            (*left).into(),
            (*tried).into(),
            (*is_hit).into(),
            *followed,
            (*party).into(),
        ];
        let bullet = bullet.iter().flat_map(|bullet| {
            let Bullet {
                from,
                to,
                arrives,
                is_good,
            } = bullet;
            let floats = [from.x, from.y, from.z, to.x, to.y, to.z].map(f32::to_bits);
            let small = [(*arrives).into(), (*is_good).into()];
            floats.into_iter().chain(small)
        });
        let last = [last.x, last.y, last.z].map(f32::to_bits);
        last.into_iter().chain(small).chain(bullet)
    }

    /// Whether they see somebody and are sure of it.
    fn knows(&self) -> bool {
        self.sees && self.sure >= SURE
    }

    fn learn(&mut self, at: Vec3) {
        (self.last, self.age) = (at, 0);
    }

    /// Whether they have learned something in the last so many seconds.
    fn is_fresh(&self, seconds: u32) -> bool {
        u32::from(self.age) < seconds * STEP_RATE
    }
}

fn flat(way: Vec3) -> Vec3 {
    Vec3::new(way.x, 0.0, way.z)
}

fn eye(at: Vec3) -> Vec3 {
    at + Vec3::new(0.0, EYE_HEIGHT, 0.0)
}

impl Enemy {
    /// The same, as one of those who belong together.
    pub(crate) fn of_party(mut self, party: u8) -> Self {
        self.stalk.party = party;
        self
    }

    /// Let one step pass for somebody who hunts.
    pub(super) fn stalk_on(
        &mut self,
        stalks: &Stalks,
        around: &mut Around,
        player: &Player,
        events: &mut Vec<Event>,
    ) -> Option<Blow> {
        let mut rng = self.chances(around);
        self.stalk.age = self.stalk.age.saturating_add(1);
        let blow = self.arrives(around, player, &mut rng, events);
        self.take_notice(stalks, around, player, &mut rng, events);
        if player.health.is_dead() && !matches!(self.mood, Mood::Standing | Mood::Roaming) {
            self.become_(Mood::Standing);
        }
        match stalks.role {
            Role::Sniper => self.lie_in_wait(stalks, around, player, &mut rng, events),
            Role::Hunter => self.hunt_down(stalks, around, player, &mut rng, events),
        }
        blow
    }

    /// What they see, hear and feel of the player.
    fn take_notice(
        &mut self,
        stalks: &Stalks,
        around: &Around,
        player: &Player,
        rng: &mut Rng,
        events: &mut Vec<Event>,
    ) {
        self.stalk.is_hit = std::mem::take(&mut self.knows) > 0;
        if player.health.is_dead() {
            (self.stalk.sees, self.stalk.sure) = (false, 0);
            return;
        }
        if self.stalk.is_hit {
            self.stalk.learn(player.position);
            self.stalk.sure = SURE;
        }
        let away = (player.position - self.position).length();
        let far = |noise: u8| f32::from(noise) * f32::from(stalks.hears_shots) / 100.0;
        let is_shot =
            |event: &Event| matches!(event, Event::Fired { noise, .. } if away <= far(*noise));
        if events.iter().any(is_shot) || self.hears(player, events) {
            let off = away * UNSURE;
            let mut aside = || (rng.below(201) as f32 / 100.0 - 1.0) * off;
            let at = player.position + Vec3::new(aside(), 0.0, aside());
            self.stalk.learn(at);
            self.stalk.sure = self.stalk.sure.max(HEARD);
        }
        if (around.step + u64::from(self.number)) % LOOKS != 0 {
            return;
        }
        self.stalk.sees = self.sees(around.level, player);
        if !self.stalk.sees {
            let less = SURE * LOOKS as u16 / FORGETS;
            self.stalk.sure = self.stalk.sure.saturating_sub(less.max(1));
            return;
        }
        let was_sure = self.stalk.sure >= SURE;
        if !was_sure {
            let speed = player.velocity.length();
            let moves = match speed {
                speed if speed < 0.3 => STILL,
                speed if speed > 4.0 => RUNS,
                _ => 1.0,
            };
            let shows = player.shows();
            let takes = f32::from(stalks.notices) * (AT_ONCE + away / 100.0 * (1.0 - AT_ONCE))
                / (moves * shows * shows);
            let more = f32::from(SURE) * LOOKS as f32 / takes.max(1.0);
            self.stalk.sure = (self.stalk.sure + more.min(f32::from(SURE)) as u16 + 1).min(SURE);
        }
        if self.stalk.sure >= SURE {
            self.stalk.learn(player.position);
            if !was_sure {
                let (who, at, did) = (self.number, self.position, Did::Noticed);
                events.push(Event::Enemy { who, at, did });
            }
        }
    }

    /// How long they aim from where they are.
    fn aims(&self, player: &Player) -> u16 {
        let far = (player.position - self.position).length() / self.kind.attack.reach;
        let part = QUICKLY + (1.0 - QUICKLY) * far.min(1.0);
        // They have seen where the last one went.
        let again = if self.stalk.shots > 0 { 0.7 } else { 1.0 };
        (f32::from(self.kind.attack.wind_up) * part * again) as u16
    }

    /// Fire at where somebody will be when it gets there.
    fn fire(&mut self, stalks: &Stalks, player: &Player, rng: &mut Rng, events: &mut Vec<Event>) {
        let from = self.muzzle();
        let to = aim(player);
        let far = (to - from).length();
        let flies = far / f32::from(stalks.speed.max(1));
        let first = FIRST[usize::from(self.stalk.shots).min(FIRST.len() - 1)] as f32 / 100.0;
        let chance = self.good(far, player) * first;
        self.stalk.bullet = Some(Bullet {
            from,
            to: to + flat(player.velocity) * flies,
            arrives: (flies / STEP).ceil().max(1.0) as u16,
            is_good: (rng.below(100) as f32) < chance,
        });
        self.stalk.shots = self.stalk.shots.saturating_add(1);
        self.stalk.left = self.stalk.left.saturating_sub(1);
        self.since_shot = 0;
        let (who, at, did) = (self.number, self.position, Did::Fired);
        events.push(Event::Enemy { who, at, did });
    }

    /// What they have fired gets to where it was meant to.
    fn arrives(
        &mut self,
        around: &mut Around,
        player: &Player,
        rng: &mut Rng,
        events: &mut Vec<Event>,
    ) -> Option<Blow> {
        let bullet = self.stalk.bullet.as_mut()?;
        bullet.arrives = bullet.arrives.saturating_sub(1);
        if bullet.arrives > 0 {
            return None;
        }
        let Bullet {
            from, to, is_good, ..
        } = *bullet;
        self.stalk.bullet = None;
        let there = aim(player);
        let hits = is_good
            && (there - to).length() < DODGED
            && around.level.is_open(from, there)
            && !player.health.is_dead();
        if hits {
            let way = there - from;
            let is_caught = (around.friends).hit(self, from, way.normalized(), way.length());
            let mut blow = self.wound(rng);
            // Nobody is dead before they know that somebody shoots.
            if blow.region == Region::Head && player.health.is_whole() {
                blow.region = Region::Torso;
            }
            return (!is_caught).then_some(blow);
        }
        let near = (PAST / (to - from).length()).min(1.0);
        self.miss(around, from, (to - from).normalized(), near, rng, events);
        None
    }

    /// Look here and there from where they stand, and more often to where something was.
    fn look_around(&mut self, around: &Around, rng: &mut Rng) {
        const LONG: u16 = (STEP_RATE * 5) as u16;
        if self.since % LONG == 1 {
            let places = &around.level.arrivals.places;
            let any = rng.below(places.len().max(1) as u32) as usize;
            let remembers = self.stalk.is_fresh(90) && rng.below(100) < 60;
            self.next = match places.get(any) {
                _ if remembers => self.stalk.last,
                Some(place) => *place,
                None => self.position + self.ahead() * -4.0,
            };
        }
        self.turn_by(self.next, (self.kind.turns / 4).max(1));
    }

    /// Whether somebody else who hunts is there already, or on their way.
    fn is_someones(&self, around: &Around, at: Vec3, near: f32) -> bool {
        let mut others = around.friends.all.iter().flatten();
        others.any(|other| {
            let is_near = |place: Vec3| (place - at).length() < near;
            let hunts = other.kind.stalks.is_some() && !other.is_dead();
            hunts && (is_near(other.goal) || is_near(other.position))
        })
    }

    fn is_there(&self, at: Vec3) -> bool {
        flat(at - self.position).length() < 1.0 && (at - self.position).y.abs() < BLOCK_SIZE * 2.0
    }
}
