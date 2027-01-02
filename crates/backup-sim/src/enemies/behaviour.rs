//! What an enemy does with what it knows.

use super::tactics::BELOW;
use super::{Attack, Enemy, Foe, Friends, Load, Night, Tactics, Whom};
use crate::STEP;
use crate::explosives::Danger;
use crate::health::{Limb, Region};
use crate::level::{BLOCK_SIZE, Level, Paths, collision::Body, collision::eased};
use crate::party::MOST_PLAYERS;
use crate::protocol::{Did, Event, Events, Harm};
use crate::utils::angle::Turn;
use crate::utils::rng::Rng;
use crate::utils::vec3::Vec3;
use crate::wire::wire;

/// Footsteps for which one that swerves goes to one side and back to the other, and how near
/// to where it goes it stops doing so, in metres.
const SWERVES: f32 = 6.0;
const STRAIGHT: f32 = 2.0;
/// It looks for the way anew after this many steps.
const LOOKS_AGAIN: u64 = 10;
/// How near counts as being there, in metres.
const THERE: f32 = 0.12;
/// Whoever is not at some place after so many steps goes somewhere else.
pub(super) const GIVES_UP: u16 = 2400;
/// Steps for which it still knows where somebody went who is out of sight.
pub(super) const REMEMBERS: u16 = 50;
/// The least and the most it stands around.
const STANDS: [u16; 2] = [70, 220];
/// What is left of its speed, by how many legs are broken, and what every step does to it then
/// with both of them. Whoever is as large as a boss hardly notices that.
const LIMPS: [f32; 3] = [1.0, 0.65, 0.4];
const HOBBLES: u16 = 2;
/// How strongly its arms tremble, in percent, the share of its shots that still hit, and how much
/// further aside the others go, by how many arms are broken.
const TREMBLES: [u8; 3] = [0, 100, 220];
const SHAKES: [f32; 3] = [1.0, 0.65, 0.3];
const WILDER: [f32; 3] = [1.0, 1.6, 2.5];
/// The share of its shots that still hit with every breath hard.
const HEAVES: f32 = 0.75;
/// Steps for which it staggers from a blow, and in which its shots go wide. Until then another
/// blow does not make it stagger again.
const REELS: u16 = 30;
pub(super) const SHAKEN: u16 = 100;
/// The share of its shots that still hit then.
const DAZES: f32 = 0.5;
/// How many of a hundred blows miss, by how many arms are broken, and how much is left of those
/// that land, in percent.
pub(super) const FUMBLES: [u32; 3] = [0, 15, 40];
const WEAKENS: [u16; 3] = [100, 75, 50];
/// How much further a blow lands than where it begins, in metres: stepping back in time
/// helps, and one step does not.
pub(super) const LUNGES: f32 = 0.35;
/// So much less likely a shot hits somebody of whom there is no more to see than their head.
const ONLY_HEAD: f32 = 0.25;
/// It goes to the nearest to its player of so many places to look for them.
const LOOKS_IN: u32 = 5;
/// After so many footsteps whoever came with a wave has looked for long enough, and goes to the player.
const ENOUGH: f32 = 110.0;
/// What tells its choices from its other chances.
const CHOICES: u64 = 0x0046_4f45;
/// Another enemy has to have moved by this part of the way there for a new way to be looked for.
const FOLLOWS: f32 = 0.15;
/// How fast it falls, in metres a second.
const FALLS: f32 = 8.0;
/// Whoever keeps to a place walks about this far from it, as a part of how far they go for somebody.
const STROLLS: f32 = 0.4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mood {
    /// Knows of nobody, and stands around.
    Standing,
    Roaming,
    /// Has just noticed somebody.
    Startled,
    Hunting,
    /// About to hit.
    WindingUp,
    /// Has just hit, or been hit hard.
    Recovering,
    Dead,
    /// In the middle of spraying fire.
    Spraying,
    /// About to charge, and running.
    Bracing,
    Charging,
    /// It ran into a wall.
    Dazed,
    /// Looks for somebody from where it stands, and comes nearer quietly.
    Searching,
    Stalking,
    /// Has just let a shell fly.
    Lobbing,
    /// About to call others to somebody whom it sees.
    Calling,
    /// What it hides behind is in the ground, or current runs through that.
    Quaking,
    /// It lifts a foot, and stamps all around.
    Rearing,
    Stamping,
    /// Its gun is empty, and it puts in another magazine.
    Loading,
    /// About to throw a grenade.
    Throwing,
    /// About to fire a launcher.
    Levelling,
    /// Down behind something, until a grenade near by has gone off.
    Ducking,
    /// Badly hurt, and running to where nobody sees it. There it treats the wound.
    FallingBack,
    Mending,
    /// About to ram whoever is close, for one that braces for something else.
    Lowering,
    /// Running to where nobody sees it, and down behind something there.
    Dashing,
    Covering,
    /// It has to get over something that went wrong.
    Fumbling,
}

/// Where it is and what time it is.
pub(crate) struct Around<'a> {
    pub level: &'a Level,
    pub night: Night<'a>,
    pub paths: &'a mut Paths,
    pub friends: Friends<'a>,
    /// The players as they are now, by their numbers. All about them is in `friends.party`.
    pub players: &'a [Option<Whom>; MOST_PLAYERS],
    /// What lies around and will go off.
    pub dangers: &'a [Danger],
    pub seed: u64,
    pub step: u64,
}

/// Where it aims, as a part of the height of the eyes.
pub(super) const CHEST: f32 = 2.0 / 3.0;

/// A shot that does not hit whom it was meant for.
pub(super) struct Stray {
    pub from: Vec3,
    /// The way to them, one long.
    pub ahead: Vec3,
    /// How much of the way aside it takes, from 0 to 1.
    pub near: f32,
}

/// A hit on whomever it is after.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Blow {
    pub region: Region,
    /// Which side of it, for [`Region::hit`].
    pub chance: u32,
    pub damage: u16,
    pub penetration: u8,
    pub how: Harm,
}

/// So many blocks one gets down from a rock at once, if there is no other way.
const DROPS: i32 = 7;

/// How far on there may be ground again behind a gap that it steps over, in metres.
const GAPS: [f32; 7] = [0.05, 0.1, 0.15, 0.2, 0.25, 0.3, 0.35];

/// Whether somebody who goes from one place to another would fall there, and stands before that.
pub(super) fn is_over_an_edge(body: Body, level: &Level, from: Vec3, to: Vec3) -> bool {
    body.ground(level, to).is_none() && body.ground(level, from).is_some()
}

impl Enemy {
    pub(super) fn become_(&mut self, mood: Mood) {
        self.mood = mood;
        self.since = 0;
        self.fired = 0;
    }

    /// Whether nobody is shot at before there is another magazine in its gun.
    fn is_empty(&self) -> bool {
        self.kind.attack.reload > 0 && self.left == 0
    }

    /// Let one step pass. `events` has what the players did in it, and gets what the enemy
    /// does. Returns whom it hits, and how. Whoever else is hit is in `around.friends`.
    pub(crate) fn step(&mut self, around: &mut Around, events: &mut Events) -> Option<(Foe, Blow)> {
        self.since = self.since.saturating_add(1);
        self.since_shot = self.since_shot.saturating_add(1);
        self.reeled = self.reeled.saturating_add(1);
        self.settle(around.level);
        let trembles = TREMBLES[self.broken_arms()];
        self.injuries
            .step(if self.heaves() { 100 } else { 0 }, trembles);
        // It comes down whatever has become of whoever let it fly.
        self.shell_flies(around, events);
        if self.is_dead() {
            self.lets_fall(around);
            return None;
        }
        self.flinching = self.flinching.saturating_sub(1);
        self.rests = self.rests.saturating_sub(1);
        let mut rng = Rng::new(self.chances(around).next_u64() ^ CHOICES);
        if let Some(flees) = self.kind.flees {
            let before = self.position;
            self.graze(&flees, around, &mut rng, events);
            self.velocity = (self.position - before) * (1.0 / STEP);
            return None;
        }
        let before = self.position;
        if self.runs_from(around, events) {
            self.velocity = (self.position - before) * (1.0 / STEP);
            return None;
        }
        let is_hit = self.struck_by.is_some();
        let whom = self.choose(around, &mut rng, events);
        if self.mends(around, &whom, &mut rng, events)
            || self.throws_at(around, &whom, &mut rng, events)
            || self.launches_at(around, &whom, events)
            || self.ducks(around, &whom)
            || self.covers(around, &whom, is_hit, &mut rng, events)
        {
            self.velocity = (self.position - before) * (1.0 / STEP);
            self.sets_posture(around, &whom);
            return None;
        }
        let blow = match self.kind.stalks {
            Some(stalks) => self.stalk_on(&stalks, around, &whom, events),
            None => self.act(around, &whom, is_hit, events),
        };
        self.velocity = (self.position - before) * (1.0 / STEP);
        self.sets_posture(around, &whom);
        blow.map(|blow| (whom.foe, blow))
    }

    /// One step of whoever does not hunt.
    fn act(
        &mut self,
        around: &mut Around,
        whom: &Whom,
        is_hit: bool,
        events: &mut Events,
    ) -> Option<Blow> {
        let at = self.position;
        let who = self.number;
        let did = |did| Event::Enemy { who, at, did };
        let is_told = self.is_flood || self.kind.tracks && self.is_at_home(whom.position);
        // Whoever is hit knows of it, however quiet the shot was.
        let is_told =
            !whom.is_dead && (whom.is_player() && is_told || is_hit || self.flinching > 0);
        let (sees, hears) = (
            self.sees(around, whom),
            is_told || !whom.is_dead && self.hears(whom, events),
        );
        self.knows = match sees || hears {
            true => REMEMBERS,
            false => self.knows.saturating_sub(1),
        };
        let mut rng = self.chances(around);
        let is_idle = !sees && !hears && matches!(self.mood, Mood::Standing | Mood::Roaming);
        if is_idle && self.is_called_by_shots(around, &mut rng) {
            return None;
        }
        match self.mood {
            Mood::Standing | Mood::Roaming if sees || hears => {
                self.drill.by_ear = !sees && !is_told && self.tactics() != Tactics::None;
                let place = match self.drill.by_ear {
                    true => self.by_ear(around, whom, events, &mut rng),
                    false => whom.position,
                };
                self.goal = self.within_reach_of_home(place);
                events.push(did(Did::Noticed));
                self.become_(Mood::Startled);
            }
            Mood::Standing => {
                let [least, most] = STANDS;
                // Each its own time, and the same for as long as it stands there.
                let stands = least + (self.steps.to_bits() % u32::from(most - least)) as u16;
                if self.since > stands {
                    self.goal = self.searches(around, whom, &mut rng);
                    self.become_(Mood::Roaming);
                }
            }
            Mood::Roaming => {
                if self.go(around, self.kind.roams, events) || self.since > GIVES_UP {
                    self.become_(Mood::Standing);
                }
            }
            Mood::Startled => {
                if sees {
                    self.goal = whom.position;
                }
                self.turn_to(self.goal);
                if self.since >= self.kind.startled {
                    self.become_(Mood::Hunting);
                }
            }
            Mood::Hunting => {
                if sees || is_told {
                    self.drill.by_ear = false;
                } else if hears && self.tactics() != Tactics::None {
                    let place = self.by_ear(around, whom, events, &mut rng);
                    self.goal = self.within_reach_of_home(place);
                    self.drill.by_ear = true;
                } else if self.knows == 0 {
                    // Somebody else has found somebody.
                    if let Some(place) = self.joins(around, &mut rng) {
                        self.goal = self.within_reach_of_home(place);
                    }
                }
                if self.knows > 0 && !self.drill.by_ear && self.is_elsewhere(whom) {
                    self.goal = self.within_reach_of_home(whom.position);
                }
                let away = (whom.position - self.position).length();
                let is_near = sees
                    && away <= self.kind.attack.reach
                    && (self.kind.attack.hits.is_none() || self.aims_at(around, whom).is_some());
                if self.stamps(around, whom) {
                    events.push(did(Did::Reared));
                    self.become_(Mood::Rearing);
                } else if sees && self.quakes(around, whom) || self.sends_current(around) {
                    events.push(did(Did::Braced));
                    self.become_(Mood::Bracing);
                } else if is_near && !self.is_blocked(around, whom) {
                    // With a friend in the way it comes closer first.
                    self.turn_to(whom.position);
                    if self.is_empty() {
                        self.become_(Mood::Loading);
                    } else if self.is_facing(whom.position) {
                        events.push(did(Did::WoundUp));
                        self.become_(Mood::WindingUp);
                    }
                } else if sees && !is_near && self.is_to_call(whom) {
                    self.begins_to_call(events);
                } else if sees && !is_near && self.charges(around, whom) {
                    events.push(did(Did::Braced));
                    self.become_(Mood::Bracing);
                } else if self.go(around, self.nears(sees, whom), events) && self.knows == 0 {
                    // Whoever is where it cannot get to is waited for.
                    self.become_(Mood::Standing);
                }
            }
            Mood::WindingUp => {
                self.turn_to(whom.position);
                if self.kind.attack.spray.is_some() {
                    if self.since >= self.kind.attack.wind_up {
                        events.push(did(Did::Sprayed));
                        self.become_(Mood::Spraying);
                    }
                } else if self.kind.attack.hits.is_some() && !sees {
                    // Whoever gets behind something in time is not shot at.
                    self.become_(Mood::Hunting);
                } else if self.kind.attack.hits.is_some() {
                    let Attack {
                        wind_up,
                        between,
                        shots,
                        ..
                    } = self.kind.attack;
                    if self.since >= wind_up + u16::from(self.fired) * between {
                        events.push(did(Did::Fired));
                        // Most take no longer for that, and they never run out.
                        if self.left == 0 {
                            self.left = self.kind.attack.holds;
                        }
                        self.left = self.left.saturating_sub(1);
                        let tracer = self.load().filter(|load| load.glows);
                        let tracer = tracer.map(|load| load.round);
                        self.fired += 1;
                        self.since_shot = 0;
                        if self.is_empty() {
                            self.become_(Mood::Loading);
                        } else if self.fired >= shots {
                            self.become_(Mood::Recovering);
                        }
                        return self.shoot(around, whom, tracer, &mut rng, events);
                    }
                } else if self.since >= self.tired(self.kind.attack.wind_up) {
                    events.push(did(Did::Swung));
                    self.become_(Mood::Recovering);
                    let away = (whom.position - self.position).length();
                    let lands = away <= self.kind.attack.reach + LUNGES
                        && self.sees(around, whom)
                        && !(self.shakes() && rng.below(100) < FUMBLES[self.broken_arms()]);
                    return lands.then(|| self.blow(Harm::Blow, &mut rng));
                }
            }
            Mood::Spraying => {
                let Some(spray) = self.kind.attack.spray else {
                    self.become_(Mood::Recovering);
                    return None;
                };
                // Whoever is quick gets around it.
                self.turn_by(whom.position, spray.turns);
                if self.since >= spray.lasts {
                    self.become_(Mood::Recovering);
                } else if self.since % spray.every.max(1) == 0 {
                    self.burns_friends(around, &spray);
                    // Anybody but a player is one of those.
                    if !whom.is_player() {
                        return None;
                    }
                    let burns = !whom.is_dead && self.burns(around.level, &whom.into(), &spray);
                    let blow = burns.then(|| self.blow(Harm::Fire, &mut rng));
                    for other in around.players.iter().flatten() {
                        let is_other = other.foe != whom.foe && !other.is_dead;
                        if is_other && self.burns(around.level, &other.into(), &spray) {
                            let blow = self.blow(Harm::Fire, &mut rng);
                            around.friends.burnt.push((other.foe, blow));
                        }
                    }
                    return blow;
                }
            }
            Mood::Bracing | Mood::Quaking if self.kind.attack.current.is_some() => {
                if let Some(current) = self.kind.attack.current {
                    self.send_current(&current, around, events);
                }
            }
            Mood::Bracing | Mood::Quaking if self.kind.attack.quake.is_some() => {
                if let Some(quake) = self.kind.attack.quake {
                    self.quake(&quake, around, whom, events);
                }
            }
            Mood::Rearing | Mood::Stamping => match self.kind.attack.stamp {
                Some(stamp) => self.quake(&stamp, around, whom, events),
                None => self.become_(Mood::Hunting),
            },
            Mood::Bracing | Mood::Charging | Mood::Dazed => {
                let Some(charge) = self.kind.attack.charge else {
                    self.become_(Mood::Hunting);
                    return None;
                };
                match self.mood {
                    Mood::Charging => return self.charge(&charge, around, whom, events),
                    Mood::Bracing => {
                        self.turn_to(whom.position);
                        if self.since >= charge.wind_up {
                            events.push(did(Did::Charged));
                            self.rests = charge.every;
                            self.become_(Mood::Charging);
                        }
                    }
                    _ if self.since >= charge.dazed => self.become_(Mood::Hunting),
                    _ => {}
                }
            }
            Mood::Recovering => {
                // Off balance it is only for a moment.
                let recover = match self.reeled == self.since {
                    true => REELS,
                    false => self.tired(self.kind.attack.recover),
                };
                if self.since >= recover {
                    self.become_(Mood::Hunting);
                }
            }
            Mood::Loading => {
                if self.since >= self.kind.attack.reload {
                    self.left = self.kind.attack.holds;
                    self.become_(Mood::Hunting);
                }
            }
            Mood::Calling => self.call(around, whom, sees, events),
            // Only whoever hunts does this.
            Mood::Searching
            | Mood::Stalking
            | Mood::Lobbing
            | Mood::Quaking
            | Mood::Throwing
            | Mood::Levelling
            | Mood::Ducking
            | Mood::FallingBack
            | Mood::Mending
            | Mood::Lowering
            // Before this.
            | Mood::Dashing
            | Mood::Covering
            | Mood::Fumbling
            | Mood::Dead => {}
        }
        None
    }

    /// Whether they are no longer where it goes. All who are after the player share one way there, but
    /// to go after another enemy each needs their own, and to look for it at every step takes long.
    fn is_elsewhere(&self, whom: &Whom) -> bool {
        let off = (whom.position - self.goal).length();
        whom.is_player() || off > (whom.position - self.position).length() * FOLLOWS
    }

    /// Each has chances of its own.
    pub(super) fn chances(&self, around: &Around) -> Rng {
        let own = u64::from(self.number) << 40;
        Rng::new(Rng::new(around.seed ^ 0x0045_4e45_4d59).next_u64() ^ around.step ^ own)
    }

    /// Where its shots come from.
    pub(super) fn muzzle(&self) -> Vec3 {
        self.position + Vec3::new(0.0, self.kind.eyes * self.height() - BELOW, 0.0)
    }

    /// Whether a friend is between it and a player whom it would shoot at or burn.
    pub(super) fn is_blocked(&self, around: &Around, whom: &Whom) -> bool {
        let Attack { hits, spray, .. } = self.kind.attack;
        if hits.is_none() && spray.is_none() {
            return false;
        }
        self.has_friend_before(around, whom)
    }

    /// Whether what flies straight at somebody would hit one of its own first.
    pub(super) fn has_friend_before(&self, around: &Around, whom: &Whom) -> bool {
        let to = whom.chest - self.muzzle();
        let friends = &around.friends;
        let met = friends.first(self, self.muzzle(), to.normalized(), to.length());
        met.is_some_and(|(who, ..)| !whom.is_number(who) && !friends.is_against(self, who))
    }

    /// What of somebody it can hit from where it holds its gun: their chest, or no more than their head.
    fn aims_at(&self, around: &Around, whom: &Whom) -> Option<Vec3> {
        let from = self.muzzle();
        [whom.chest, whom.eye]
            .into_iter()
            .find(|at| around.level.is_seen_by_enemies(from, *at))
    }

    /// Shoot at a player who can be seen.
    fn shoot(
        &self,
        around: &mut Around,
        whom: &Whom,
        tracer: Option<u8>,
        rng: &mut Rng,
        events: &mut Events,
    ) -> Option<Blow> {
        let trace = |events: &mut Events, from, to| {
            if let Some(round) = tracer {
                events.push(Event::Traced { round, from, to });
            }
        };
        let from = self.muzzle();
        let aim = self.aims_at(around, whom);
        let to = aim.unwrap_or(whom.chest) - from;
        let is_head = aim.is_some_and(|at| at != whom.chest);
        let mut chance = match aim {
            Some(_) => self.good(to.length(), whom),
            None => 0.0,
        };
        if is_head {
            chance *= ONLY_HEAD;
        }
        if whom.velocity.length() > 1.0 {
            chance *= 0.5;
        }
        if (rng.below(100) as f32) < chance {
            // Somebody may have walked into it since.
            let is_caught = (around.friends).is_in_the_way(self, whom, from, to);
            trace(events, from, from + to);
            if is_caught {
                return None;
            }
            let mut blow = self.wound(rng);
            if is_head {
                blow.region = Region::Head;
            }
            return Some(blow);
        }
        let ahead = to.normalized();
        let stray = Stray {
            from,
            ahead,
            near: 1.0,
        };
        let to = self.miss(around, whom, stray, rng, events);
        trace(events, from, to);
        None
    }

    /// How many of a hundred shots hit somebody so far away who stands still: half as many from as
    /// far as it shoots.
    pub(super) fn good(&self, far: f32, whom: &Whom) -> f32 {
        let Attack { hits, reach, .. } = self.kind.attack;
        let far = (far / reach).min(1.0);
        let mut chance = f32::from(hits.unwrap_or(0)) * (1.0 - far * 0.5) * whom.shows;
        chance *= SHAKES[self.broken_arms()];
        if self.heaves() {
            chance *= HEAVES;
        }
        if self.is_shaken() {
            chance *= DAZES;
        }
        chance
    }

    /// How many rounds there are in its gun.
    pub fn left(&self) -> u8 {
        match self.kind.stalks {
            Some(_) => self.stalk.left(),
            None => self.left,
        }
    }

    /// The round that it fired last, if it is said which that was.
    pub(super) fn load(&self) -> Option<Load> {
        self.kind.attack.load(self.left())
    }

    /// The damage that its last shot does, and what armour that gets through.
    pub(super) fn harm(&self) -> (u16, u8) {
        let Attack {
            damage,
            penetration,
            ..
        } = self.kind.attack;
        let load = self.load();
        load.map_or((damage, penetration), |load| {
            (load.damage, load.penetration)
        })
    }

    /// What a shot does that hits.
    pub(super) fn wound(&self, rng: &mut Rng) -> Blow {
        Blow {
            region: match rng.below(12) {
                0 => Region::Head,
                1..=6 => Region::Torso,
                7..=9 => Region::Arms,
                _ => Region::Legs,
            },
            chance: rng.below(100),
            damage: self.harm().0,
            penetration: self.harm().1,
            how: Harm::Shot,
        }
    }

    /// A shot goes past the shoulder, or over the head. Returns where to.
    pub(super) fn miss(
        &self,
        around: &mut Around,
        whom: &Whom,
        stray: Stray,
        rng: &mut Rng,
        events: &mut Events,
    ) -> Vec3 {
        let Stray { from, ahead, near } = stray;
        let side = Vec3::new(-ahead.z, 0.0, ahead.x);
        let aside = 0.05 + rng.below(100) as f32 * 0.0012;
        let wilder = if self.is_shaken() {
            2
        } else {
            self.broken_arms()
        };
        let aside = aside * WILDER[wilder];
        let aside = if rng.below(2) == 0 { aside } else { -aside };
        let up = rng.below(100) as f32 * 0.001;
        let past = (ahead + side * (aside * near) + Vec3::new(0.0, up * near, 0.0)).normalized();
        let hit = around.level.first_hit(from, past);
        let is_caught = (around.friends).hit(self, whom, from, past, (hit.at - from).length());
        if !is_caught && hit.block.is_solid() {
            events.push(Event::Struck { hit });
        }
        hit.at
    }

    /// Of a dead one it does not matter.
    pub(super) fn broken_arms(&self) -> usize {
        match self.is_dead() {
            true => 0,
            false => self.health.broken(Limb::ARMS),
        }
    }

    pub(super) fn blow(&self, how: Harm, rng: &mut Rng) -> Blow {
        // A flame is as hot from a broken arm.
        let left = match how {
            Harm::Blow => WEAKENS[self.broken_arms()],
            _ => 100,
        };
        let limbs = self.kind.attack.limbs.map(u32::from);
        let mut drawn = rng.below(limbs.iter().sum::<u32>().max(1));
        let region = Region::ALL.into_iter().zip(limbs).find(|(_, often)| {
            let is_it = drawn < *often;
            drawn = drawn.saturating_sub(*often);
            is_it
        });
        Blow {
            region: region.map_or(Region::Torso, |(region, _)| region),
            chance: rng.below(100),
            how,
            damage: self.kind.attack.damage * left / 100,
            penetration: self.kind.attack.penetration,
        }
    }

    /// Turn towards a place, as far as it can in one step.
    pub(super) fn turn_to(&mut self, at: Vec3) {
        self.turn_by(at, self.turns());
    }

    /// The same, but by so much at most.
    pub(super) fn turn_by(&mut self, at: Vec3, most: u16) {
        let away = at - self.position;
        let Some(wanted) = Turn::towards(away.x, away.z) else {
            return;
        };
        let turn = i32::from(wanted.0.wrapping_sub(self.facing.0) as i16);
        let most = i32::from(most);
        self.facing = self.facing.turned(turn.clamp(-most, most));
    }

    /// The place that it does not leave, if it has one.
    pub(super) fn home(&self) -> Option<Vec3> {
        self.stalk.post.filter(|_| self.kind.keeps > 0)
    }

    /// Whether somebody there is near enough to its own place to go for.
    pub(super) fn is_at_home(&self, at: Vec3) -> bool {
        let keeps = f32::from(self.kind.keeps);
        self.home().is_none_or(|home| (at - home).length() <= keeps)
    }

    /// Where to go for somebody who is there: to them, or back if that is too far from its own place.
    pub(super) fn within_reach_of_home(&self, at: Vec3) -> Vec3 {
        let home = self.home().filter(|_| !self.is_at_home(at));
        home.unwrap_or(at)
    }

    /// Where to look next: anywhere, but it comes closer to the player with time.
    fn searches(&self, around: &Around, whom: &Whom, rng: &mut Rng) -> Vec3 {
        let paths = &*around.paths;
        if let Some(home) = self.home() {
            let near = f32::from(self.kind.keeps) * STROLLS;
            return paths.anywhere_near(home, near, rng).unwrap_or(home);
        }
        if around.level.arrivals.around.is_none() && self.steps > ENOUGH {
            return whom.position;
        }
        let places = (0..LOOKS_IN).filter_map(|_| match around.level.arrivals.around {
            Some(far) => paths.anywhere_near(whom.position, far, rng),
            None => paths.anywhere(rng),
        });
        let away = |at: &Vec3| (*at - whom.position).length();
        let nearest = places.min_by(|a, b| away(a).total_cmp(&away(b)));
        nearest.unwrap_or(self.position)
    }

    /// Fall if there is nothing under it, and get to where it stands after a step.
    fn settle(&mut self, level: &Level) {
        let body = self.kind.body;
        if !body.is_held(level, self.position) {
            (self.position, _) = body.slide(level, self.position, 1, -FALLS * STEP);
        }
        self.lifted = eased(self.lifted);
    }

    /// Where it goes now on its way to the next place: straight there, or a little to one side
    /// and then to the other, for one that is hard to hit.
    fn swerved(&self) -> Vec3 {
        let mut way = self.next - self.position;
        way.y = 0.0;
        if self.kind.weaves == 0 || self.mood != Mood::Hunting || way.length() < STRAIGHT {
            return self.next;
        }
        let part = (self.steps / SWERVES).fract();
        let (wave, _) = Turn((part * 65536.0) as u16).sin_cos();
        let aside = Turn::default().turned((f32::from(self.kind.weaves) * wave) as i32);
        let (sin, cos) = aside.sin_cos();
        let turned = Vec3::new(way.x * cos - way.z * sin, 0.0, way.x * sin + way.z * cos);
        self.position + turned
    }

    /// Walk towards the goal. Returns whether it is there, or cannot get any nearer.
    pub(super) fn go(&mut self, around: &mut Around, speed: f32, events: &mut Events) -> bool {
        let flat = |v: Vec3| Vec3::new(v.x, 0.0, v.z);
        let left = self.goal - self.position;
        if self.holds_on() {
            self.turn_to(self.goal);
            return false;
        }
        if flat(left).length() < THERE && left.y.abs() < BLOCK_SIZE {
            return true;
        }
        let at_next = flat(self.next - self.position).length() < THERE;
        if at_next || self.since <= 1 || (around.step + u64::from(self.number)) % LOOKS_AGAIN == 0 {
            let straight = self.straight_ahead(around);
            let next =
                straight.or_else(|| around.paths.next(around.level, self.position, self.goal));
            let Some(next) = next else { return true };
            self.next = next;
        }
        let next = self.swerved();
        self.turn_to(next);
        let way = flat(next - self.position);
        // First turn, then go.
        if self.flinching > 0 || !self.is_facing(next) {
            return false;
        }
        let speed = speed * LIMPS[self.health.broken(Limb::LEGS)];
        let step = way.normalized() * (speed * STEP).min(way.length());
        let walks = self.mood == Mood::Roaming || self.mood == Mood::Stalking && self.lurks();
        let stride = match walks {
            true => self.kind.strides[0],
            false => self.strides_at(speed),
        };
        self.walk(around, step, stride, events);
        false
    }

    /// Take a part of a step on foot, and be heard if that is the end of one.
    pub(super) fn walk(&mut self, around: &Around, step: Vec3, stride: f32, events: &mut Events) {
        let before = self.position;
        let body = self.kind.body;
        let along = |axes: &[usize]| {
            let stride = |at, &axis: &usize| body.stride(around.level, at, axis, step[axis]).0;
            axes.iter().fold(before, stride)
        };
        // Down a slope the way can lead past a corner that is too deep. Along an edge it goes on.
        let mut ways = [&[0, 2][..], &[0], &[2]].into_iter().map(along);
        // Whoever has come to a rock that no way leads to has to get down from it.
        let drops = |to: Vec3| {
            let mut down = (1..=DROPS).map(|n| to - Vec3::new(0.0, n as f32 * BLOCK_SIZE, 0.0));
            down.any(|at| body.is_held(around.level, at))
                && around.paths.stands(before, BLOCK_SIZE * 2.0).is_none()
        };
        let there = ways.find(|to| !is_over_an_edge(body, around.level, before, *to) || drops(*to));
        let over = self.over_a_gap(around.level, step);
        self.position = over.or(there).unwrap_or(before);
        self.position = (body.ground(around.level, self.position)).unwrap_or(self.position);
        self.lifted -= self.position.y - before.y;
        let gone = self.position - before;
        let gone = Vec3::new(gone.x, 0.0, gone.z).length();
        let steps = self.steps.floor();
        self.steps += gone / stride;
        if self.steps.floor() > steps {
            let mut under = self.position;
            under.y -= BLOCK_SIZE / 2.0;
            let surface = around.level.surface(under);
            events.push(Event::Enemy {
                who: self.number,
                at: self.position,
                did: Did::Stepped { surface },
            });
            self.hobble(events);
        }
    }

    /// Where it gets over a gap that is narrower than a foot, if a step ends above one. Down a rough slope there
    /// are many, and whoever went around each could come back to the same one for ever.
    fn over_a_gap(&self, level: &Level, step: Vec3) -> Option<Vec3> {
        let (at, body) = (self.position, self.kind.body);
        if !is_over_an_edge(body, level, at, at + step) {
            return None;
        }
        let along = step.normalized();
        let beyond = GAPS.into_iter().map(|far| at + along * far);
        let is_free = |to: &Vec3| !body.is_stuck(level, *to);
        beyond
            .take_while(is_free)
            .find_map(|to| body.ground(level, to))
    }

    /// Take in what a step does to it with both legs broken.
    fn hobble(&mut self, events: &mut Events) {
        if self.health.broken(Limb::LEGS) < Limb::LEGS.len() {
            return;
        }
        let wound = self.health.hobble(HOBBLES);
        let (who, at) = (self.number, self.position);
        match self.players {
            Some(player) => {
                let (weak, how) = (false, Harm::Walking);
                let event = Event::Wounded {
                    who,
                    at,
                    wound,
                    weak,
                    how,
                };
                events.tell(player, event);
            }
            None => events.push(Event::Crossfire {
                who,
                by: who,
                at,
                wound,
            }),
        }
        if wound.killed {
            events.push(self.did(Did::Died));
            self.become_(Mood::Dead);
        }
    }
}

wire!(
    enum Mood {
        Standing,
        Roaming,
        Startled,
        Hunting,
        WindingUp,
        Recovering,
        Dead,
        Spraying,
        Bracing,
        Charging,
        Dazed,
        Searching,
        Stalking,
        Lobbing,
        Calling,
        Quaking,
        Rearing,
        Stamping,
        Loading,
        Throwing,
        Levelling,
        Ducking,
        FallingBack,
        Mending,
        Lowering,
        Dashing,
        Covering,
        Fumbling,
    }
);
