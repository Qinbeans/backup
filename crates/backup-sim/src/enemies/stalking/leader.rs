//! Somebody large whom others guard. Their shells come down behind whatever one hides behind, so
//! that nobody stays there. They need open sky, somebody who was seen or heard lately, and room:
//! whoever gets close is rammed or struck at.

use super::guard::WARY;
use super::{BLOCK_SIZE, Enemy, Mood, Role, Whom};
use crate::enemies::behaviour::{Around, Blow, FUMBLES, GIVES_UP, LUNGES};
use crate::health::Region;
use crate::protocol::{Did, Event, Events, Harm};
use crate::utils::rng::Rng;
use crate::utils::vec3::Vec3;
use crate::wire::wire;

/// Shells that go up in a high arc. Times are in steps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lobs {
    /// How near and how far off somebody is whom it lets one fly at, in metres.
    pub from: f32,
    pub to: f32,
    /// The warning before that, how long one is in the air, and the time until the next.
    pub wind_up: u16,
    pub flies: u16,
    pub every: u16,
    /// How far around it hurts, in metres, and how much right in the middle.
    pub wide: f32,
    pub damage: u16,
    /// How far aside it comes down at most, in metres.
    pub aside: f32,
}

/// One in the air.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Shell {
    to: Vec3,
    /// In steps.
    lands: u16,
}

/// How high the sky has to be open above whoever lets one fly, and from where it is looked for what
/// it comes down on, in metres.
const HIGH: f32 = 30.0;
/// It only goes to where somebody was in the last so many seconds.
const KNOWN: u32 = 8;
/// How much of it is as strong as in the middle, as a part of how far it gets.
const MIDDLE: f32 = 0.25;
/// How long it takes to stand firmly again afterwards, and how long to take another place.
const STEADIES: u16 = 50;
const STAYS: u16 = 300;
/// They hear what the others know every so many steps.
const LOOKS: u64 = 12;

const UP: Vec3 = Vec3::new(0.0, 1.0, 0.0);

impl Shell {
    /// Everything about it as numbers, to compare it by.
    pub fn numbers(&self) -> impl Iterator<Item = u32> + use<> {
        let Self { to, lands } = self;
        let floats = [to.x, to.y, to.z].map(f32::to_bits);
        floats.into_iter().chain([u32::from(*lands)])
    }
}

impl Lobs {
    /// What is left of its damage so far from the middle.
    fn hurts(&self, far: f32) -> u16 {
        let part = 1.0 - (far / self.wide - MIDDLE).max(0.0) / (1.0 - MIDDLE);
        (f32::from(self.damage) * part.max(0.0)) as u16
    }
}

impl Enemy {
    pub(super) fn lead(
        &mut self,
        lobs: &Lobs,
        around: &mut Around,
        whom: &Whom,
        rng: &mut Rng,
        events: &mut Events,
    ) -> Option<Blow> {
        if (around.step + u64::from(self.number)) % LOOKS == 0 {
            self.hear_from_party(around);
        }
        let away = (whom.position - self.position).length();
        match self.mood {
            Mood::Standing | Mood::Roaming if self.stalk.is_fresh(1) => {
                events.push(self.did(Did::Noticed));
                self.become_(Mood::Startled);
            }
            Mood::Standing | Mood::Roaming => self.idle(around, rng, events),
            Mood::Startled => {
                self.turn_to(self.stalk.last);
                if self.since >= self.kind.startled {
                    self.become_(Mood::Searching);
                }
            }
            Mood::Searching | Mood::Hunting => {
                if self.stalk.sees && self.charges(around, whom) {
                    events.push(self.did(Did::WoundUp));
                    self.become_(Mood::Lowering);
                } else if self.stalk.sees && away <= self.kind.attack.reach {
                    self.turn_to(whom.position);
                    if self.is_facing(whom.position) {
                        events.push(self.did(Did::WoundUp));
                        self.become_(Mood::WindingUp);
                    }
                } else if self.can_lob(lobs, around) {
                    events.push(self.did(Did::Braced));
                    self.become_(Mood::Bracing);
                } else if self.stalk.sees && away < lobs.from && self.may_go(around, whom.position)
                {
                    self.goal = whom.position;
                    if self.mood != Mood::Hunting {
                        self.become_(Mood::Hunting);
                    }
                    self.go(around, self.kind.hunts, events);
                } else if self.mood == Mood::Searching {
                    self.turn_to(self.stalk.last);
                    if !self.stalk.is_fresh(WARY) {
                        self.become_(Mood::Standing);
                    } else if self.since > STAYS {
                        self.spread(around, rng);
                    }
                } else if self.go(around, self.kind.hunts, events) || self.since > GIVES_UP {
                    self.become_(Mood::Searching);
                }
            }
            Mood::Bracing => {
                self.turn_to(self.stalk.last);
                if self.since >= lobs.wind_up {
                    self.lob(lobs, around, rng, events);
                    self.rests = lobs.every;
                    self.become_(Mood::Lobbing);
                }
            }
            Mood::Lowering | Mood::Charging | Mood::Dazed => {
                let Some(charge) = self.kind.attack.charge else {
                    self.become_(Mood::Searching);
                    return None;
                };
                match self.mood {
                    Mood::Charging => return self.charge(&charge, around, whom, events),
                    Mood::Lowering => {
                        self.turn_to(whom.position);
                        if self.since >= charge.wind_up {
                            events.push(self.did(Did::Charged));
                            self.rests = charge.every;
                            self.become_(Mood::Charging);
                        }
                    }
                    _ if self.since >= charge.dazed => self.become_(Mood::Searching),
                    _ => {}
                }
            }
            Mood::Lobbing if self.since >= STEADIES => self.become_(Mood::Searching),
            Mood::Lobbing => {}
            Mood::WindingUp => {
                self.turn_to(whom.position);
                if self.since >= self.kind.attack.wind_up {
                    events.push(self.did(Did::Swung));
                    self.become_(Mood::Recovering);
                    let lands = away <= self.kind.attack.reach + LUNGES
                        && self.sees(around, whom)
                        && !(self.shakes() && rng.below(100) < FUMBLES[self.broken_arms()]);
                    return lands.then(|| self.blow(Harm::Blow, rng));
                }
            }
            Mood::Recovering => {
                if self.since >= self.kind.attack.recover {
                    self.become_(Mood::Searching);
                }
            }
            _ => self.become_(Mood::Standing),
        }
        None
    }

    /// Whether it lets a shell fly at where somebody was: not at its own people, nor from under a
    /// roof.
    fn can_lob(&self, lobs: &Lobs, around: &Around) -> bool {
        let last = self.stalk.last;
        let far = (last - self.position).length();
        let others = around.friends.all.iter().flatten();
        let mut own = others.filter(|one| !one.is_dead() && one.kind.faction == self.kind.faction);
        self.rests == 0
            && self.stalk.shell.is_none()
            && self.stalk.is_fresh(KNOWN)
            && (lobs.from..=lobs.to).contains(&far)
            && own.all(|one| (one.position - last).length() > lobs.wide + lobs.aside)
            && around.level.is_open(self.eye(), self.eye() + UP * HIGH)
    }

    fn lob(&mut self, lobs: &Lobs, around: &Around, rng: &mut Rng, events: &mut Events) {
        let mut aside = || (rng.below(201) as f32 / 100.0 - 1.0) * lobs.aside;
        let meant = self.stalk.last + Vec3::new(aside(), 0.0, aside());
        // A roof stops it, and so does a tree.
        let hit = (around.level).first_hit(meant + UP * HIGH, UP * -1.0);
        let to = match hit.block.is_solid() {
            true => hit.at + UP * (BLOCK_SIZE / 4.0),
            false => meant,
        };
        let flies = lobs.flies;
        self.stalk.shell = Some(Shell { to, lands: flies });
        self.since_shot = 0;
        let (who, from) = (self.number, self.muzzle());
        events.push(Event::Lobbed {
            who,
            from,
            to,
            flies,
        });
    }

    /// Let a step pass for what is in the air, and hurt whoever is near where it comes down.
    pub(in crate::enemies) fn shell_flies(&mut self, around: &mut Around, events: &mut Events) {
        let Some(shell) = &mut self.stalk.shell else {
            return;
        };
        shell.lands = shell.lands.saturating_sub(1);
        if shell.lands > 0 {
            return;
        }
        let at = shell.to;
        self.stalk.shell = None;
        let role = self.kind.stalks.map(|stalks| stalks.role);
        let Some(Role::Leader { lobs, .. }) = role else {
            return;
        };
        events.push(Event::Burst {
            who: self.number,
            at,
        });
        let level = around.level;
        // Whoever has a wall or a rock between that and themselves is fine.
        let hurts = |chest: Vec3| match level.is_open(at + UP * 0.3, chest) {
            true => lobs.hurts((chest - at).length()),
            false => 0,
        };
        let mut rng = self.chances(around);
        for player in around.players.iter().flatten().filter(|one| !one.is_dead) {
            let damage = hurts(player.chest);
            if damage > 0 {
                let blow = Blow {
                    region: match rng.below(3) {
                        0 => Region::Torso,
                        1 => Region::Arms,
                        _ => Region::Legs,
                    },
                    chance: rng.below(100),
                    damage,
                    penetration: self.kind.attack.penetration,
                    how: Harm::Blast,
                };
                around.friends.burnt.push((player.foe, blow));
            }
        }
        for (who, one) in around.friends.all.iter().enumerate() {
            let one = one.as_ref().filter(|one| !one.is_dead());
            let Some(one) = one else { continue };
            let damage = hurts(one.middle());
            if damage > 0 {
                let struck = self.blasts(who, one, at, damage);
                around.friends.struck.push(struck);
            }
        }
    }
}

wire!(struct Lobs { from, to, wind_up, flies, every, wide, damage, aside });
