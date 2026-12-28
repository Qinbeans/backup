//! One enemy hits another: a friend in the way, as whoever shoots does not ask who is hit, or somebody
//! of another faction.

use super::behaviour::Blow;
use super::{Enemy, Foe, HitBox, Whom};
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

impl Friends<'_> {
    /// Whether that one is of another faction.
    pub fn is_against(&self, one: &Enemy, who: usize) -> bool {
        let other = self.all.get(who).and_then(Option::as_ref);
        other.is_some_and(|other| one.is_against(other))
    }

    /// Hit whoever is in between, if somebody is. `way` is all of it, to whom this was meant for.
    pub fn is_in_the_way(&mut self, shooter: &Enemy, whom: &Whom, from: Vec3, way: Vec3) -> bool {
        let (direction, within) = (way.normalized(), way.length());
        let met = self.first(from, direction, within);
        met.is_some_and(|(who, ..)| !whom.is_number(who))
            && self.hit(shooter, from, direction, within)
    }
}

impl Whom {
    /// Whether this is the enemy with that number.
    pub fn is_number(&self, number: usize) -> bool {
        matches!(self.foe, Foe::Enemy { who, .. } if usize::from(who) == number)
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
    /// What comes of it. `by` is whoever did it.
    pub fn land(self, by: &Enemy, enemies: &mut [Option<Enemy>], events: &mut Vec<Event>) {
        let Some(enemy) = enemies[self.who].as_mut().filter(|one| !one.is_dead()) else {
            return;
        };
        let side = Side::hit(self.direction, enemy.facing);
        let part = self.part;
        let wound: Wound = part.hurt(&mut enemy.health, side, self.damage, self.penetration);
        enemy.is_hit_by(by, self.at, wound, events);
    }
}

impl Blow {
    /// Hit another enemy with it, who is the one it was meant for.
    pub fn land(self, by: &Enemy, enemy: &mut Enemy, events: &mut Vec<Event>) {
        if enemy.is_dead() {
            return;
        }
        let direction = enemy.position - by.position;
        let side = Side::hit(direction, enemy.facing);
        let limb = self.region.hit(direction, enemy.facing, self.chance);
        let wound = (enemy.health).hurt(limb, side, self.damage, self.penetration);
        enemy.is_hit_by(by, enemy.middle(), wound, events);
    }
}

impl Enemy {
    /// Take in a wound that another one has made.
    fn is_hit_by(&mut self, by: &Self, at: Vec3, wound: Wound, events: &mut Vec<Event>) {
        let who = self.number;
        let by_number = by.number;
        events.push(Event::Crossfire {
            who,
            by: by_number,
            at,
            wound,
        });
        if wound.killed {
            events.push(self.did(Did::Died));
        }
        let by = Foe::Enemy {
            who: by_number,
            before: by.before,
        };
        self.feel(&[wound], by);
    }
}
