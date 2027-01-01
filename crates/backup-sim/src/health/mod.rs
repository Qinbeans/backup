//! What a body can take: each limb has health of its own, and armour in front of it.

use crate::utils::angle::Turn;
use crate::utils::vec3::Vec3;
use crate::wire::wire;

/// The parts of a body that can be hurt by themselves. Left is the body's own left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Limb {
    Head,
    Torso,
    LeftArm,
    RightArm,
    LeftLeg,
    RightLeg,
}

impl Limb {
    pub const COUNT: usize = 6;
    pub const ALL: [Self; Self::COUNT] = [
        Self::Head,
        Self::Torso,
        Self::LeftArm,
        Self::RightArm,
        Self::LeftLeg,
        Self::RightLeg,
    ];
    pub const ARMS: [Self; 2] = [Self::LeftArm, Self::RightArm];
    pub const LEGS: [Self; 2] = [Self::LeftLeg, Self::RightLeg];

    pub fn region(self) -> Region {
        match self {
            Self::Head => Region::Head,
            Self::Torso => Region::Torso,
            Self::LeftArm | Self::RightArm => Region::Arms,
            Self::LeftLeg | Self::RightLeg => Region::Legs,
        }
    }
}

/// Where a body can be hit, whichever side that is. What is worn covers one of these: both
/// arms, or both legs, with one and the same armour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Region {
    Head,
    Torso,
    Arms,
    Legs,
}

impl Region {
    pub const ALL: [Self; 4] = [Self::Head, Self::Torso, Self::Arms, Self::Legs];

    /// Which limb of somebody who looks there is hit by what flies this way. From one side it
    /// is the one on that side, and from the front or from behind either: `chance`, which is
    /// below 100, says which.
    pub fn hit(self, direction: Vec3, yaw: Turn, chance: u32) -> Limb {
        let [left, right] = match self {
            Self::Head => return Limb::Head,
            Self::Torso => return Limb::Torso,
            Self::Arms => Limb::ARMS,
            Self::Legs => Limb::LEGS,
        };
        let (sin, cos) = yaw.sin_cos();
        let flat = Vec3::new(direction.x, 0.0, direction.z).normalized();
        // What flies to their right comes from their left.
        let to_right = flat.x * cos + flat.z * sin;
        if (chance as f32) < 50.0 + 50.0 * to_right {
            left
        } else {
            right
        }
    }
}

/// The sides of a body that a plate can be on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Front,
    Back,
}

impl Side {
    pub const ALL: [Self; 2] = [Self::Front, Self::Back];

    /// Where something that flies this way hits somebody who looks there.
    pub fn hit(direction: Vec3, yaw: Turn) -> Self {
        let (sin, cos) = yaw.sin_cos();
        if direction.x * sin - direction.z * cos > 0.0 {
            Self::Back
        } else {
            Self::Front
        }
    }
}

/// Something worn that takes hits until it is used up.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Armour {
    /// How much damage it can still take.
    pub holds: u16,
    /// The most that something can pierce and still be stopped.
    pub rating: u8,
}

impl Armour {
    /// Take a hit that would do so much. Returns what of it goes on.
    ///
    /// It wears by all that hits it. What pierces no more than its rating is stopped, as far as
    /// it can still take that, and the rest goes through and loses only a part.
    fn takes(&mut self, damage: u16, penetration: u8) -> u16 {
        let met = damage.min(self.holds);
        self.holds -= met;
        if penetration > self.rating {
            damage - met / PIERCED
        } else {
            damage - met
        }
    }

    /// Take a blow with something blunt, and return what of it goes on. It goes through what it
    /// does not break.
    fn pads(&mut self, damage: u16) -> u16 {
        self.holds = self.holds.saturating_sub(damage.div_ceil(DENTS));
        damage - (u32::from(damage) * PADS / 100) as u16
    }
}

/// Of a blow with something blunt armour stops only so much, in percent, and it wears by a
/// smaller part of it.
const PADS: u32 = 40;
const DENTS: u16 = 5;

/// What goes through armour loses only this part of what it does.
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Health {
    /// In the order of [`Limb::ALL`].
    pub left: [u16; Limb::COUNT],
    /// In the order of [`Region::ALL`].
    pub armour: [Armour; 4],
    /// In front of the torso and behind it, over the armour there, in the order of [`Side::ALL`], and what is
    /// before the face, over what is on the head.
    pub plates: [Armour; PLATES],
}

/// How many plates there can be, and which one is the mask.
pub const PLATES: usize = 3;
pub const MASK: usize = 2;

/// Which plate is in the way of something that hits this limb on this side.
fn plate(limb: Limb, side: Side) -> Option<usize> {
    match (limb, side) {
        (Limb::Torso, side) => Some(side as usize),
        (Limb::Head, Side::Front) => Some(MASK),
        _ => None,
    }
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
    pub const PERSON: [u16; Limb::COUNT] = [35, 90, 40, 40, 40, 40];
    /// A limb is weak with one part in so many left.
    pub const WEAK: u32 = 4;

    pub fn new(left: [u16; Limb::COUNT], armour: [Armour; 4]) -> Self {
        Self {
            left,
            armour,
            plates: [Armour::default(); PLATES],
        }
    }

    pub fn with_plates(self, plates: [Armour; PLATES]) -> Self {
        Self { plates, ..self }
    }

    pub fn left(&self, limb: Limb) -> u16 {
        self.left[limb as usize]
    }

    pub fn armour(&self, limb: Limb) -> Armour {
        self.armour[limb.region() as usize]
    }

    /// An arm or leg that has nothing left still hangs there, and can no longer be used.
    pub fn is_broken(&self, limb: Limb) -> bool {
        self.left(limb) == 0
    }

    /// How many of these two are.
    pub fn broken(&self, pair: [Limb; 2]) -> usize {
        pair.into_iter()
            .filter(|limb| self.is_broken(*limb))
            .count()
    }

    /// Whether there is so little left of this limb, of the `whole` that somebody like this has,
    /// that it is shown as red. One with nothing left is broken and not weak.
    pub fn is_weak(&self, limb: Limb, whole: &[u16; Limb::COUNT]) -> bool {
        let (left, whole) = (self.left(limb), whole[limb as usize]);
        left > 0 && u32::from(left) * Self::WEAK <= u32::from(whole)
    }

    pub fn is_dead(&self) -> bool {
        self.is_broken(Limb::Head) || self.is_broken(Limb::Torso)
    }

    /// Hit on this side. Plates are only on the torso, and before the face.
    pub fn hurt(&mut self, limb: Limb, side: Side, damage: u16, penetration: u8) -> Wound {
        let mut none = Armour::default();
        let plate = match plate(limb, side) {
            Some(which) => &mut self.plates[which],
            None => &mut none,
        };
        let (mut through, mut broke) = (damage, false);
        for armour in [plate, &mut self.armour[limb.region() as usize]] {
            let was_whole = armour.holds > 0;
            through = armour.takes(through, penetration);
            broke |= was_whole && armour.holds == 0;
        }
        self.wound(limb, damage, through, broke)
    }

    /// Hit on this side by something blunt. Only the outermost armour there takes a part of it,
    /// and that wears less than by a shot.
    pub fn club(&mut self, limb: Limb, side: Side, damage: u16) -> Wound {
        let plate = plate(limb, side).filter(|which| self.plates[*which].holds > 0);
        let outermost = match plate {
            Some(which) => &mut self.plates[which],
            None => &mut self.armour[limb.region() as usize],
        };
        if outermost.holds == 0 {
            return self.wound(limb, damage, damage, false);
        }
        let through = outermost.pads(damage);
        let broke = outermost.holds == 0;
        self.wound(limb, damage, through, broke)
    }

    /// Be on one's feet for a step although both legs are broken, which goes to the rest of the
    /// body.
    pub(crate) fn hobble(&mut self, damage: u16) -> Wound {
        self.wound(Limb::Torso, damage, damage, false)
    }

    /// Hit where nothing that is worn reaches: below the sleeves or the skirt of a vest.
    pub(crate) fn bare(&mut self, limb: Limb, damage: u16) -> Wound {
        self.wound(limb, damage, damage, false)
    }

    /// Land on this limb, or have the rest of the body take a part of that. Nothing that is worn helps.
    pub(crate) fn fall(&mut self, limb: Limb, damage: u16) -> Wound {
        self.wound(limb, damage, damage, false)
    }

    /// So much of the damage got through what is worn there.
    fn wound(&mut self, limb: Limb, damage: u16, through: u16, broke: bool) -> Wound {
        let was_dead = self.is_dead();
        // What a limb can no longer take goes to the body it is on, behind the armour.
        let taken = through.min(self.left[limb as usize]);
        self.left[limb as usize] -= taken;
        let torso = &mut self.left[Limb::Torso as usize];
        *torso = torso.saturating_sub(through - taken);
        Wound {
            limb,
            damage: through,
            stopped: damage - through,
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

    /// Whether a person has not been hurt at all.
    pub fn is_whole(&self) -> bool {
        self.left == Self::PERSON
    }

    /// Whether it would do anything for a person.
    pub fn is_helped(&self, medicine: &Medicine) -> bool {
        !self.is_dead() && medicine.heals > 0 && self.worst(medicine).is_some()
    }

    /// Point by point to what is worst, and only to the next when that is no longer weak: one
    /// limb that can be used is better than two that nearly can.
    pub(crate) fn heal(&mut self, medicine: &Medicine) {
        let mut on = None;
        for _ in 0..medicine.heals {
            let goes_on = on.filter(|i| self.is_weak(Limb::ALL[*i], &Self::PERSON));
            let next = goes_on.or_else(|| self.worst(medicine));
            let Some(limb) = next.filter(|_| !self.is_dead()) else {
                return;
            };
            self.left[limb] += 1;
            on = Some(limb);
        }
    }

    /// Give a limb back some of what it had, which was so much.
    pub(crate) fn mend(&mut self, limb: Limb, points: u16, full: u16) {
        let left = &mut self.left[limb as usize];
        *left = left.saturating_add(points).min(full).max(*left);
    }

    /// Everything about it as numbers, to compare it by.
    pub(crate) fn numbers(&self) -> impl Iterator<Item = u32> + '_ {
        let left = self.left.iter().map(|left| u32::from(*left));
        let armour = self.armour.iter().chain(&self.plates);
        left.chain(armour.map(|a| u32::from(a.rating) << 16 | u32::from(a.holds)))
    }
}

impl Default for Health {
    fn default() -> Self {
        Self::new(Self::PERSON, [Armour::default(); 4])
    }
}

wire!(
    enum Limb {
        Head,
        Torso,
        LeftArm,
        RightArm,
        LeftLeg,
        RightLeg,
    }
);
wire!(struct Armour { holds, rating });
wire!(struct Medicine { heals, mends, takes });
wire!(struct Health { left, armour, plates });
wire!(struct Wound { limb, damage, stopped, broke, killed });

#[cfg(test)]
mod tests {
    use super::*;

    const FRONT: Side = Side::Front;

    fn with(limb: Limb, holds: u16, rating: u8) -> Health {
        let mut health = Health::default();
        health.armour[limb.region() as usize] = Armour { holds, rating };
        health
    }

    #[test]
    fn a_helmet_saves_you_once() {
        let mut health = with(Limb::Head, 40, 20);
        let first = health.hurt(Limb::Head, FRONT, 40, 20);
        assert_eq!((first.damage, first.stopped), (0, 40));
        assert!(first.broke && !first.killed);
        let second = health.hurt(Limb::Head, FRONT, 40, 20);
        assert!(second.killed && !second.broke, "{second:?}");
        assert!(
            !health.hurt(Limb::Head, FRONT, 40, 0).killed,
            "nobody dies twice"
        );
    }

    #[test]
    fn armour_wears_by_all_that_would_have_hurt() {
        let mut health = with(Limb::Torso, 120, 22);
        let hits = [60, 40, 40, 40].map(|damage| {
            let wound = health.hurt(Limb::Torso, FRONT, damage, 22);
            (health.armour(Limb::Torso).holds, wound.damage, wound.broke)
        });
        assert_eq!(
            hits,
            [
                (60, 0, false),
                (20, 0, false),
                (0, 20, true),
                (0, 40, false)
            ]
        );
    }

    #[test]
    fn what_pierces_more_goes_through_and_wears_it_as_much() {
        let mut health = with(Limb::Torso, 60, 20);
        let through = health.hurt(Limb::Torso, FRONT, 40, 21);
        assert_eq!((through.damage, through.stopped), (32, 8));
        assert_eq!(health.armour(Limb::Torso).holds, 20);
    }

    #[test]
    fn a_plate_covers_its_side_and_what_is_behind_it() {
        let plate = Armour {
            holds: 100,
            rating: 30,
        };
        let soft = with(Limb::Torso, 50, 22);
        let mut health = soft.with_plates([plate, Armour::default(), Armour::default()]);
        // In front the plate stops it, and behind only the soft armour could.
        assert_eq!(health.hurt(Limb::Torso, FRONT, 40, 29).damage, 0);
        assert_eq!((health.plates[0].holds, health.armour[1].holds), (60, 50));
        assert_eq!(health.hurt(Limb::Torso, Side::Back, 40, 29).damage, 32);
        assert_eq!((health.plates[0].holds, health.armour[1].holds), (60, 10));
        // What the plate can no longer take goes on to that.
        assert_eq!(health.hurt(Limb::Torso, FRONT, 65, 20).damage, 0);
        assert_eq!((health.plates[0].holds, health.armour[1].holds), (0, 5));
        // And it does not cover arms.
        let mut health = Health::default().with_plates([plate; PLATES]);
        assert_eq!(health.hurt(Limb::LeftArm, FRONT, 40, 0).damage, 40);
    }

    #[test]
    fn a_blow_goes_through_armour_and_wears_it_less() {
        let plate = Armour {
            holds: 100,
            rating: 60,
        };
        let mut health =
            with(Limb::Torso, 50, 22).with_plates([plate, Armour::default(), Armour::default()]);
        let front = health.club(Limb::Torso, FRONT, 30);
        assert_eq!((front.damage, front.stopped, front.broke), (18, 12, false));
        assert_eq!((health.plates[0].holds, health.armour[1].holds), (94, 50));
        let back = health.club(Limb::Torso, Side::Back, 30);
        assert_eq!((back.damage, health.armour[1].holds), (18, 44));
        // With nothing there, all of it is felt.
        let bare = health.club(Limb::Head, FRONT, 40);
        assert_eq!((bare.damage, bare.stopped, bare.killed), (40, 0, true));
        let mut worn = with(Limb::LeftArm, 3, 50);
        assert!(worn.club(Limb::LeftArm, FRONT, 30).broke);
        assert_eq!(worn.club(Limb::LeftArm, FRONT, 30).damage, 30);
    }

    #[test]
    fn what_covers_arms_covers_both_and_wears_by_hits_on_either() {
        let mut health = with(Limb::LeftArm, 50, 20);
        for (limb, holds) in [(Limb::LeftArm, 30), (Limb::RightArm, 10)] {
            assert_eq!(health.hurt(limb, FRONT, 20, 10).damage, 0);
            assert_eq!(health.armour(Limb::LeftArm).holds, holds);
        }
        assert_eq!(health.hurt(Limb::LeftLeg, FRONT, 20, 10).damage, 20);
    }

    #[test]
    fn a_limb_is_hit_on_the_side_that_it_comes_from() {
        for degrees in [0.0, 90.0, 200.0, 315.0] {
            let yaw = Turn::from_degrees(degrees);
            let (sin, cos) = yaw.sin_cos();
            let (ahead, right) = (Vec3::new(sin, 0.0, -cos), Vec3::new(cos, 0.0, sin));
            let left_ones = |direction: Vec3, region: Region| {
                let limbs = (0..100).map(|chance| region.hit(direction, yaw, chance));
                let is_left = |limb: &Limb| matches!(limb, Limb::LeftArm | Limb::LeftLeg);
                limbs.filter(is_left).count()
            };
            for region in [Region::Arms, Region::Legs] {
                assert!(left_ones(right, region) >= 99, "from the left, {degrees}");
                assert!(left_ones(right * -1.0, region) <= 1, "from the right");
                for way in [ahead, ahead * -1.0] {
                    assert!((49..=51).contains(&left_ones(way, region)), "{degrees}");
                }
                assert!((80..90).contains(&left_ones(ahead + right, region)));
            }
            assert_eq!(Region::Head.hit(right, yaw, 5), Limb::Head);
            assert_eq!(Region::Torso.hit(right, yaw, 95), Limb::Torso);
        }
        // From above there is no side.
        let down = Vec3::new(0.0, -1.0, 0.0);
        assert_eq!(Region::Arms.hit(down, Turn(0), 49), Limb::LeftArm);
        assert_eq!(Region::Arms.hit(down, Turn(0), 50), Limb::RightArm);
    }

    #[test]
    fn a_side_is_hit_from_where_it_looks() {
        for degrees in [0.0, 90.0, 200.0, 315.0] {
            let yaw = Turn::from_degrees(degrees);
            let (sin, cos) = yaw.sin_cos();
            let ahead = Vec3::new(sin, 0.0, -cos);
            assert_eq!(Side::hit(ahead, yaw), Side::Back, "{degrees}");
            assert_eq!(Side::hit(ahead * -1.0, yaw), Side::Front, "{degrees}");
        }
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
        health.left = [35, 60, 0, 40, 30, 40];
        assert!(health.is_helped(&bandage));
        health.heal(&bandage);
        assert_eq!((health.left[0], health.left[3]), (35, 40));
        assert_eq!(health.left[2], 0, "that takes more");
        assert_eq!(health.left[1] + health.left[4], 120);
        assert!(health.left[1] > 75 && health.left[4] > 32);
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
    fn one_broken_limb_is_mended_after_the_other_as_far_as_it_goes() {
        let mend = |heals| {
            let mut health = Health {
                left: [35, 90, 0, 0, 0, 0],
                ..Health::default()
            };
            health.heal(&Medicine {
                heals,
                mends: true,
                takes: 1,
            });
            assert_eq!(health.left[..2], [35, 90]);
            [2, 3, 4, 5].map(|limb| health.left[limb])
        };
        assert_eq!(mend(5), [5, 0, 0, 0]);
        // One is no longer weak with 11, and then it is the turn of the next.
        assert_eq!(mend(15), [11, 4, 0, 0]);
        assert_eq!(mend(44), [11, 11, 11, 11]);
        assert_eq!(mend(48), [12, 12, 12, 12]);
    }

    #[test]
    fn a_mask_is_only_in_the_way_of_what_comes_from_the_front() {
        let mask = Armour {
            holds: 60,
            rating: 26,
        };
        let mut health = with(Limb::Head, 50, 26);
        health.plates[MASK] = mask;
        // It takes all of it, and what is left goes to the helmet.
        assert_eq!(health.hurt(Limb::Head, FRONT, 40, 20).damage, 0);
        assert_eq!(
            (health.plates[MASK].holds, health.armour[0].holds),
            (20, 50)
        );
        assert_eq!(health.hurt(Limb::Head, FRONT, 40, 20).damage, 0);
        assert_eq!((health.plates[MASK].holds, health.armour[0].holds), (0, 30));
        // From behind there is only the helmet, and the torso has nothing of either.
        health.plates[MASK] = mask;
        health.hurt(Limb::Head, Side::Back, 20, 20);
        assert_eq!(
            (health.plates[MASK].holds, health.armour[0].holds),
            (60, 10)
        );
        assert_eq!(health.hurt(Limb::Torso, FRONT, 20, 20).damage, 20);
        health.club(Limb::Head, FRONT, 30);
        assert!(health.plates[MASK].holds < 60 && health.armour[0].holds == 10);
    }

    #[test]
    fn a_broken_leg_does_not_protect_the_rest() {
        let mut health = Health::default();
        for _ in 0..2 {
            assert!(!health.hurt(Limb::LeftLeg, FRONT, 35, 0).killed);
        }
        assert!(health.is_broken(Limb::LeftLeg) && !health.is_dead());
        assert_eq!(health.left(Limb::Torso), 60);
        assert_eq!(health.left(Limb::RightLeg), 40, "that is another one");
        assert_eq!(health.broken(Limb::LEGS), 1);
        assert_eq!(health.broken(Limb::ARMS), 0);
        health.hurt(Limb::LeftLeg, FRONT, 35, 0);
        assert!(health.hurt(Limb::LeftLeg, FRONT, 35, 0).killed);
    }
}
