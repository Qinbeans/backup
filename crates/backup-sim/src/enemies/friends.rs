//! One enemy hits another: a friend in the way, as whoever shoots does not ask who is hit, or somebody
//! of another faction. Of several players it is the same with whoever is in the way to one of them.

use super::behaviour::Blow;
use super::{Call, Enemy, Foe, HitBox, Whom};
use crate::explosives::Live;
use crate::health::{Health, Limb, Region, Side, Wound};
use crate::party::Party;
use crate::protocol::{By, Did, Event, Events, Harm};
use crate::utils::vec3::Vec3;

/// Everybody else, the players too, and which of them were hit in this step.
pub(crate) struct Friends<'a> {
    /// In place of whoever acts there is nobody.
    pub all: &'a [Option<Enemy>],
    pub party: &'a Party,
    pub struck: Vec<Struck>,
    /// Players who stood in fire that was meant for another one.
    pub burnt: Vec<(Foe, Blow)>,
    /// What the others get to know of.
    pub calls: Vec<Call>,
    /// What they have thrown or fired that will go off.
    pub thrown: Vec<Live>,
}

/// Who was hit, and where.
#[derive(Clone, Copy, Debug)]
enum Part {
    Enemy(usize, HitBox),
    Player(u8, Limb),
}

/// One of them was hit, or a player who was in the way to another one.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Struck {
    part: Part,
    direction: Vec3,
    at: Vec3,
    damage: u16,
    penetration: u8,
}

impl Friends<'_> {
    /// Who is first on the way of a shot from here, no further than this, and where. Somebody who keeps to a place and
    /// those who stand before them shoot past each other.
    pub fn first(
        &self,
        shooter: &Enemy,
        from: Vec3,
        direction: Vec3,
        within: f32,
    ) -> Option<(usize, f32, &HitBox)> {
        let all = self.all.iter().enumerate();
        let met = all.filter_map(|(who, friend)| {
            let friend = friend.as_ref()?;
            if friend.shoots_past(shooter) {
                return None;
            }
            let (near, part) = friend.first_hit(from, direction)?;
            (near < within).then_some((who, near, part))
        });
        met.min_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// Hit whoever is first on the way of a shot at `whom`. Returns whether there was anybody.
    ///
    /// Only a shot at a player hits other players: whoever watches others fight is left out of it.
    pub fn hit(
        &mut self,
        shooter: &Enemy,
        whom: &Whom,
        from: Vec3,
        direction: Vec3,
        within: f32,
    ) -> bool {
        let friend = self.first(shooter, from, direction, within);
        let friend = friend.map(|(who, near, part)| (near, Part::Enemy(who, *part)));
        let within = friend.as_ref().map_or(within, |(near, _)| *near);
        let player = self.first_player(whom, from, direction, within);
        let Some((near, part)) = player.or(friend) else {
            return false;
        };
        let struck = Struck {
            part,
            direction,
            at: from + direction * near,
            damage: shooter.harm().0,
            penetration: shooter.harm().1,
        };
        self.struck.push(struck);
        true
    }
}

impl Friends<'_> {
    /// The first player on the way to another one, how far off that is, and where they are hit.
    fn first_player(
        &self,
        whom: &Whom,
        from: Vec3,
        direction: Vec3,
        within: f32,
    ) -> Option<(f32, Part)> {
        let others = self.party.living().filter(|_| whom.is_player());
        let others = others.filter(|(who, _)| whom.foe != Foe::Player(*who));
        let met = others.filter_map(|(who, other)| {
            let yaw = other.wants.yaw;
            let (near, limb) = other.player.first_hit(yaw, from, direction)?;
            (near < within).then_some((near, Part::Player(who, limb)))
        });
        met.min_by(|a, b| a.0.total_cmp(&b.0))
    }

    /// Whether that one is of another faction.
    pub fn is_against(&self, one: &Enemy, who: usize) -> bool {
        let other = self.all.get(who).and_then(Option::as_ref);
        other.is_some_and(|other| one.is_against(other))
    }

    /// Hit whoever is in between, if somebody is. `way` is all of it, to whom this was meant for.
    pub fn is_in_the_way(&mut self, shooter: &Enemy, whom: &Whom, from: Vec3, way: Vec3) -> bool {
        let (direction, within) = (way.normalized(), way.length());
        let met = self.first(shooter, from, direction, within);
        let is_caught = met.is_some_and(|(who, ..)| !whom.is_number(who))
            || self.first_player(whom, from, direction, within).is_some();
        is_caught && self.hit(shooter, whom, from, direction, within)
    }
}

impl Whom {
    /// Whether this is the enemy with that number.
    pub fn is_number(&self, number: usize) -> bool {
        matches!(self.foe, Foe::Enemy { who, .. } if usize::from(who) == number)
    }
}

impl Enemy {
    fn shoots_past(&self, other: &Self) -> bool {
        self.stalk.is_with(&other.stalk) && (self.is_shielded() || other.is_shielded())
    }

    /// A shell that burst there hits somebody else as hard as this.
    pub(super) fn blasts(&self, who: usize, other: &Self, burst: Vec3, damage: u16) -> Struck {
        let parts = || other.kind.boxes.iter();
        let torso = parts().find(|part| part.limb == Limb::Torso);
        let part = torso.or_else(|| parts().next()).copied();
        Struck {
            part: Part::Enemy(who, part.unwrap_or(HitBox::new(Limb::Torso, burst, burst))),
            direction: (other.middle() - burst).normalized(),
            at: other.middle(),
            damage,
            penetration: self.kind.attack.penetration,
        }
    }

    /// A shock in the ground gets to somebody else.
    pub(super) fn shakes_legs(&self, who: usize, other: &Self, damage: u16) -> Struck {
        let at = other.feet();
        let limb = Limb::LEGS[who % 2];
        Struck {
            part: Part::Enemy(who, HitBox::new(limb, at, at)),
            direction: (at - self.feet()).normalized(),
            at,
            damage,
            penetration: self.kind.attack.penetration,
        }
    }

    /// Hit the middle of a friend, whatever is in between.
    pub(super) fn strikes(&self, who: usize, friend: &Self) -> Option<Struck> {
        let direction = (friend.middle() - self.nozzle()).normalized();
        let (near, part) = friend.first_hit(self.nozzle(), direction)?;
        Some(Struck {
            part: Part::Enemy(who, *part),
            direction,
            at: self.nozzle() + direction * near,
            damage: self.kind.attack.damage,
            penetration: self.kind.attack.penetration,
        })
    }
}

impl Struck {
    /// What comes of it. `by` is whoever did it.
    pub fn land(
        self,
        by: &Enemy,
        enemies: &mut [Option<Enemy>],
        party: &mut Party,
        events: &mut Events,
    ) {
        let (who, part) = match self.part {
            Part::Enemy(who, part) => (who, part),
            Part::Player(who, limb) => {
                let Some(player) = party.get_mut(who) else {
                    return;
                };
                let side = Side::hit(self.direction, player.wants.yaw);
                let health = &mut player.player.health;
                let event = Event::Hurt {
                    by: By::Enemy(by.number),
                    from: by.position,
                    how: Harm::Shot,
                    wound: health.hurt(limb, side, self.damage, self.penetration),
                };
                return events.tell(who, event);
            }
        };
        let Some(enemy) = enemies[who].as_mut().filter(|one| !one.is_dead()) else {
            return;
        };
        let side = Side::hit(self.direction, enemy.facing);
        let before = enemy.health;
        let wound: Wound = {
            let pierces = Some(self.penetration);
            enemy.is_hurt(&part, side, self.damage, pierces, events)
        };
        let wound = enemy.keeps_a_rest(&before, wound);
        enemy.is_hit_by(by, self.at, wound, events);
    }
}

impl Blow {
    /// Hit another enemy with it, who is the one it was meant for.
    pub fn land(self, by: &Enemy, enemy: &mut Enemy, events: &mut Events) {
        if enemy.is_dead() {
            return;
        }
        let direction = enemy.position - by.position;
        let side = Side::hit(direction, enemy.facing);
        let limb = self.region.hit(direction, enemy.facing, self.chance);
        let before = enemy.health;
        let wound = self.wounds(&mut enemy.health, limb, side);
        let wound = enemy.keeps_a_rest(&before, wound);
        enemy.is_hit_by(by, enemy.middle(), wound, events);
    }
}

impl Blow {
    /// How many shots of a hundred at an arm or a leg meet its lower half, which sleeves and the skirt
    /// of a vest leave bare.
    const BELOW: u32 = 45;

    /// What it does to somebody where it hits. Only a shot is aimed at a place so small.
    fn wounds(&self, health: &mut Health, limb: Limb, side: Side) -> Wound {
        // The same chance says left or right, so its digits are mixed first.
        let is_below = (self.chance * 37 + 11) % 100 < Self::BELOW;
        let is_long = matches!(limb.region(), Region::Arms | Region::Legs);
        if self.how == Harm::Shot && is_long && is_below {
            return health.bare(limb, self.damage);
        }
        health.hurt(limb, side, self.damage, self.penetration)
    }

    /// Hit a player with it.
    pub fn land_on_player(self, by: &Enemy, who: u8, party: &mut Party, events: &mut Events) {
        let Some(member) = party.get_mut(who) else {
            return;
        };
        let (from, yaw) = (by.position, member.wants.yaw);
        let direction = member.player.position - from;
        let side = Side::hit(direction, yaw);
        let limb = self.region.hit(direction, yaw, self.chance);
        if self.how == Harm::Quake {
            member.player.hands.is_shaken();
        }
        let health = &mut member.player.health;
        let event = Event::Hurt {
            by: By::Enemy(by.number),
            from,
            how: self.how,
            wound: self.wounds(health, limb, side),
        };
        events.tell(who, event);
    }
}

impl Enemy {
    /// Take in a wound that another one has made.
    fn is_hit_by(&mut self, by: &Self, at: Vec3, wound: Wound, events: &mut Events) {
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
