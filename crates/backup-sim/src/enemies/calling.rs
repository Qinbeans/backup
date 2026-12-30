//! Whoever calls others to where they see a player: first there is a sign that they are about to, and whoever
//! gets out of their sight or destroys them before the end of it is not betrayed. The others learn of a
//! place, as if they had heard something there, and still have to find somebody for themselves.

use super::behaviour::Around;
use super::{Enemy, Faction, Foe, Mood, Whom};
use crate::protocol::{Did, Events};
use crate::utils::vec3::Vec3;
use crate::wire::wire;

/// How somebody calls others. Times are in steps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Calls {
    /// Whom. It is only ever one side, as the others would fight it.
    pub side: Faction,
    /// How far off they hear it, in metres, whatever is in between.
    pub within: f32,
    /// How long it has to see somebody for that, and how long until it can do so again.
    pub takes: u16,
    pub every: u16,
}

/// Somebody has called: this player was seen there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Call {
    how: Calls,
    from: Vec3,
    whom: u8,
    at: Vec3,
}

impl Enemy {
    /// Whether it begins to call others now to this player, whom it sees.
    pub(super) fn is_to_call(&self, whom: &Whom) -> bool {
        self.kind.calls.is_some() && self.rests == 0 && whom.is_player() && !self.is_flood
    }

    pub(super) fn begins_to_call(&mut self, events: &mut Events) {
        // Broken off it takes as long again until the next one.
        self.rests = self.kind.calls.map_or(0, |calls| calls.takes);
        events.push(self.did(Did::Signalled));
        self.become_(Mood::Calling);
    }

    /// One step of that. It stands still, and keeps its eye on them.
    pub(super) fn call(
        &mut self,
        around: &mut Around,
        whom: &Whom,
        sees: bool,
        events: &mut Events,
    ) {
        let (Some(how), Foe::Player(who), true) = (self.kind.calls, whom.foe, sees) else {
            return self.become_(Mood::Hunting);
        };
        self.turn_to(whom.position);
        if self.since < how.takes {
            return;
        }
        self.rests = how.every;
        around.friends.calls.push(Call {
            how,
            from: self.position,
            whom: who,
            at: whom.position,
        });
        events.push(self.did(Did::Called));
        self.become_(Mood::Hunting);
    }

    /// Go and look there, if it is one of those who are called and not busy. Whoever knows where the
    /// player is learns nothing from it.
    pub(crate) fn answer(&mut self, call: &Call, events: &mut Events) {
        let is_called = self.kind.faction == Some(call.how.side)
            && (self.position - call.from).length() <= call.how.within;
        let is_told = self.is_flood || self.kind.tracks;
        if !is_called || is_told || self.is_dead() || !self.foe.is_player() {
            return;
        }
        if self.kind.stalks.is_some() {
            if !self.stalk.sees {
                self.foe = Foe::Player(call.whom);
                self.stalk.wonder(call.at);
            }
            return;
        }
        let is_idle = matches!(self.mood, Mood::Standing | Mood::Roaming);
        let is_free = is_idle || matches!(self.mood, Mood::Startled | Mood::Hunting);
        if self.kind.flees.is_some() || self.knows > 0 || !is_free {
            return;
        }
        // It still knows nothing of the player, or it would go to where they are by now.
        (self.foe, self.goal) = (Foe::Player(call.whom), call.at);
        if is_idle {
            events.push(self.did(Did::Noticed));
            self.become_(Mood::Startled);
        }
    }
}

wire!(struct Calls { side, within, takes, every });
