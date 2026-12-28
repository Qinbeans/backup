//! Friends in the way: whoever shoots does not ask who is hit.

use super::{Enemy, HitBox};
use crate::health::{Side, Wound};
use crate::protocol::{Did, Event};
use crate::utils::vec3::Vec3;

/// Everybody else, and which of them were hit in this step.
pub(crate) struct Friends<'a> {
    /// In place of whoever acts there is nobody.
    pub all: &'a [Option<Enemy>],
    pub struck: Vec<Struck>,
}

/// One of them was hit.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Struck {
    who: usize,
    part: HitBox,
    direction: Vec3,
    at: Vec3,
    damage: u16,
    penetration: u8,
}

impl Friends<'_> {
    /// Who is first on the way from here, no further than this, and where.
    pub fn first(&self, from: Vec3, direction: Vec3, within: f32) -> Option<(usize, f32, &HitBox)> {
        let all = self.all.iter().enumerate();
        let met = all.filter_map(|(who, friend)| {
            let (near, part) = friend.as_ref()?.first_hit(from, direction)?;
            (near < within).then_some((who, near, part))
        });
        met.min_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// Hit whoever is first on the way. Returns whether there was anybody.
    pub fn hit(&mut self, shooter: &Enemy, from: Vec3, direction: Vec3, within: f32) -> bool {
        let Some((who, near, part)) = self.first(from, direction, within) else {
            return false;
        };
        let struck = Struck {
            who,
            part: *part,
            direction,
            at: from + direction * near,
            damage: shooter.kind.attack.damage,
            penetration: shooter.kind.attack.penetration,
        };
        self.struck.push(struck);
        true
    }
}

impl Enemy {
    /// Hit the middle of a friend, whatever is in between.
    pub(super) fn strikes(&self, who: usize, friend: &Self) -> Option<Struck> {
        let direction = (friend.middle() - self.nozzle()).normalized();
        let (near, part) = friend.first_hit(self.nozzle(), direction)?;
        Some(Struck {
            who,
            part: *part,
            direction,
            at: self.nozzle() + direction * near,
            damage: self.kind.attack.damage,
            penetration: self.kind.attack.penetration,
        })
    }
}

impl Struck {
    /// What comes of it. `by` is the number of whoever did it.
    pub fn land(self, by: u8, enemies: &mut [Option<Enemy>], events: &mut Vec<Event>) {
        let Some(enemy) = enemies[self.who].as_mut().filter(|one| !one.is_dead()) else {
            return;
        };
        let side = Side::hit(self.direction, enemy.facing);
        let part = self.part;
        let wound: Wound = part.hurt(&mut enemy.health, side, self.damage, self.penetration);
        let who = enemy.number;
        events.push(Event::FriendlyFire {
            who,
            by,
            at: self.at,
            wound,
        });
        if wound.killed {
            events.push(Event::Enemy {
                who,
                at: enemy.position,
                did: Did::Died,
            });
        }
        enemy.feel(&[wound]);
    }
}
