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
    /// The most that something can pierce and still be stopped.
    pub rating: u8,
}

impl Armour {
    /// Of a hit that would do so much: what it stops, and how much that wears it.
    ///
    /// It stops its share and wears by as much, unless what hits pierces more than its rating
    /// and goes through, or has not even half of that and is blunted.
    fn takes(self, damage: u16, penetration: u8) -> (u16, u16) {
        let share = (u32::from(damage) * u32::from(self.stops.min(100)) / 100) as u16;
        if penetration > self.rating {
            (share / PIERCED, share / PIERCED)
        } else if u16::from(penetration) * 2 < u16::from(self.rating) && share > 0 {
            let share = share + (damage - share) / 2;
            (share, share / 2)
        } else {
            (share, share)
        }
    }
}

/// What pierces more than the armour's rating goes through: it loses only this part of what
/// the armour stops, and wears it by no more.
const PIERCED: u16 = 5;

/// Something that is used up to make somebody better.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Medicine {
    /// How much it gives back in all.
    pub heals: u16,
    /// Whether it helps a limb that has nothing left.
    pub mends: bool,
    /// Steps that it takes.
    pub takes: u16,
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
    /// A limb is weak with one part in so many left.
    pub const WEAK: u32 = 4;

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

    /// Whether there is so little left of this limb, of the `whole` that somebody like this has,
    /// that it is shown as red. One with nothing left is broken and not weak.
    pub fn is_weak(&self, limb: Limb, whole: &[u16; 4]) -> bool {
        let (left, whole) = (self.left(limb), whole[limb as usize]);
        left > 0 && u32::from(left) * Self::WEAK <= u32::from(whole)
    }

    pub fn is_dead(&self) -> bool {
        self.is_broken(Limb::Head) || self.is_broken(Limb::Torso)
    }

    pub fn hurt(&mut self, limb: Limb, damage: u16, penetration: u8) -> Wound {
        let was_dead = self.is_dead();
        let armour = &mut self.armour[limb as usize];
        let (mut stopped, wear) = armour.takes(damage, penetration);
        // What is nearly used up stops only as much of it as it can still take.
        if wear > armour.holds {
            stopped = (u32::from(stopped) * u32::from(armour.holds) / u32::from(wear)) as u16;
        }
        let broke = wear > 0 && armour.holds > 0 && wear >= armour.holds;
        armour.holds = armour.holds.saturating_sub(wear);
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

    /// The limb of a person that this would help most: the one with the smallest share left.
    fn worst(&self, medicine: &Medicine) -> Option<usize> {
        let helps = |i: &usize| {
            let (left, whole) = (self.left[*i], Self::PERSON[*i]);
            left < whole && (left > 0 || medicine.mends)
        };
        let share = |i: &usize| u32::from(self.left[*i]) * 1000 / u32::from(Self::PERSON[*i]);
        (0..self.left.len()).filter(helps).min_by_key(share)
    }

    /// Whether it would do anything for a person.
    pub fn is_helped(&self, medicine: &Medicine) -> bool {
        !self.is_dead() && medicine.heals > 0 && self.worst(medicine).is_some()
    }

    /// Point by point, always to what is worst then.
    pub(crate) fn heal(&mut self, medicine: &Medicine) {
        for _ in 0..medicine.heals {
            let Some(limb) = self.worst(medicine).filter(|_| !self.is_dead()) else {
                return;
            };
            self.left[limb] += 1;
        }
    }

    /// Everything about it as numbers, to compare it by.
    pub(crate) fn numbers(&self) -> impl Iterator<Item = u32> + '_ {
        let left = self.left.iter().map(|left| u32::from(*left));
        let armour = self.armour.iter();
        left.chain(
            armour
                .map(|a| u32::from(a.rating) << 24 | u32::from(a.stops) << 16 | u32::from(a.holds)),
        )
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
            rating: 0,
        };
        let first = health.hurt(Limb::Head, 40, 0);
        assert_eq!((first.damage, first.stopped), (0, 40));
        assert!(first.broke && !first.killed);
        let second = health.hurt(Limb::Head, 40, 0);
        assert!(second.killed && !second.broke, "{second:?}");
        assert!(!health.hurt(Limb::Head, 40, 0).killed, "nobody dies twice");
    }

    #[test]
    fn a_vest_takes_a_share_until_it_is_used_up() {
        let mut health = Health::default();
        health.armour[Limb::Torso as usize] = Armour {
            stops: 50,
            holds: 30,
            rating: 0,
        };
        let hits = [(); 3].map(|()| health.hurt(Limb::Torso, 40, 0));
        assert_eq!(hits.map(|hit| hit.damage), [20, 30, 40]);
        assert_eq!(hits.map(|hit| hit.broke), [false, true, false]);
        assert!(hits[2].killed);
    }

    #[test]
    fn what_pierces_goes_through_and_hardly_wears() {
        let armour = Armour {
            stops: 50,
            holds: 60,
            rating: 20,
        };
        let mut worn = Health::default();
        worn.wear(Limb::Torso, armour);
        let mut other = worn;
        let stopped = worn.hurt(Limb::Torso, 40, 20);
        assert_eq!((stopped.damage, stopped.stopped), (20, 20));
        assert_eq!(worn.armour(Limb::Torso).holds, 40);
        let through = other.hurt(Limb::Torso, 40, 21);
        assert_eq!((through.damage, through.stopped), (36, 4));
        assert_eq!(other.armour(Limb::Torso).holds, 56);
    }

    #[test]
    fn what_is_blunt_is_stopped_better_and_hardly_wears() {
        let mut health = Health::default();
        health.wear(
            Limb::Torso,
            Armour {
                stops: 50,
                holds: 60,
                rating: 20,
            },
        );
        let blunt = health.hurt(Limb::Torso, 40, 9);
        assert_eq!((blunt.damage, blunt.stopped), (10, 30));
        assert_eq!(health.armour(Limb::Torso).holds, 45);
    }

    #[test]
    fn medicine_goes_to_what_is_worst() {
        let bandage = Medicine {
            heals: 30,
            mends: false,
            takes: 1,
        };
        let mut health = Health::default();
        assert!(!health.is_helped(&bandage), "nothing is wrong");
        health.left = [35, 60, 0, 50];
        assert!(health.is_helped(&bandage));
        health.heal(&bandage);
        assert_eq!(health.left[0], 35);
        assert_eq!(health.left[2], 0, "that takes more");
        assert_eq!(health.left[1] + health.left[3], 140);
        assert!(health.left[1] > 80 && health.left[3] > 50);
        let medkit = Medicine {
            heals: 500,
            mends: true,
            takes: 1,
        };
        health.heal(&medkit);
        assert_eq!(health.left, Health::PERSON, "and never more than that");
        health.left[1] = 0;
        assert!(!health.is_helped(&medkit), "it is too late");
    }

    #[test]
    fn a_broken_leg_does_not_protect_the_rest() {
        let mut health = Health::default();
        for _ in 0..2 {
            assert!(!health.hurt(Limb::Legs, 45, 0).killed);
        }
        assert!(health.is_broken(Limb::Legs) && !health.is_dead());
        assert_eq!(health.left(Limb::Torso), 60);
        health.hurt(Limb::Legs, 45, 0);
        assert!(health.hurt(Limb::Legs, 45, 0).killed);
    }
}
