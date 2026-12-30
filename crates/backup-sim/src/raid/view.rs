//! What one player can know of a raid, for whoever sends it to them.

use super::Raid;
use crate::enemies::Enemy;
use crate::level::Level;
use crate::party::MOST_PLAYERS;
use crate::protocol::{Event, Snapshot, Told};
use crate::utils::vec3::Vec3;

/// Whoever is as near as this, in metres, is always known: one hears them, or sees them in a moment.
const NEAR: f32 = 40.0;
/// Somebody whom others guard is heard from further off.
const SINGS: f32 = 120.0;
/// And whoever has fired so few steps ago, however far they are.
const HAS_FIRED: u16 = 30;

impl Raid {
    /// The raid as this player knows it: the same, but without the enemies whom they can neither see nor
    /// hear, nor their bodies. Of the enemies it has only what can be seen, and of the other players all
    /// but what is in their backpacks. The player themselves are in it down to the last bit, so that
    /// [`Ahead`](crate::party::Ahead) can go on from there. For somebody who is not alive it is what the
    /// others know, as they can only watch those.
    ///
    /// [`Sends`](crate::wire::Sends) makes bytes of it, and [`Hears`](crate::wire::Hears) the same again.
    pub fn view(&self, who: u8) -> Snapshot {
        let eyes = self.eyes(who);
        let known = |one: &Enemy| is_known(&self.level, &eyes, one);
        let seen = |one: &Option<Enemy>| one.as_ref().filter(|one| known(one)).map(Enemy::as_seen);
        let state = &*self.state;
        Snapshot {
            players: state.players.known_to(who),
            enemies: state.enemies.each_ref().map(seen),
            flying: state.flying.map(|shot| Some(shot?.as_seen())),
            live: state.live.map(|one| Some(one?.as_seen())),
            ..*state
        }
    }

    /// Whether a player gets to know of this: of all that can be seen or heard of other players and of
    /// the raid itself, but of what enemies do only if [`Raid::view`] shows the enemy.
    pub fn is_for(&self, who: u8, told: &Told) -> bool {
        let is_own = told.who.is_none_or(|one| one == who);
        let one = match told.event {
            // What somebody learns about their own things.
            Event::Checked { .. }
            | Event::Counted { .. }
            | Event::ChamberSeen { .. }
            | Event::Refused { .. }
            | Event::SightSet { .. }
            | Event::Ranged { .. }
            | Event::GrenadeChosen { .. } => return is_own,
            Event::Enemy { who, .. } | Event::Crossfire { who, .. } => who,
            _ => return true,
        };
        let one = self.state.enemies[usize::from(one)].as_ref();
        let eyes = self.eyes(who);
        one.is_some_and(|one| is_known(&self.level, &eyes, one))
    }

    /// Where this player sees from, or all who are alive if they are not. Nobody needs more than their
    /// own when they lean, as everybody near is known anyway.
    fn eyes(&self, who: u8) -> Vec<Vec3> {
        let players = &self.state.players;
        let own = players.get(who).filter(|member| member.is_there());
        match own {
            Some(own) => vec![own.player.eye()],
            None => {
                let mut eyes = Vec::with_capacity(MOST_PLAYERS);
                eyes.extend(players.living().map(|(_, member)| member.player.eye()));
                eyes
            }
        }
    }
}

fn is_known(level: &Level, eyes: &[Vec3], one: &Enemy) -> bool {
    let up = |up| one.feet() + Vec3::new(0.0, up, 0.0);
    let parts = [up(one.kind().eyes), one.middle(), up(0.3)];
    one.since_shot < HAS_FIRED
        || eyes.iter().any(|eye| {
            let away = (one.position - *eye).length();
            away < NEAR
                || one.leads() && away < SINGS
                || parts.iter().any(|part| level.is_seen(*eye, *part))
        })
}
