//! What a body can take: each limb has health of its own, and armour in front of it.

/// The parts of a body that can be hurt by themselves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Limb {
    Head,
    Torso,
    Arms,
    Legs,
}

impl Limb {
    pub const ALL: [Self; 4] = [Self::Head, Self::Torso, Self::Arms, Self::Legs];
}

/// Something worn that takes a share of each hit until it is used up.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Armour {
    /// In percent.
    pub stops: u8,
    /// How much it can still take.
    pub holds: u16,
}

/// By limb, in the order of [`Limb::ALL`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Health {
    pub left: [u16; 4],
    pub armour: [Armour; 4],
}

/// What a hit did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Wound {
    /// Where it hit.
    pub limb: Limb,
    /// What got through.
    pub damage: u16,
    /// What armour took.
    pub stopped: u16,
    /// That was the end of the armour there.
    pub broke: bool,
    /// And this the end of whoever was hit.
    pub killed: bool,
}

impl Health {
    /// What a person has.
    pub const PERSON: [u16; 4] = [35, 90, 60, 60];

    pub fn new(left: [u16; 4], armour: [Armour; 4]) -> Self {
        Self { left, armour }
    }

    pub fn left(&self, limb: Limb) -> u16 {
        self.left[limb as usize]
    }

    /// In place of what was worn there.
    pub fn wear(&mut self, limb: Limb, armour: Armour) {
        self.armour[limb as usize] = armour;
    }

    pub fn armour(&self, limb: Limb) -> Armour {
        self.armour[limb as usize]
    }

    /// An arm or leg that has nothing left still hangs there, and can no longer be used.
    pub fn is_broken(&self, limb: Limb) -> bool {
        self.left(limb) == 0
    }

    pub fn is_dead(&self) -> bool {
        self.is_broken(Limb::Head) || self.is_broken(Limb::Torso)
    }

    pub(crate) fn hurt(&mut self, limb: Limb, damage: u16) -> Wound {
        let was_dead = self.is_dead();
        let armour = &mut self.armour[limb as usize];
        let share = u32::from(damage) * u32::from(armour.stops.min(100)) / 100;
        let stopped = (share as u16).min(armour.holds);
        armour.holds -= stopped;
        let broke = stopped > 0 && armour.holds == 0;
        let through = damage - stopped;
        // What a limb can no longer take goes to the body it is on, behind the armour.
        let taken = through.min(self.left[limb as usize]);
        self.left[limb as usize] -= taken;
        let torso = &mut self.left[Limb::Torso as usize];
        *torso = torso.saturating_sub(through - taken);
        Wound {
            limb,
            damage: through,
            stopped,
            broke,
            killed: !was_dead && self.is_dead(),
        }
    }

    /// Everything about it as numbers, to compare it by.
    pub(crate) fn numbers(&self) -> impl Iterator<Item = u32> + '_ {
        let left = self.left.iter().map(|left| u32::from(*left));
        let armour = self.armour.iter();
        left.chain(armour.map(|a| u32::from(a.stops) << 16 | u32::from(a.holds)))
    }
}

impl Default for Health {
    fn default() -> Self {
        Self::new(Self::PERSON, [Armour::default(); 4])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_helmet_saves_you_once() {
        let mut health = Health::default();
        health.armour[Limb::Head as usize] = Armour {
            stops: 100,
            holds: 40,
        };
        let first = health.hurt(Limb::Head, 40);
        assert_eq!((first.damage, first.stopped), (0, 40));
        assert!(first.broke && !first.killed);
        let second = health.hurt(Limb::Head, 40);
        assert!(second.killed && !second.broke, "{second:?}");
        assert!(!health.hurt(Limb::Head, 40).killed, "nobody dies twice");
    }

    #[test]
    fn a_vest_takes_a_share_until_it_is_used_up() {
        let mut health = Health::default();
        health.armour[Limb::Torso as usize] = Armour {
            stops: 50,
            holds: 30,
        };
        let hits = [(); 3].map(|()| health.hurt(Limb::Torso, 40));
        assert_eq!(hits.map(|hit| hit.damage), [20, 30, 40]);
        assert_eq!(hits.map(|hit| hit.broke), [false, true, false]);
        assert!(hits[2].killed);
    }

    #[test]
    fn a_broken_leg_does_not_protect_the_rest() {
        let mut health = Health::default();
        for _ in 0..2 {
            assert!(!health.hurt(Limb::Legs, 45).killed);
        }
        assert!(health.is_broken(Limb::Legs) && !health.is_dead());
        assert_eq!(health.left(Limb::Torso), 60);
        health.hurt(Limb::Legs, 45);
        assert!(health.hurt(Limb::Legs, 45).killed);
    }
}
