//! Whoever hunts the players over a large level: they are never sure at once that somebody is there,
//! remember where they last were, and shoot from so far off that their bullets take a while.

mod elite;
mod guard;
mod hunter;
mod leader;
mod placing;
mod sniper;
mod stalker;
mod trail;

pub use leader::Lobs;
pub use trail::Trail;

use leader::Shell;
use stalker::Bides;

use super::behaviour::{Around, Blow, Stray};
use super::{Enemy, Mood, Whom};
use crate::health::Region;
use crate::level::{BLOCK_SIZE, Level};
use crate::player::EYE_HEIGHT;
use crate::protocol::{Did, Event, Events};
use crate::utils::rng::Rng;
use crate::utils::vec3::Vec3;
use crate::wire::wire;
use crate::{STEP, STEP_RATE};

/// How somebody hunts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Role {
    /// Watches from a height, shoots seldom and well, and then goes to another one.
    Sniper,
    /// Roams, follows tracks and sounds, and comes from the side.
    Hunter,
    /// Comes from the side as well, and after a few shots gets behind something. Nobody takes
    /// their place.
    Elite,
    /// Holds a place together with others, from behind cover, or stays with whoever leads them. They
    /// go no further than so many metres from there.
    Guard { keeps: u8 },
    /// Follows one player out of sight, and waits for a good shot. Nobody but a player brings them down.
    /// They get away at so many metres a second.
    Stalker { flees: f32 },
    /// Whom guards stay with. Lets shells fly over whatever somebody hides behind.
    Leader { keeps: u8, lobs: Lobs },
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
/// And a tracer that flies past them: that shows exactly where it came from.
const SEEN_LINE: u16 = 750;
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
/// How many times as far off it is if the shot was muffled.
const MUFFLED: f32 = 3.0;
/// The share of the first shots from a place that hit, in percent.
const FIRST: [u32; 3] = [30, 70, 100];
/// A shot does not hit whoever is this far from where it was meant to, in metres.
const DODGED: f32 = 0.75;
/// How long they take to aim at somebody close by, as a part of what it takes as far as they shoot.
const QUICKLY: f32 = 0.35;
/// How far off they see animals run away, in metres.
const STARTLES: f32 = 110.0;
/// The furthest that a shot goes past whoever it misses, in metres and about.
const PAST: f32 = 20.0;
/// How far beside them the tracer of such a shot is seen, in metres and about.
const PASSES: f32 = 0.6;

/// What is on the mind of whoever hunts.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Stalk {
    /// How sure they are that somebody is there, up to [`SURE`], and whether they see them.
    sure: u16,
    pub(super) sees: bool,
    /// Where they believe the player to be, and the steps since they learned that.
    last: Vec3,
    age: u16,
    /// Shots from this place, and what is left in the gun.
    shots: u8,
    left: u8,
    /// Places they have looked into since they lost them.
    tried: u8,
    /// They are behind something, or on their way there.
    hides: bool,
    /// They were hit in this step.
    is_hit: bool,
    /// The footprint they have found last, by when it was made.
    followed: u32,
    /// Those with the same number belong together, if it is not 0.
    party: u8,
    bullet: Option<Bullet>,
    /// Where guards and those they guard belong.
    pub(super) post: Option<Vec3>,
    shell: Option<Shell>,
    bides: Bides,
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

    /// Whether they are behind something, or on their way there.
    pub(super) fn hides(&self) -> bool {
        self.hides
    }

    pub(super) fn left(&self) -> u8 {
        self.left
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
            hides,
            is_hit,
            followed,
            party,
            bullet,
            post,
            shell,
            bides,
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
        let post = post
            .iter()
            .flat_map(|post| [post.x, post.y, post.z].map(f32::to_bits));
        let shell = shell.iter().flat_map(Shell::numbers);
        // Only the elite does that, only guards have a post, and the others count as they always did.
        let hides = hides.then_some(1);
        let all = last.into_iter().chain(small).chain(bullet);
        all.chain(post)
            .chain(shell)
            .chain(hides)
            .chain(bides.numbers())
    }

    /// Somebody else is on their mind now, who was there when they learned of them.
    pub(super) fn turn_to(&mut self, at: Vec3) {
        (self.sure, self.sees) = (HEARD, false);
        (self.shots, self.tried, self.hides) = (0, 0, false);
        self.learn(at);
    }

    /// Whether they belong together.
    pub(super) fn is_with(&self, other: &Self) -> bool {
        self.party != 0 && self.party == other.party
    }

    /// The player may be about there, as something has run away from them.
    pub(super) fn wonder(&mut self, at: Vec3) {
        self.sure = self.sure.max(HEARD);
        self.learn(at);
    }

    /// A tracer came from there.
    pub(super) fn sees_line(&mut self, from: Vec3) {
        self.sure = self.sure.max(SEEN_LINE);
        self.learn(from);
    }

    /// Nobody is any more.
    pub(super) fn forget(&mut self) {
        (self.sure, self.sees, self.age) = (0, false, u16::MAX);
    }

    /// Whether they see somebody and are sure of it.
    pub(super) fn knows(&self) -> bool {
        self.sees && self.sure >= SURE
    }

    fn learn(&mut self, at: Vec3) {
        (self.last, self.age) = (at, 0);
    }

    /// Whether they have learned something in the last so many seconds.
    pub(super) fn is_fresh(&self, seconds: u32) -> bool {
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

    /// The same, as somebody who belongs where they are.
    pub(crate) fn at_post(mut self) -> Self {
        let role = self.kind.stalks.map(|stalks| stalks.role);
        let stays = matches!(role, Some(Role::Guard { .. } | Role::Leader { .. }));
        let stays = stays || self.kind.keeps > 0;
        self.stalk.post = stays.then_some(self.position);
        self
    }

    /// The same, as somebody who belongs there, wherever they are.
    pub(crate) fn at_post_of(mut self, post: Vec3) -> Self {
        self.stalk.post = Some(post);
        self
    }

    /// Let one step pass for somebody who hunts.
    pub(super) fn stalk_on(
        &mut self,
        stalks: &Stalks,
        around: &mut Around,
        whom: &Whom,
        events: &mut Events,
    ) -> Option<Blow> {
        let mut rng = self.chances(around);
        self.stalk.age = self.stalk.age.saturating_add(1);
        let blow = self.arrives(around, whom, &mut rng, events);
        self.take_notice(stalks, around, whom, &mut rng, events);
        self.hears_friends(around, &mut rng);
        if whom.is_dead && !matches!(self.mood, Mood::Standing | Mood::Roaming) {
            self.become_(Mood::Standing);
        }
        if let (true, blow) = self.fends_off(around, whom, &mut rng, events) {
            return blow;
        }
        match stalks.role {
            Role::Sniper => self.lie_in_wait(stalks, around, whom, &mut rng, events),
            Role::Stalker { flees } => {
                self.lurk(stalks, flees, around, whom, &mut rng, events);
            }
            Role::Elite if self.keeps_hidden(stalks, around, whom, &mut rng, events) => {}
            Role::Hunter | Role::Elite => self.hunt_down(stalks, around, whom, &mut rng, events),
            Role::Guard { .. } => self.stand_guard(stalks, around, whom, &mut rng, events),
            Role::Leader { lobs, .. } => {
                return self.lead(&lobs, around, whom, &mut rng, events);
            }
        }
        blow
    }

    /// What they see, hear and feel of the player.
    fn take_notice(
        &mut self,
        stalks: &Stalks,
        around: &Around,
        whom: &Whom,
        rng: &mut Rng,
        events: &mut Events,
    ) {
        self.stalk.is_hit = std::mem::take(&mut self.knows) > 0;
        if whom.is_dead {
            (self.stalk.sees, self.stalk.sure) = (false, 0);
            return;
        }
        if self.stalk.is_hit {
            self.stalk.learn(whom.position);
            self.stalk.sure = SURE;
        }
        let away = (whom.position - self.position).length();
        let shot = self.hears_shot(whom, events);
        if shot.is_some() || self.hears(whom, events) {
            let is_muffled = shot.is_some_and(|(_, is_muffled)| is_muffled);
            let off = away * UNSURE * if is_muffled { MUFFLED } else { 1.0 };
            let mut aside = || (rng.below(201) as f32 / 100.0 - 1.0) * off;
            let at = whom.position + Vec3::new(aside(), 0.0, aside());
            self.stalk.learn(at);
            self.stalk.sure = self.stalk.sure.max(HEARD);
        }
        // Whoever watches the land sees animals run from somebody.
        if whom.is_player() && !self.stalk.is_fresh(5) {
            if let Some(at) = self.sees_run_from(around, whom) {
                self.stalk.wonder(at);
            }
        }
        if (around.step + u64::from(self.number)) % LOOKS != 0 {
            return;
        }
        self.stalk.sees = self.sees(around, whom);
        if !self.stalk.sees {
            let less = SURE * LOOKS as u16 / FORGETS;
            self.stalk.sure = self.stalk.sure.saturating_sub(less.max(1));
            return;
        }
        let was_sure = self.stalk.sure >= SURE;
        if !was_sure {
            let speed = whom.velocity.length();
            let moves = match speed {
                speed if speed < 0.3 => STILL,
                speed if speed > 4.0 => RUNS,
                _ => 1.0,
            };
            let shows = whom.shows;
            let takes = f32::from(stalks.notices) * (AT_ONCE + away / 100.0 * (1.0 - AT_ONCE))
                / (moves * shows * shows);
            let more = f32::from(SURE) * LOOKS as f32 / takes.max(1.0);
            self.stalk.sure = (self.stalk.sure + more.min(f32::from(SURE)) as u16 + 1).min(SURE);
        }
        if self.stalk.sure >= SURE {
            self.stalk.learn(whom.position);
            if !was_sure {
                let (who, at, did) = (self.number, self.position, Did::Noticed);
                events.push(Event::Enemy { who, at, did });
            }
        }
    }

    /// Where an animal has just begun to run from this player, if they see it.
    pub(super) fn sees_run_from(&self, around: &Around, whom: &Whom) -> Option<Vec3> {
        let all = around.friends.all.iter().flatten();
        let run = all.filter(|one| one.is_startled_by(whom.foe));
        run.map(|one| one.position)
            .find(|at| (*at - self.position).length() < STARTLES && self.is_facing(*at))
    }

    /// How long they aim from where they are.
    fn aims(&self, whom: &Whom) -> u16 {
        let far = (whom.position - self.position).length() / self.kind.attack.reach;
        let part = QUICKLY + (1.0 - QUICKLY) * far.min(1.0);
        // Whoever has aimed all their life is as quick as that right before them.
        let part = if self.lurks() {
            part - QUICKLY / 3.0
        } else {
            part
        };
        // They have seen where the last one went.
        let again = if self.stalk.shots > 0 { 0.7 } else { 1.0 };
        (f32::from(self.kind.attack.wind_up) * part * again) as u16
    }

    /// Fire at where somebody will be when it gets there.
    fn fire(
        &mut self,
        stalks: &Stalks,
        level: &Level,
        whom: &Whom,
        rng: &mut Rng,
        events: &mut Events,
    ) {
        self.stalk.left = self.stalk.left.saturating_sub(1);
        let load = self.load();
        let from = self.muzzle();
        let to = whom.chest;
        let far = (to - from).length();
        let flies = far / f32::from(load.map_or(stalks.speed, |load| load.speed).max(1));
        let first = match self.lurks() {
            true => 1.0,
            false => FIRST[usize::from(self.stalk.shots).min(FIRST.len() - 1)] as f32 / 100.0,
        };
        let chance = self.good(far, whom) * first;
        let to = to + flat(whom.velocity) * flies;
        let is_good = (rng.below(100) as f32) < chance;
        self.stalk.bullet = Some(Bullet {
            from,
            to,
            arrives: (flies / STEP).ceil().max(1.0) as u16,
            is_good,
        });
        self.stalk.shots = self.stalk.shots.saturating_add(1);
        self.since_shot = 0;
        let (who, at, did) = (self.number, self.position, Did::Fired);
        events.push(Event::Enemy { who, at, did });
        if let Some(round) = load.filter(|load| load.glows).map(|load| load.round) {
            // One that misses goes over the shoulder, and on to whatever is behind.
            let beside = Vec3::new(self.ahead().z, 0.6, -self.ahead().x) * PASSES;
            let ahead = (to + beside - from).normalized();
            let to = match is_good {
                true => to,
                false => level.first_hit(from, ahead).at,
            };
            events.push(Event::Traced { round, from, to });
        }
    }

    /// What they have fired gets to where it was meant to.
    fn arrives(
        &mut self,
        around: &mut Around,
        whom: &Whom,
        rng: &mut Rng,
        events: &mut Events,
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
        let there = whom.chest;
        let hits = is_good
            && (there - to).length() < DODGED
            && around.level.is_open(from, there)
            && !whom.is_dead;
        if hits {
            let is_caught = (around.friends).is_in_the_way(self, whom, from, there - from);
            let mut blow = self.wound(rng);
            // Nobody is dead before they know that somebody shoots.
            let is_first = self.lurks() && self.stalk.shots <= 1;
            if blow.region == Region::Head && (whom.is_spared || is_first) {
                blow.region = Region::Torso;
            }
            return (!is_caught).then_some(blow);
        }
        let near = (PAST / (to - from).length()).min(1.0);
        let ahead = (to - from).normalized();
        let stray = Stray { from, ahead, near };
        self.miss(around, whom, stray, rng, events);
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

wire!(
    enum Role {
        Sniper,
        Hunter,
        Elite,
        Stalker { flees },
        Guard { keeps },
        Leader { keeps, lobs },
    }
);
wire!(struct Stalks { role, notices, hears_shots, leaves_after, speed, holds, reloads });
