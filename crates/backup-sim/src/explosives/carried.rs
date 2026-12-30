//! The grenades that somebody has with them, and one of them in the hand.

use super::blast::Burst;
use crate::STEP_RATE;
use crate::protocol::{Command, Event, Why};
use crate::wire::wire;

/// How many kinds of grenades there can be.
pub const GRENADES: usize = 8;

/// What the rules have to know about one kind. Times are in steps.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Grenade {
    /// Its number among them.
    pub kind: u8,
    pub burst: Burst,
    /// How long it takes to go off once its lever is gone.
    pub fuse: u16,
    /// If it goes off as soon as it hits something: how long after it was thrown it begins to. 0 if it
    /// does not.
    pub wakes: u16,
    /// How fast it leaves the hand of somebody who throws it as far as they can, in decimetres a
    /// second.
    pub speed: u16,
}

/// Steps to get one out and pull its pin.
pub const PULLS: u16 = 42;
/// Steps of the throw, and the one in which it leaves the hand.
pub const THROWS: u16 = 34;
const LEAVES: u16 = 12;
/// Whoever lets go of the key before so many steps throws gently.
const TAPS: u16 = 14;
/// Steps in which a gun is put down first, and taken up again at the end.
const LOWERS: u16 = (STEP_RATE / 5) as u16;

/// How it is with its fuse.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Cooking {
    /// The pin is still in it, or the lever still held down.
    #[default]
    No,
    /// The lever is gone, and it goes off after so many steps.
    For(u16),
}

/// One that is in the hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Throwing {
    pub kind: u8,
    /// Steps since it was taken out, up to [`PULLS`].
    pub pulled: u16,
    /// Steps since the arm came forward, up to [`THROWS`].
    pub thrown: u16,
    pub is_far: bool,
    /// The key is not held any more.
    pub let_go: bool,
    pub cooking: Cooking,
}

/// What leaves the hand.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Hand {
    pub grenade: Grenade,
    /// Steps until it goes off.
    pub left: u16,
    pub is_far: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Grenades {
    /// By their numbers.
    kinds: [Option<Grenade>; GRENADES],
    left: [u8; GRENADES],
    /// The number of the one that is thrown next.
    chosen: u8,
    throwing: Option<Throwing>,
    /// Whether the keys were held in the last step: to throw, for another kind, the trigger and the one
    /// to aim.
    held: bool,
    choosing: bool,
    firing: bool,
    aiming: bool,
    /// How many have been thrown in all.
    count: u16,
}

/// Whether a key is held that was not in the step before.
fn is_new(held: &mut bool, now: bool) -> bool {
    let was = std::mem::replace(held, now);
    now && !was
}

impl Throwing {
    /// How far a gun is out of the way, from 0 to 1.
    pub fn lowered(&self) -> f32 {
        let left = match self.thrown {
            0 => LOWERS,
            thrown => THROWS.saturating_sub(thrown),
        };
        f32::from(self.pulled.min(left).min(LOWERS)) / f32::from(LOWERS)
    }

    /// Whether it is still in the hand.
    pub fn is_held(&self) -> bool {
        self.thrown < LEAVES
    }

    /// Whether its pin is out.
    pub fn is_pulled(&self) -> bool {
        self.pulled >= PULLS
    }
}

impl Grenades {
    /// What there is of each, by their numbers.
    pub fn new(kinds: [Option<Grenade>; GRENADES], left: [u8; GRENADES]) -> Self {
        let mut all = Self {
            kinds,
            left,
            ..Self::default()
        };
        all.settle();
        all
    }

    pub fn left(&self, kind: u8) -> u8 {
        self.left.get(usize::from(kind)).copied().unwrap_or(0)
    }

    /// What there is of each.
    pub fn all(&self) -> [u8; GRENADES] {
        self.left
    }

    /// The number of the one that is thrown next, if there is any.
    pub fn chosen(&self) -> Option<u8> {
        (self.left(self.chosen) > 0).then_some(self.chosen)
    }

    pub fn throwing(&self) -> Option<Throwing> {
        self.throwing
    }

    /// The number of the one that is in the hand and has not left it.
    pub fn held(&self) -> Option<u8> {
        let held = self.throwing.filter(Throwing::is_held);
        held.map(|throwing| throwing.kind)
    }

    /// From now on there are so many of each. The one in the hand is one of them until it leaves it.
    pub(crate) fn restock(&mut self, left: [u8; GRENADES]) {
        self.left = left;
        if let Some(throwing) = self.throwing.as_ref().filter(|one| one.is_held()) {
            let held = &mut self.left[usize::from(throwing.kind) % GRENADES];
            // It cannot be put away with its pin out.
            *held = (*held).max(1);
        }
        self.settle();
    }

    /// Another kind if there is none left of the one that was chosen.
    fn settle(&mut self) {
        if self.left(self.chosen) == 0 {
            self.choose_next();
        }
    }

    fn choose_next(&mut self) {
        let next = (1..=GRENADES).map(|by| (usize::from(self.chosen) + by) % GRENADES);
        let mut next = next.filter(|kind| self.left[*kind] > 0 && self.kinds[*kind].is_some());
        if let Some(next) = next.next() {
            self.chosen = next as u8;
        }
    }

    /// Whether both hands are needed for it.
    pub(crate) fn is_busy(&self) -> bool {
        self.throwing.is_some()
    }

    /// Let a step pass. `can` is whether the hands are free for it. Returns what leaves the hand.
    pub(crate) fn step(
        &mut self,
        command: &Command,
        can: bool,
        events: &mut Vec<Event>,
    ) -> Option<Hand> {
        let presses = is_new(&mut self.held, command.throw);
        let chooses = is_new(&mut self.choosing, command.choose);
        let fires = is_new(&mut self.firing, command.fire);
        let aims = is_new(&mut self.aiming, command.aiming);
        if chooses && self.throwing.is_none() {
            self.choose_next();
            events.push(match self.chosen() {
                Some(kind) => Event::GrenadeChosen {
                    kind,
                    left: self.left(kind),
                },
                None => Event::Refused {
                    why: Why::NoGrenades,
                },
            });
        }
        if presses && self.throwing.is_none() && can {
            match self.chosen() {
                Some(kind) => {
                    self.throwing = Some(Throwing {
                        kind,
                        pulled: 0,
                        thrown: 0,
                        is_far: false,
                        let_go: false,
                        cooking: Cooking::No,
                    });
                }
                None => events.push(Event::Refused {
                    why: Why::NoGrenades,
                }),
            }
        }
        let throwing = self.throwing.as_mut()?;
        let grenade = self.kinds[usize::from(throwing.kind) % GRENADES]?;
        if let Cooking::For(left) = &mut throwing.cooking {
            *left = left.saturating_sub(1);
            if *left == 0 {
                // It has been held for too long.
                self.throwing = None;
                return Some(self.leaves(grenade, 0, false));
            }
        }
        if throwing.thrown > 0 {
            throwing.thrown += 1;
            if throwing.thrown >= THROWS {
                self.throwing = None;
                self.settle();
                return None;
            }
            if throwing.thrown == LEAVES {
                let left = match std::mem::take(&mut throwing.cooking) {
                    Cooking::No => grenade.fuse,
                    Cooking::For(left) => left,
                };
                let is_far = throwing.is_far;
                let kind = throwing.kind;
                events.push(Event::Thrown { kind, is_far });
                return Some(self.leaves(grenade, left, is_far));
            }
            return None;
        }
        if !command.throw && !throwing.let_go {
            throwing.let_go = true;
            throwing.is_far = throwing.pulled >= TAPS;
        }
        if throwing.pulled < PULLS {
            throwing.pulled += 1;
            if throwing.pulled == PULLS {
                let kind = throwing.kind;
                events.push(Event::Pinned { kind });
            }
            return None;
        }
        if throwing.let_go {
            throwing.thrown = 1;
        } else if aims && throwing.cooking == Cooking::No {
            // The pin goes back in.
            events.push(Event::Unpinned {
                kind: throwing.kind,
            });
            self.throwing = None;
        } else if fires && grenade.wakes == 0 && throwing.cooking == Cooking::No {
            throwing.cooking = Cooking::For(grenade.fuse);
            events.push(Event::Cooks {
                kind: throwing.kind,
            });
        }
        None
    }

    fn leaves(&mut self, grenade: Grenade, left: u16, is_far: bool) -> Hand {
        let own = &mut self.left[usize::from(grenade.kind) % GRENADES];
        *own = own.saturating_sub(1);
        self.count = self.count.wrapping_add(1);
        Hand {
            grenade,
            left,
            is_far,
        }
    }

    /// What falls out of the hand of somebody who has just died: the lever is gone then.
    pub(crate) fn drops(&mut self) -> Option<Hand> {
        let throwing = self.throwing.take()?;
        let grenade = self.kinds[usize::from(throwing.kind) % GRENADES]?;
        let is_live = throwing.is_pulled() && throwing.is_held();
        is_live.then(|| {
            let left = match throwing.cooking {
                Cooking::No => grenade.fuse,
                Cooking::For(left) => left,
            };
            self.leaves(grenade, left, false)
        })
    }

    /// How many have been thrown in all, to tell them apart.
    pub(crate) fn count(&self) -> u16 {
        self.count
    }

    /// The same as others get to know them: only the one in the hand.
    pub(crate) fn as_seen(&self) -> Self {
        Self {
            left: [0; GRENADES],
            chosen: 0,
            ..*self
        }
    }

    pub(crate) fn numbers(&self) -> impl Iterator<Item = u32> + use<> {
        let Self {
            kinds: _,
            left,
            chosen,
            throwing,
            held,
            choosing,
            firing,
            aiming,
            count,
        } = *self;
        let own = throwing.map_or([0; 4], |one| {
            let cooking = match one.cooking {
                Cooking::No => 0,
                Cooking::For(left) => 1 << 16 | u32::from(left),
            };
            let is = u32::from(one.is_far) << 1 | u32::from(one.let_go);
            [
                1 << 16 | u32::from(one.kind),
                u32::from(one.pulled) << 16 | u32::from(one.thrown),
                cooking,
                is,
            ]
        });
        let keys = [held, choosing, firing, aiming].map(u32::from);
        left.map(u32::from)
            .into_iter()
            .chain([u32::from(chosen) << 16 | u32::from(count)])
            .chain([keys[0] | keys[1] << 1 | keys[2] << 2 | keys[3] << 3])
            .chain(own)
    }
}

wire!(struct Grenade { kind, burst, fuse, wakes, speed });
wire!(
    enum Cooking {
        No,
        For(left),
    }
);
wire!(struct Throwing { kind, pulled, thrown, is_far, let_go, cooking });
wire!(struct Grenades { kinds, left, chosen, throwing, held, choosing, firing, aiming, count });
