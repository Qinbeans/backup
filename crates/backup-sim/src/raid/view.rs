//! What one player can know of a raid, for whoever sends it to them.

use super::Raid;
use crate::enemies::Enemy;
use crate::level::Level;
use crate::party::MOST_PLAYERS;
use crate::protocol::{Event, Snapshot, Told};
use crate::utils::vec3::Vec3;

/// Whoever is as near as this, in metres, is always known: one hears them, or sees them in a moment.
const NEAR: f32 = 40.0;
/// And whoever has fired so few steps ago, however far they are.
const HAS_FIRED: u16 = 30;

impl Raid {
    /// The raid as this player knows it: the same, but without the enemies whom they can neither see nor
    /// hear, nor their bodies. All players are in it, and everything about the raid itself. For somebody
    /// who is not alive it is what the others know, as they can only watch those.
    pub fn view(&self, who: u8) -> Snapshot {
        let mut view = *self.state;
        let eyes = self.eyes(who);
        for place in &mut view.enemies {
            if place
                .as_ref()
                .is_some_and(|one| !is_known(&self.level, &eyes, one))
            {
                *place = None;
            }
        }
        view
    }

    /// Whether a player gets to know of this: of all that players do and of the raid itself, but of
    /// what enemies do only if [`Raid::view`] shows the enemy. What only concerns the hands of
    /// somebody else is up to whoever sends it.
    pub fn is_for(&self, who: u8, told: &Told) -> bool {
        let one = match told.event {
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
            (one.position - *eye).length() < NEAR
                || parts.iter().any(|part| level.is_seen(*eye, *part))
        })
}
