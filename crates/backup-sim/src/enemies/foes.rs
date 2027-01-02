//! Whom an enemy is after: a player, or somebody of another faction. Everything else that it does
//! works on a [`Whom`], and does not ask who that is.

use super::behaviour::{Around, CHEST, REMEMBERS};
use super::players::Another;
use super::{Enemy, Mood, Role};
use crate::party::Member;
use crate::protocol::{Did, Events};
use crate::utils::rng::Rng;
use crate::utils::vec3::Vec3;
use crate::wire::wire;

/// Those who stand together. Whoever belongs to none is only after the player, but hits back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Faction {
    Bandits,
    Raiders,
    Hunters,
    Solenya,
}

/// Whom one enemy is after.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Foe {
    /// The one with this number. It need not know anything of them.
    Player(u8),
    /// The one with this number, who has had so many there before them.
    Enemy { who: u8, before: u16 },
}

impl Default for Foe {
    fn default() -> Self {
        Self::Player(0)
    }
}

/// Whoever somebody is after, as far as that matters to them.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Whom {
    pub foe: Foe,
    /// Between the feet.
    pub position: Vec3,
    pub eye: Vec3,
    /// What is aimed at.
    pub chest: Vec3,
    pub velocity: Vec3,
    /// How much of them there is to see and to hit, up to 1, and how much further off a light
    /// shows them.
    pub shows: f32,
    pub seen: f32,
    pub grunts: bool,
    /// Whether they load, or treat a wound, and so do not shoot back.
    pub is_busy: bool,
    pub is_dead: bool,
    /// Nobody is dead before they know that somebody shoots, if this is a player who is not hurt.
    pub is_spared: bool,
    /// If they have fired just now: how far off that is heard, and whether it is hard to say from
    /// where.
    pub fired: Option<(u8, bool)>,
}

/// They look round for others every so many steps.
pub(super) const LOOKS: u64 = 6;
/// So many steps they stay with whomever they have turned on, unless the player hits them.
pub(super) const HOLDS: u16 = 90;
/// After so many steps whoever does not hunt gives up on somebody, as there may be no way to them.
/// Whoever has given up, or has turned on the player, stays with the player for so many.
const TIRES: u16 = 60 * 25;
const LEAVES_ALONE: u16 = 60 * 10;
/// Somebody else has to be this much nearer to be worth turning round for.
pub(super) const NEARER: f32 = 0.5;
/// Whoever is in a fight notices the player at once when they are as near as this, in metres.
const UNDER_THE_NOSE: f32 = 4.0;
/// Further off, one of so many looks finds them. With how often they look the other way, that takes
/// around 15 seconds.
const FINDS: u32 = 60;
/// Whoever hunts keeps an eye on the hills meanwhile.
const HUNTERS_FIND: u32 = 15;
/// How many of a hundred turn round for a shot of the player's meanwhile.
const TURNS: u32 = 12;
/// For so many seconds whoever hunts keeps to what they have learned.
pub(super) const KEEPS: u32 = 10;

impl Whom {
    /// The player with this number. Whoever has left is as good as dead.
    pub fn player(who: u8, member: &Member) -> Self {
        let player = &member.player;
        Self {
            foe: Foe::Player(who),
            position: player.position,
            eye: player.eye(),
            chest: player.position + Vec3::new(0.0, player.eyes * CHEST, 0.0),
            velocity: player.velocity,
            shows: player.shows(),
            seen: player.hands.seen(),
            grunts: player.grunts(),
            is_busy: player.hands.is_loading() || player.treating.is_some(),
            is_dead: !member.is_there(),
            is_spared: player.health.is_whole(),
            // What the player does is in the events of the step.
            fired: None,
        }
    }
}

impl From<&Enemy> for Whom {
    fn from(enemy: &Enemy) -> Self {
        let attack = enemy.kind.attack;
        Self {
            foe: enemy.as_foe(),
            position: enemy.position,
            eye: enemy.eye(),
            chest: enemy.position + Vec3::new(0.0, enemy.kind.eyes * CHEST, 0.0),
            velocity: enemy.velocity,
            shows: 1.0,
            seen: 1.0,
            grunts: enemy.grunts(),
            is_busy: false,
            is_dead: enemy.is_dead(),
            is_spared: false,
            // Everybody gets to know of it once, whoever of them acts first.
            fired: (enemy.since_shot == 0).then_some((attack.noise, attack.is_muffled)),
        }
    }
}

impl Whom {
    pub fn is_player(&self) -> bool {
        self.foe.is_player()
    }
}

impl Enemy {
    /// The same, but it goes for somebody of another faction first, as fast as it hunts.
    pub(crate) fn sent_against(mut self, other: &Self) -> Self {
        (self.foe, self.held) = (other.as_foe(), 0);
        self.goal = other.position;
        self.stalk = self.stalk.sent_to(other.position);
        self.mood = Mood::Hunting;
        self
    }

    /// Whom it is after.
    pub fn foe(&self) -> Foe {
        self.foe
    }

    pub(crate) fn as_foe(&self) -> Foe {
        Foe::Enemy {
            who: self.number,
            before: self.before,
        }
    }

    /// Whether it attacks somebody like that as soon as it sees them.
    pub(crate) fn is_against(&self, other: &Self) -> bool {
        let both = self.kind.faction.zip(other.kind.faction);
        both.is_some_and(|(own, other)| own != other)
    }

    /// Whether it is after an animal.
    fn hunts_game(&self, all: &[Option<Enemy>]) -> bool {
        find(all, self.foe).is_some_and(Self::is_game)
    }

    /// Whether it would hunt an animal like that.
    fn is_hunter_of(&self, other: &Self) -> bool {
        let is_hunter = (self.kind.stalks).is_some_and(|stalks| stalks.role == Role::Hunter);
        is_hunter && other.is_game()
    }

    /// Decide whom it is after from now on.
    pub(super) fn choose(&mut self, around: &Around, rng: &mut Rng, events: &mut Events) -> Whom {
        self.held = self.held.saturating_add(1);
        let all = around.friends.all;
        if !self.foe.is_player() && !find(all, self.foe).is_some_and(|one| !one.is_dead()) {
            self.let_go(around);
        }
        if let Some(by) = self.struck_by.take().filter(|by| *by != self.foe) {
            self.is_struck(by, around, events);
        } else if !self.is_committed() {
            if let Some((whom, is_sure)) = self.finds_another(around, rng, events) {
                self.turn_on(&whom, is_sure, events);
            } else if self.has_lost_them() {
                self.let_go(around);
            } else if !self.foe.is_player() && self.tires() {
                self.let_go(around);
                self.held = 0;
            } else {
                match self.finds_player(around, events) {
                    Some(Another::New(whom)) => self.begin_with(&whom),
                    Some(Another::Better(whom)) => self.turn_on(&whom, true, events),
                    None => {}
                }
            }
        }
        self.whom(around)
    }

    /// The one it is after, as they are now.
    pub(super) fn whom(&self, around: &Around) -> Whom {
        match self.foe {
            Foe::Player(who) => around.player(who),
            Foe::Enemy { .. } => {
                let one = find(around.friends.all, self.foe);
                one.map_or_else(|| around.nearest_player(self.position), Whom::from)
            }
        }
    }

    /// Somebody else than it is after has hit it.
    fn is_struck(&mut self, by: Foe, around: &Around, events: &mut Events) {
        // Of two players it does not turn to and fro between them with every shot.
        let is_busy =
            self.foe.is_player() && self.held < HOLDS && self.sees(around, &self.whom(around));
        let whom = match by {
            Foe::Player(who) => (!is_busy).then(|| around.player(who)),
            Foe::Enemy { .. } => find(around.friends.all, by)
                .filter(|one| !one.is_dead() && self.held >= HOLDS)
                .filter(|one| self.kind.faction != one.kind.faction)
                .map(Whom::from),
        };
        match whom {
            Some(whom) => self.turn_on(&whom, true, events),
            // It was no more than bad luck, and says nothing about where the player is.
            None if self.kind.stalks.is_some() => self.knows = 0,
            None => {}
        }
    }

    /// In the middle of something that it does not break off.
    fn is_committed(&self) -> bool {
        matches!(
            self.mood,
            Mood::WindingUp
                | Mood::Spraying
                | Mood::Bracing
                | Mood::Quaking
                | Mood::Rearing
                | Mood::Stamping
                | Mood::Charging
                | Mood::Dazed
                | Mood::Lobbing
                | Mood::Calling
                | Mood::Throwing
                | Mood::Levelling
                | Mood::FallingBack
                | Mood::Mending
                | Mood::Lowering
                | Mood::Dashing
                | Mood::Covering
                | Mood::Fumbling
        )
    }

    /// Somebody whom it would rather be after, and whether it is sure of where they are.
    fn finds_another(
        &self,
        around: &Around,
        rng: &mut Rng,
        events: &Events,
    ) -> Option<(Whom, bool)> {
        let is_time = (around.step + u64::from(self.number)) % LOOKS == 0;
        let away = |whom: &Whom| (whom.position - self.position).length();
        let is_after_player = self.foe.is_player();
        for player in around.living().filter(|_| !is_after_player) {
            if self.hears_shot(player, events).is_some() && rng.below(100) < TURNS {
                return Some((*player, false));
            }
            if is_time && self.sees(around, player) {
                let finds = match self.kind.stalks {
                    Some(_) => HUNTERS_FIND,
                    None => FINDS,
                };
                let is_found = away(player) < UNDER_THE_NOSE
                    || self.hunts_game(around.friends.all)
                    || rng.below(finds) == 0;
                if is_found {
                    return Some((*player, true));
                }
            }
        }
        // All that comes after the last wave is for the player.
        let has_trail = self.kind.stalks.is_some() && self.stalk.is_fresh(KEEPS);
        let is_left_alone = is_after_player && (self.held < LEAVES_ALONE || has_trail);
        if self.is_flood || is_left_alone || self.kind.faction.is_none() {
            return None;
        }
        let all = around.friends.all.iter().flatten();
        let mut others = all.filter(|one| {
            !one.is_dead()
                && (self.is_against(one) || self.is_hunter_of(one))
                && self.foe != one.as_foe()
                && self.is_bothered_by(one)
        });
        if self.is_idle() {
            let heard = others.clone().find_map(|one| {
                let whom = Whom::from(one);
                self.hears_shot(&whom, events).map(|_| whom)
            });
            if heard.is_some_and(|_| !self.sees(around, &self.whom(around))) {
                return heard.map(|whom| (whom, false));
            }
        }
        if !is_time || self.held < HOLDS && !is_after_player {
            return None;
        }
        // One of them at a time, as looking so far takes long.
        let in_sight = |one: &&Enemy| (one.position - self.position).length() <= self.kind.sees;
        let count = others.clone().filter(in_sight).count() as u64;
        let nth = (around.step / LOOKS + u64::from(self.number)) % count.max(1);
        let whom = Whom::from(others.by_ref().filter(in_sight).nth(nth as usize)?);
        if !self.sees(around, &whom) {
            return None;
        }
        let now = self.whom(around);
        // People come before animals.
        let has_game = self.hunts_game(around.friends.all);
        let is_game = find(around.friends.all, whom.foe).is_some_and(Self::is_game);
        let is_better = match (has_game, is_game) {
            (true, false) => true,
            (false, true) if !self.is_idle() => false,
            _ => away(&whom) < away(&now) * NEARER || !self.sees(around, &now),
        };
        is_better.then_some((whom, true))
    }

    /// Whether nothing keeps it from going after somebody whom it only hears.
    fn is_idle(&self) -> bool {
        let is_calm = matches!(self.mood, Mood::Standing | Mood::Roaming | Mood::Searching);
        self.foe.is_player()
            && match self.kind.stalks {
                Some(_) => is_calm && !self.stalk.is_fresh(KEEPS),
                None => is_calm || self.knows == 0 || self.kind.tracks,
            }
    }

    /// It is after somebody of whom it knows nothing any more.
    fn has_lost_them(&self) -> bool {
        !self.foe.is_player()
            && matches!(self.mood, Mood::Standing | Mood::Roaming)
            && match self.kind.stalks {
                Some(_) => !self.stalk.is_fresh(KEEPS) && !self.stalk.knows(),
                None => self.knows == 0,
            }
    }

    fn tires(&self) -> bool {
        self.kind.stalks.is_none() && self.held >= TIRES
    }

    /// Be after them from now on.
    pub(super) fn turn_on(&mut self, whom: &Whom, is_sure: bool, events: &mut Events) {
        (self.foe, self.held) = (whom.foe, 0);
        if self.kind.stalks.is_some() {
            return self.stalk.turn_to(whom.position);
        }
        self.goal = whom.position;
        self.knows = REMEMBERS;
        match self.mood {
            Mood::Standing | Mood::Roaming => {
                events.push(self.did(Did::Noticed));
                self.become_(Mood::Startled);
            }
            Mood::WindingUp if is_sure => self.become_(Mood::Hunting),
            // They have to be seen for all of it.
            Mood::Calling => self.become_(Mood::Hunting),
            _ => {}
        }
    }

    /// Be after nobody but the nearest player again, of whom it knows nothing now.
    fn let_go(&mut self, around: &Around) {
        let player = around.nearest_player(self.position);
        (self.foe, self.held) = (player.foe, LEAVES_ALONE);
        self.knows = 0;
        self.stalk.forget();
        if !self.is_flood && self.mood != Mood::Recovering {
            self.become_(Mood::Standing);
        }
    }
}

/// The one who is meant, if they are still there.
fn find(all: &[Option<Enemy>], foe: Foe) -> Option<&Enemy> {
    let Foe::Enemy { who, before } = foe else {
        return None;
    };
    let one = all.get(usize::from(who))?.as_ref()?;
    (one.before == before).then_some(one)
}

impl Foe {
    pub fn is_player(self) -> bool {
        matches!(self, Self::Player(_))
    }

    /// As a number, to compare it by.
    pub(crate) fn number(self) -> u32 {
        match self {
            Self::Player(0) => 0,
            // No enemy has had so many before them.
            Self::Player(who) => u32::MAX - u32::from(who),
            Self::Enemy { who, before } => (u32::from(before) << 9 | u32::from(who)) + 1,
        }
    }
}

wire!(
    enum Faction {
        Bandits,
        Raiders,
        Hunters,
        Solenya,
    }
);
wire!(enum Foe { Player(who), Enemy { who, before } });
