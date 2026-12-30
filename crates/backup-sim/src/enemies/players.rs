//! Which of several players an enemy is after. Whoever is alone in a raid is always the one.
//!
//! Each enemy has one player on its mind from the beginning, for whom it came. While it knows
//! nothing of them it goes for whoever it notices first. In a fight it stays with one, unless
//! another one hits it, is much nearer, or is in sight when that one is not.

use super::behaviour::Around;
use super::foes::{HOLDS, KEEPS, LOOKS, NEARER};
use super::{Enemy, Foe, Whom};
use crate::protocol::Events;
use crate::utils::vec3::Vec3;

/// Another player, and what an enemy makes of them.
pub(super) enum Another {
    /// It has nobody else, and gets to know of this one as it would have of the first.
    New(Whom),
    /// They are worth turning round for.
    Better(Whom),
}

impl Around<'_> {
    /// All who are alive and there.
    pub fn living(&self) -> impl Iterator<Item = &Whom> + Clone {
        self.players.iter().flatten().filter(|whom| !whom.is_dead)
    }

    /// The player with this number, and whatever has become of them. Everybody whom an enemy is after
    /// was there once.
    pub fn player(&self, who: u8) -> Whom {
        let one = self.players.get(usize::from(who)).copied().flatten();
        one.or(self.players[0]).unwrap_or_default()
    }

    /// The nearest player to a place, and the first one if nobody is alive.
    pub fn nearest_player(&self, to: Vec3) -> Whom {
        nearest(self.living(), to).unwrap_or_else(|| self.player(0))
    }
}

fn nearest<'a>(all: impl Iterator<Item = &'a Whom>, to: Vec3) -> Option<Whom> {
    let away = |whom: &Whom| (whom.position - to).length();
    all.min_by(|a, b| away(a).total_cmp(&away(b))).copied()
}

impl Enemy {
    /// The same, but it came for the player with this number.
    pub(crate) fn sent_for(self, who: u8) -> Self {
        let foe = Foe::Player(who);
        Self { foe, ..self }
    }

    /// Another player than the one it is after, if it would rather go for them.
    pub(super) fn finds_player(&self, around: &Around, events: &Events) -> Option<Another> {
        let Foe::Player(who) = self.foe else {
            return None;
        };
        let mut others = around.living().filter(|whom| whom.foe != self.foe);
        others.clone().next()?;
        let now = around.player(who);
        let away = |whom: &Whom| (whom.position - self.position).length();
        if now.is_dead {
            // Those whom it sees come first.
            let seen = others.clone().filter(|whom| self.sees(around, whom));
            let next = nearest(seen, self.position);
            return next.or(nearest(others, self.position)).map(Another::New);
        }
        if self.lurks() && self.stalk.is_fresh(KEEPS) {
            return self.finds_loner(around);
        }
        let is_time = (around.step + u64::from(self.number)) % LOOKS == 0;
        let is_told = self.is_flood || self.kind.tracks;
        let is_free = match self.kind.stalks {
            Some(_) => !self.stalk.sees && !self.stalk.is_fresh(KEEPS),
            None => !is_told,
        } && self.knows == 0;
        if is_free {
            let hears =
                |whom: &Whom| self.hears_shot(whom, events).is_some() || self.hears(whom, events);
            // Whoever is about to notice one looks at all of them.
            let is_known = self.sees(around, &now) || hears(&now);
            let looks = is_time || is_known;
            let notices = |whom: &Whom| hears(whom) || looks && self.sees(around, whom);
            let found = nearest(others.clone().filter(|whom| notices(whom)), self.position);
            if let Some(found) = found {
                let is_nearer = away(&found) < away(&now) || !is_known;
                return is_nearer.then_some(Another::New(found));
            }
            let is_run_from = |whom: &&Whom| self.sees_run_from(around, whom).is_some();
            let is_hunter = self.kind.stalks.is_some();
            let run_from = others.find(|whom| is_hunter && is_run_from(whom));
            return run_from.copied().map(Another::New);
        }
        if !is_time || self.held < HOLDS {
            return None;
        }
        let seen = |whom: &&Whom| self.sees(around, whom);
        // Whoever knows where everybody is does not have to see them.
        let near = |whom: &&Whom| away(whom) < away(&now) * NEARER;
        let better = others.clone().filter(near).filter(|w| is_told || seen(w));
        let better = nearest(better, self.position).or_else(|| {
            let is_lost = !self.sees(around, &now);
            nearest(others.filter(|whom| is_lost && seen(whom)), self.position)
        });
        better.map(Another::Better)
    }

    /// Be after a player whom it has only just noticed, or nobody else is left.
    pub(super) fn begin_with(&mut self, whom: &Whom) {
        self.foe = whom.foe;
        // What it knows is about somebody else.
        self.knows = 0;
        self.stalk.forget();
    }
}
