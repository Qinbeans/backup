//! Rails: rows of slots along a gun, in which sights, lights and grips are clamped. There is room for as
//! many as fit beside each other.

/// Where on a gun a rail is, seen by whoever holds it. Holes in a handguard are like a rail as well: a
/// section of rail is bolted into some of them, and that is a rail itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Side {
    Top,
    Right,
    Left,
    Below,
    RightHoles,
    LeftHoles,
    LowerHoles,
}

impl Side {
    pub const ALL: [Self; 7] = [
        Self::Top,
        Self::Right,
        Self::Left,
        Self::Below,
        Self::RightHoles,
        Self::LeftHoles,
        Self::LowerHoles,
    ];

    pub fn is_holes(self) -> bool {
        self.rail() != self
    }

    /// The side of a rail that is on a section in these holes, and of a rail that one itself.
    pub fn rail(self) -> Self {
        match self {
            Self::RightHoles => Self::Right,
            Self::LeftHoles => Self::Left,
            Self::LowerHoles => Self::Below,
            other => other,
        }
    }
}

/// Some of the slots along one side of a gun, from the rear to the front. Those of all its rails there
/// count on, also over a gap between two of them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Slots(u128);

impl Slots {
    /// There are no more than that along any gun.
    pub const MOST: u8 = 128;
    pub const NONE: Self = Self(0);

    /// So many beside each other. What would be beyond the last there can be is left out.
    pub fn row(first: u8, count: u8) -> Self {
        let all = match count {
            0 => 0,
            count if count >= Self::MOST => u128::MAX,
            count => (1 << count) - 1,
        };
        Self(all.checked_shl(first.into()).unwrap_or(0))
    }

    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    pub fn count(self) -> u8 {
        self.0.count_ones() as u8
    }

    pub fn with(self, others: Self) -> Self {
        Self(self.0 | others.0)
    }

    pub fn without(self, others: Self) -> Self {
        Self(self.0 & !others.0)
    }

    /// Whether all of the others are among these.
    pub fn hold(self, others: Self) -> bool {
        others.without(self).is_empty()
    }

    /// How many there are beside each other at most.
    pub fn longest(self) -> u8 {
        let (mut left, mut long) = (self.0, 0);
        while left != 0 {
            left &= left << 1;
            long += 1;
        }
        long
    }

    pub fn first(self) -> Option<u8> {
        (self.0 != 0).then(|| self.0.trailing_zeros() as u8)
    }

    pub fn last(self) -> Option<u8> {
        (self.0 != 0).then(|| 127 - self.0.leading_zeros() as u8)
    }

    pub fn meet(self, others: Self) -> bool {
        self.0 & others.0 != 0
    }

    pub fn each(self) -> impl Iterator<Item = u8> {
        (0..Self::MOST).filter(move |slot| self.0 >> slot & 1 == 1)
    }
}

/// How far a part reaches along a rail, in slots behind and ahead of the one that it is said to be in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Reach {
    /// What holds it, which needs a slot everywhere.
    pub clamp: [u8; 2],
    /// All of it. It can stand out over the end of a rail, but nothing else can be there.
    pub whole: [u8; 2],
}

impl Reach {
    fn over([behind, ahead]: [u8; 2], slot: u8) -> Slots {
        let first = slot.saturating_sub(behind);
        let count = slot.saturating_add(ahead) - first;
        Slots::row(first, count.saturating_add(1))
    }

    /// All that it is over there. What would be behind the first slot takes nothing from anybody.
    pub fn covered(self, slot: u8) -> Slots {
        Self::over(self.whole, slot)
    }

    /// Whether a rail holds it there: with all of its clamp, or, if that is longer than any row, with all
    /// of a row that is at least half as long.
    fn is_held(self, slot: u8, rail: Slots) -> bool {
        let [behind, ahead] = self.clamp;
        let long = behind + ahead + 1;
        let is_whole = slot >= behind && slot.saturating_add(ahead) < Slots::MOST;
        let clamp = Self::over(self.clamp, slot);
        if is_whole && rail.hold(clamp) {
            return true;
        }
        let under = Slots(rail.0 & clamp.0);
        let ends = Slots(under.0 << 1 | under.0 >> 1).without(under);
        under.count() * 2 >= long && !ends.meet(rail) && rail.longest() < long
    }

    /// Whether it can be there, on a rail with these slots, beside parts that cover those.
    pub fn fits(self, slot: u8, rail: Slots, taken: Slots) -> bool {
        self.is_held(slot, rail) && !self.covered(slot).meet(taken)
    }

    /// The slot nearest to the wanted one in which it can be, and of two the one further back.
    pub fn nearest(self, wanted: u8, rail: Slots, taken: Slots) -> Option<u8> {
        let there = (0..Slots::MOST).filter(|slot| self.fits(*slot, rail, taken));
        there.min_by_key(|slot| slot.abs_diff(wanted))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// As long as a holo sight, of 11 slots.
    const HOLO: Reach = Reach {
        clamp: [5, 5],
        whole: [5, 5],
    };
    /// A torch: its front is ahead of what holds it.
    const TORCH: Reach = Reach {
        clamp: [3, 2],
        whole: [3, 6],
    };

    #[test]
    fn rows_are_as_long_as_they_say_and_end_at_the_last_slot() {
        assert_eq!(Slots::row(3, 4).each().collect::<Vec<_>>(), [3, 4, 5, 6]);
        assert_eq!(Slots::row(0, 0), Slots::NONE);
        assert_eq!(Slots::row(0, 128).count(), 128);
        assert_eq!(Slots::row(120, 20).each().last(), Some(127));
        assert!(Slots::row(200, 5).is_empty());
    }

    #[test]
    fn as_many_go_on_a_rail_as_there_is_room_for() {
        let rail = Slots::row(0, 53);
        let mut taken = Slots::NONE;
        let mut slots = Vec::new();
        while let Some(slot) = HOLO.nearest(0, rail, taken) {
            taken = taken.with(HOLO.covered(slot));
            slots.push(slot);
        }
        assert_eq!(
            slots,
            [5, 16, 27, 38],
            "four times 11 slots, and 9 are left"
        );
        assert_eq!(rail.without(taken).count(), 9);
    }

    #[test]
    fn two_parts_cannot_be_in_one_slot() {
        let (rail, other) = (Slots::row(0, 40), HOLO.covered(20));
        for slot in 0..40 {
            let is_apart = u8::abs_diff(slot, 20) > 10;
            let is_on = (5..=34).contains(&slot);
            assert_eq!(HOLO.fits(slot, rail, other), is_apart && is_on, "{slot}");
        }
    }

    #[test]
    fn what_holds_it_needs_a_rail_everywhere_and_the_rest_does_not() {
        let rail = Slots::row(10, 8);
        assert!(TORCH.fits(15, rail, Slots::NONE), "its front stands out");
        assert!(!TORCH.fits(16, rail, Slots::NONE));
        assert!(!TORCH.fits(12, rail, Slots::NONE));
        // But nothing else can be where its front is.
        let ahead = Slots::row(20, 3);
        assert!(!TORCH.fits(15, rail, ahead) && TORCH.fits(13, rail, ahead));
    }

    #[test]
    fn nothing_is_clamped_over_a_gap() {
        let rail = Slots::row(0, 20).with(Slots::row(24, 20));
        for slot in HOLO.covered(21).each() {
            assert!((16..=26).contains(&slot));
        }
        assert!(!HOLO.fits(21, rail, Slots::NONE));
        assert_eq!(HOLO.nearest(18, rail, Slots::NONE), Some(14));
        assert_eq!(HOLO.nearest(26, rail, Slots::NONE), Some(29));
    }

    #[test]
    fn of_two_as_near_it_is_the_one_further_back() {
        let (rail, taken) = (Slots::row(0, 60), HOLO.covered(30));
        assert_eq!(HOLO.nearest(30, rail, taken), Some(19));
    }

    #[test]
    fn there_is_no_room_where_there_is_no_rail() {
        assert_eq!(HOLO.nearest(9, Slots::NONE, Slots::NONE), None);
        assert_eq!(HOLO.nearest(5, Slots::row(0, 4), Slots::NONE), None);
        let all = Slots::row(0, 128);
        assert!(!HOLO.fits(3, all, Slots::NONE), "behind the first slot");
        assert!(!HOLO.fits(125, all, Slots::NONE), "ahead of the last");
    }

    #[test]
    fn what_is_longer_than_the_rail_stands_out_over_both_ends() {
        let short = Slots::row(10, 9);
        let held: Vec<u8> = (0..30)
            .filter(|slot| HOLO.fits(*slot, short, Slots::NONE))
            .collect();
        assert_eq!(held, [13, 14, 15], "always over the whole rail");
        let long = short.with(Slots::row(30, 11));
        let held: Vec<u8> = (0..50)
            .filter(|slot| HOLO.fits(*slot, long, Slots::NONE))
            .collect();
        assert_eq!(held, [35], "only where there is room for all of it");
    }
}
