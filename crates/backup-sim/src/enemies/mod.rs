//! Whoever is in a raid beside the players: what they notice, and what they do about it.

mod arriving;
mod behaviour;
mod calling;
mod charge;
mod current;
mod fleeing;
mod foes;
mod friends;
mod grenades;
mod hit_boxes;
mod kind;
mod launchers;
mod listening;
mod mending;
mod night;
mod players;
mod quake;
mod senses;
mod spray;
mod stalking;
mod tactics;

pub(crate) use arriving::nearest;
pub(crate) use behaviour::Around;
pub use behaviour::Mood;
pub(crate) use calling::Call;
pub use calling::Calls;
pub use charge::Charge;
pub use current::{Current, is_live};
pub use fleeing::Flees;
pub(crate) use foes::Whom;
pub use foes::{Faction, Foe};
pub(crate) use friends::Friends;
pub use grenades::{Throws, Wits};
pub use hit_boxes::{Guard, HitBox, HitBoxes, Serves};
pub use kind::{Attack, Kind, Load, PATTERN};
pub use launchers::Launches;
pub use mending::Mends;
pub(crate) use night::Night;
pub use quake::Quake;
pub use spray::Spray;
pub use stalking::{Lobs, Role, Stalks, Trail};
pub use tactics::{LOW, Tactics};

use grenades::Wary;
use launchers::Levels;
use mending::Mending;
use stalking::Stalk;
use tactics::Drill;

use crate::health::{Health, Limb, Wound};
use crate::injuries::Injuries;
use crate::level::Level;
use crate::utils::angle::Turn;
use crate::utils::vec3::Vec3;
use crate::wire::{rounded, wire};

/// Steps after which a dead one lies there.
const LIES: u16 = 66;
/// Steps for which it stands still after a hit that it feels.
const FLINCHES: u16 = 8;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Enemy {
    kind: Kind,
    /// Its place among the others.
    number: u8,
    /// How many had that place before it.
    before: u16,
    /// It always knows where to go.
    is_flood: bool,
    /// Between the feet, in metres.
    pub position: Vec3,
    /// How far above that it still is after a step down, or below after one up, in metres. It
    /// gets there soon.
    pub(crate) lifted: f32,
    pub facing: Turn,
    /// Footsteps it has made in all, and how much of the next.
    pub steps: f32,
    pub health: Health,
    /// What that does to it.
    pub injuries: Injuries,
    pub mood: Mood,
    /// Steps since it came into this mood.
    pub since: u16,
    /// Where it wants to be, and where it walks straight to on the way there.
    goal: Vec3,
    next: Vec3,
    /// Steps for which it still knows where somebody is who can no longer be seen.
    knows: u16,
    /// Steps for which it stands still after a hit.
    flinching: u16,
    /// How many of its shots it has fired, of those that belong together, and the steps since
    /// the last one.
    pub(crate) fired: u8,
    pub since_shot: u16,
    /// The rounds in its gun. Whoever hunts counts them there.
    left: u8,
    /// Steps until it can charge, call or shake the ground again.
    rests: u16,
    /// How much its coils still take.
    air: u16,
    /// Steps since a blow made it stagger.
    reeled: u16,
    /// Whom it is after, for how many steps, and who else has hit it since the last one.
    foe: Foe,
    held: u16,
    struck_by: Option<Foe>,
    /// The player who was the last to hurt it, if it was one.
    players: Option<u8>,
    /// How it moves, in metres a second.
    velocity: Vec3,
    /// What it knows of grenades.
    wary: Wary,
    mending: Mending,
    levels: Levels,
    /// Whether it is down on one knee, and what it thinks of that and of getting behind something.
    kneels: bool,
    drill: Drill,
    /// Only for whoever hunts.
    stalk: Stalk,
}

impl Enemy {
    pub fn new(kind: Kind, position: Vec3, facing: Turn) -> Self {
        Self {
            kind,
            number: 0,
            before: 0,
            is_flood: false,
            position,
            lifted: 0.0,
            facing,
            steps: 0.0,
            health: kind.health,
            injuries: Injuries::default(),
            mood: Mood::Standing,
            since: 0,
            goal: position,
            next: position,
            knows: 0,
            flinching: 0,
            fired: 0,
            since_shot: u16::MAX,
            left: kind.attack.holds,
            rests: 0,
            air: kind.air,
            reeled: u16::MAX,
            foe: Foe::default(),
            held: u16::MAX,
            struck_by: None,
            players: Some(0),
            velocity: Vec3::default(),
            wary: Wary::default(),
            mending: Mending::default(),
            levels: Levels::default(),
            kneels: false,
            drill: Drill::default(),
            stalk: Stalk::new(0, kind.stalks.map_or(0, |stalks| stalks.holds)),
        }
        .at_post()
    }

    /// The same, as one of several.
    pub(crate) fn numbered(self, number: u8) -> Self {
        Self { number, ..self }
    }

    /// The same, but in the place of so many others who had it one after the other.
    pub(crate) fn after(self, before: u16) -> Self {
        Self { before, ..self }
    }

    /// The same, but it goes to this place first, as fast as it hunts, and looks around there.
    pub(crate) fn sent_to(self, goal: Vec3) -> Self {
        let (mood, stalk) = (Mood::Hunting, self.stalk.sent_to(goal));
        Self {
            mood,
            goal,
            stalk,
            ..self
        }
    }

    /// The same, but it comes straight for the player, wherever they are.
    pub(crate) fn of_flood(self) -> Self {
        let mood = Mood::Hunting;
        Self {
            is_flood: true,
            mood,
            ..self
        }
    }

    /// Its place among the others.
    pub fn number(&self) -> u8 {
        self.number
    }

    /// How many had that place before it. Together they tell it from everybody else.
    pub fn before(&self) -> u16 {
        self.before
    }

    /// Whether somebody can search its body: once it lies there, and not if it came after all the
    /// waves. Whoever has time for those has had time to leave.
    pub fn is_searchable(&self) -> bool {
        self.is_dead() && self.since > LIES && !self.is_flood
    }

    /// Whether there is anything on its body that somebody could take.
    pub(crate) fn has_things(&self) -> bool {
        !self.is_flood
    }

    /// Whether it has noticed somebody and not forgotten yet, or is on its way.
    pub(crate) fn knows_of_somebody(&self) -> bool {
        let is_calm = matches!(self.mood, Mood::Standing | Mood::Roaming);
        self.knows > 0 || !is_calm
    }

    /// Whether it came for a player, has found nobody, and would go and look somewhere else. Whoever
    /// has a place or a plan of their own does not, and who is told where to go does not have to.
    pub(crate) fn looks_on(&self) -> bool {
        let Kind {
            stalks,
            flees,
            keeps,
            tracks,
            ..
        } = self.kind;
        let is_free = stalks.is_none_or(|stalks| stalks.role == Role::Elite)
            && flees.is_none()
            && keeps == 0
            && !tracks;
        let is_calm = matches!(self.mood, Mood::Standing | Mood::Roaming);
        is_free && is_calm && self.knows == 0 && self.foe.is_player() && !self.is_flood
    }

    pub fn kind(&self) -> &Kind {
        &self.kind
    }

    pub fn is_dead(&self) -> bool {
        self.mood == Mood::Dead
    }

    /// Whether there is so little left of its chest that every breath is hard.
    pub fn heaves(&self) -> bool {
        !self.is_dead() && self.health.is_weak(Limb::Torso, &self.kind.health.left)
    }

    /// Whether a leg is broken.
    pub fn limps(&self) -> bool {
        self.health.broken(Limb::LEGS) > 0
    }

    /// The leg that came down last, and carries it.
    pub fn foot(&self) -> Limb {
        Limb::LEGS[usize::from(self.steps as u32 % 2 != 0)]
    }

    /// Whether that one is broken, which nobody puts down quietly.
    pub fn grunts(&self) -> bool {
        self.health.is_broken(self.foot())
    }

    /// Whether it cannot hold an arm still.
    pub fn shakes(&self) -> bool {
        !self.is_dead() && self.health.broken(Limb::ARMS) > 0
    }

    /// Between its feet as they are seen and hit, which on stairs is not quite where it
    /// stands.
    pub fn feet(&self) -> Vec3 {
        self.position + Vec3::new(0.0, self.lifted, 0.0)
    }

    /// The middle of its body.
    pub fn middle(&self) -> Vec3 {
        self.feet() + Vec3::new(0.0, self.kind.body.height * 0.6 * self.height(), 0.0)
    }

    pub fn is_flinching(&self) -> bool {
        self.flinching > 0
    }

    /// Seconds since it began to.
    pub fn flinched(&self) -> f32 {
        f32::from(FLINCHES.saturating_sub(self.flinching)) * crate::STEP
    }

    /// How far away what flies along `direction` hits it, and where. The dead are in nobody's
    /// way.
    pub(crate) fn first_hit(&self, from: Vec3, direction: Vec3) -> Option<(f32, &HitBox)> {
        self.first_hit_at(self.feet(), self.facing, from, direction)
    }

    /// The same if its feet were there and it faced this way.
    pub(crate) fn first_hit_at(
        &self,
        feet: Vec3,
        facing: Turn,
        from: Vec3,
        direction: Vec3,
    ) -> Option<(f32, &HitBox)> {
        if self.is_dead() {
            return None;
        }
        let covered = self.covered();
        // On one knee all of it is lower, and that is the same as if everything else was higher.
        let higher = |v: Vec3| Vec3::new(v.x, v.y / self.height(), v.z);
        let (from, direction) = (feet + higher(from - feet), higher(direction));
        (self.kind.boxes).first_of(feet, facing, from, direction, covered)
    }

    /// Let it be seen to feel something, for whoever knows of that before it is told.
    pub(crate) fn seem_hurt(&mut self) {
        self.flinching = self.flinching.max(FLINCHES);
    }

    /// Whether what it has just felt can be seen.
    pub(crate) fn shows_it(&self) -> bool {
        self.is_flinching() || matches!(self.mood, Mood::Recovering | Mood::Dead)
    }

    /// Step out of another one.
    pub(crate) fn keep_apart(&mut self, level: &Level, other: &Self) {
        let mut away = self.position - other.position;
        if away.y.abs() > self.kind.body.height {
            return; // on another floor
        }
        away.y = 0.0;
        let apart = self.kind.body.half_width + other.kind.body.half_width;
        let inside = apart - away.length();
        if inside <= 0.0 || self.is_dead() || other.is_dead() {
            return;
        }
        // Slowly, as they push and do not jump.
        let out = away.normalized() * inside.min(0.03);
        for axis in [0, 2] {
            let body = self.kind.body;
            let (there, _) = body.slide(level, self.position, axis, out[axis]);
            if !behaviour::is_over_an_edge(body, level, self.position, there) {
                self.position = there;
            }
        }
    }

    /// Take in the wounds that somebody made in one step.
    pub(crate) fn feel(&mut self, wounds: &[Wound], by: Foe) {
        let damage: u16 = wounds.iter().map(|wound| wound.damage).sum();
        if self.is_dead() || wounds.is_empty() {
            return;
        }
        self.struck_by = Some(by);
        self.players = match by {
            Foe::Player(who) => Some(who),
            Foe::Enemy { .. } => None,
        };
        self.knows = behaviour::REMEMBERS;
        if self.health.is_dead() {
            self.become_(Mood::Dead);
        } else if self.is_spoilt(damage) || damage >= self.kind.staggers {
            self.become_(Mood::Recovering);
        } else if damage >= self.kind.flinches {
            self.flinching = FLINCHES;
        }
    }

    /// Take in a blow of a player's that pushes this hard. It throws whoever is not too big for that off
    /// balance, but not again at once: then they are ready for it.
    pub(crate) fn reel(&mut self, pushes: u16, by: u8) {
        if self.is_dead() {
            return;
        }
        (self.struck_by, self.players) = (Some(Foe::Player(by)), Some(by));
        self.knows = behaviour::REMEMBERS;
        if self.health.is_dead() {
            self.become_(Mood::Dead);
        } else if pushes >= self.kind.staggers && !self.is_shaken() {
            self.become_(Mood::Recovering);
            self.reeled = 0;
        } else if pushes >= self.kind.flinches {
            self.flinching = FLINCHES;
        }
    }

    /// Whether a blow threw it off balance a moment ago.
    pub(super) fn is_shaken(&self) -> bool {
        self.reeled < behaviour::SHAKEN
    }

    /// The same as one gets to know it who only sees it: what is on its mind is not in it, and places
    /// are rounded so little that nobody sees it.
    pub(crate) fn as_seen(&self) -> Self {
        let unknown = Self::new(self.kind, self.position.map(rounded), self.facing);
        Self {
            number: self.number,
            before: self.before,
            is_flood: self.is_flood,
            lifted: rounded(self.lifted),
            steps: rounded(self.steps),
            health: self.health,
            injuries: self.injuries,
            mood: self.mood,
            since: self.since,
            goal: Vec3::ZERO,
            next: Vec3::ZERO,
            flinching: self.flinching,
            fired: self.fired,
            since_shot: self.since_shot,
            air: self.air,
            foe: self.foe,
            kneels: self.kneels,
            // How it goes shows by that, and is heard.
            velocity: self.velocity.map(rounded),
            left: 0,
            stalk: Stalk::default(),
            ..unknown
        }
    }

    /// What most likely has become of it after so many steps, so that nobody has to be told that.
    pub(crate) fn later(mut self, steps: u16) -> Self {
        self.since = self.since.saturating_add(steps);
        self.since_shot = self.since_shot.saturating_add(steps);
        self
    }

    /// Everything about it as numbers, to compare it by.
    pub(crate) fn numbers(&self) -> impl Iterator<Item = u32> + '_ {
        let Self {
            kind: _,
            number: _,
            before,
            is_flood,
            position,
            lifted,
            facing,
            steps,
            health,
            injuries,
            mood,
            since,
            goal,
            next,
            knows,
            flinching,
            fired,
            since_shot,
            left,
            rests,
            air,
            reeled,
            foe,
            held,
            struck_by,
            players,
            velocity,
            wary,
            mending,
            levels,
            kneels,
            drill,
            stalk,
        } = self;
        let floats = [position, goal, next, velocity].into_iter();
        let floats = floats
            .flat_map(|v| [v.x, v.y, v.z])
            .chain([*lifted, *steps]);
        let small = [facing.0, *mood as u16, *since, *knows, *flinching];
        let small = small
            .into_iter()
            .chain([u16::from(*fired), *since_shot, *rests, *reeled])
            .chain([*held, players.map_or(0, |who| u16::from(who) + 1)]);
        floats
            .map(f32::to_bits)
            .chain([foe.number(), struck_by.map_or(0, |by| by.number() + 1)])
            .chain(small.map(u32::from))
            .chain(health.numbers())
            .chain(injuries.numbers())
            .chain(self.kind.stalks.iter().flat_map(|_| stalk.numbers()))
            .chain(wary.numbers())
            .chain(mending.numbers())
            .chain(levels.numbers())
            .chain(kneels.then_some(1))
            .chain(drill.numbers())
            .chain((self.kind.attack.holds > 0).then_some(u32::from(*left)))
            .chain((self.kind.air > 0).then_some(u32::from(*air)))
            .chain((*before > 0 && !is_flood).then_some(u32::from(*before)))
    }
}

wire!(struct Enemy { kind, number, before, is_flood, position, lifted, facing, steps, health, injuries, mood, since, goal, next, knows, flinching, fired, since_shot, rests, air, reeled, foe, held, struck_by, players, velocity, kneels } but { left, wary, mending, levels, drill, stalk });
