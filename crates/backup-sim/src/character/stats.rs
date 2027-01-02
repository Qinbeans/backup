use crate::player::Weapon;
use crate::wire::wire;

/// What somebody can get better at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stat {
    /// How much they can carry before it slows them down.
    Strength,
    /// How they handle guns.
    Dexterity,
    /// How fast they are.
    Agility,
    /// How long they can sprint.
    Stamina,
    /// What they can make at the workbench.
    Intelligence,
    /// Which traders deal with them, and what those sell them.
    Charisma,
}

impl Stat {
    pub const ALL: [Self; 6] = [
        Self::Strength,
        Self::Dexterity,
        Self::Agility,
        Self::Stamina,
        Self::Intelligence,
        Self::Charisma,
    ];

    /// How much of it somebody has at the start. Nobody knows them yet.
    pub const fn first(self) -> u8 {
        match self {
            Self::Charisma => 0,
            _ => Stats::FIRST,
        }
    }
}

/// How good somebody is at each, from [`Stat::first`] to [`Self::MOST`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stats([u8; Stat::ALL.len()]);

/// What somebody carries without being slowed down, in grams, at the start and with each
/// point of strength.
const CARRIES: u32 = 15_000;
const MORE: u32 = 5_000;
/// How much slower every kilogram above that makes them, and the least that is left, in
/// percent.
const KILOGRAM_SLOWS: u32 = 3;
const SLOWEST: u32 = 50;
/// How much each point of agility adds to their speed, in percent.
const FASTER: u32 = 3;
/// Seconds that somebody can sprint for, at the start and with each point of stamina.
const SPRINTS: u32 = 9;
const LONGER: u32 = 1;
/// How much each point of dexterity takes off the time that a gun needs, off its kick and off
/// how far its shots stray, in percent.
const HANDIER: u32 = 4;

impl Default for Stats {
    fn default() -> Self {
        Self(Stat::ALL.map(Stat::first))
    }
}

impl Stats {
    /// Of each stat but charisma at the start. The numbers of guns and enemies are made for that.
    pub const FIRST: u8 = 3;
    pub const MOST: u8 = 10;
    /// How many points there are to spend in all, until each is as high as it gets.
    pub const POINTS: u32 = {
        let (mut points, mut at) = (0, 0);
        while at < Stat::ALL.len() {
            points += (Self::MOST - Stat::ALL[at].first()) as u32;
            at += 1;
        }
        points
    };

    /// In the order of [`Stat::ALL`]. None if one of them is not possible.
    pub fn new(all: [u8; Stat::ALL.len()]) -> Option<Self> {
        let mut each = Stat::ALL.iter().zip(all);
        each.all(|(stat, n)| (stat.first()..=Self::MOST).contains(&n))
            .then_some(Self(all))
    }

    pub fn all(self) -> [u8; Stat::ALL.len()] {
        self.0
    }

    pub fn get(self, stat: Stat) -> u8 {
        self.0[stat as usize]
    }

    /// The same, one better at something, if that is possible.
    pub fn with_more(mut self, stat: Stat) -> Option<Self> {
        self.raise(stat).then_some(self)
    }

    pub(super) fn raise(&mut self, stat: Stat) -> bool {
        let points = &mut self.0[stat as usize];
        let can = *points < Self::MOST;
        *points += u8::from(can);
        can
    }

    pub(super) fn spent(self) -> u32 {
        let each = Stat::ALL.iter().zip(self.0);
        each.map(|(stat, n)| u32::from(n - stat.first())).sum()
    }

    fn above_first(self, stat: Stat) -> u32 {
        u32::from(self.get(stat).saturating_sub(stat.first()))
    }

    /// How many grams do not slow them down.
    pub fn carries(self) -> u32 {
        CARRIES + MORE * self.above_first(Stat::Strength)
    }

    /// How fast they are with so many grams on them, in percent of the usual speed.
    pub fn speed(self, grams: u32) -> u32 {
        let fast = 100 + FASTER * self.above_first(Stat::Agility);
        let over = grams.saturating_sub(self.carries());
        let left = 100u32.saturating_sub(over.saturating_mul(KILOGRAM_SLOWS) / 1000);
        fast * left.max(SLOWEST) / 100
    }

    /// How many seconds they can sprint for, once they have all their breath.
    pub fn sprints(self) -> u32 {
        SPRINTS + LONGER * self.above_first(Stat::Stamina)
    }

    /// What is left of the time that a gun needs, of its kick and of how far its shots
    /// stray, in percent.
    pub fn handling(self) -> u32 {
        100 - HANDIER * self.above_first(Stat::Dexterity)
    }

    /// The best that somebody makes at the workbench.
    pub fn crafts(self) -> u8 {
        self.get(Stat::Intelligence)
    }

    /// How far traders trust them: what asks for more is closed to them.
    pub fn charms(self) -> u8 {
        self.get(Stat::Charisma)
    }

    /// The weapon as it is in their hands.
    pub fn handle(self, weapon: Weapon) -> Weapon {
        weapon.handled(self.handling())
    }
}

wire!(struct Stats(one));

#[cfg(test)]
mod tests {
    use super::*;

    fn with(stat: Stat, points: u8) -> Stats {
        let mut all = Stats::default().all();
        all[stat as usize] = points;
        Stats::new(all).unwrap()
    }

    #[test]
    fn a_beginner_is_the_measure_of_everything() {
        let first = Stats::default();
        assert_eq!((first.speed(0), first.handling()), (100, 100));
        assert_eq!(first.speed(first.carries()), 100);
    }

    #[test]
    fn each_makes_something_better() {
        let (weak, strong) = (Stats::default(), with(Stat::Strength, Stats::MOST));
        let heavy = 23_000;
        assert_eq!(weak.speed(heavy), 76);
        assert_eq!(strong.speed(heavy), 100);
        // The heaviest armour there is, with a rifle and all that goes with it, and room for loot.
        assert_eq!((strong.carries(), strong.speed(36_000)), (50_000, 100));
        assert_eq!(weak.speed(u32::MAX / 4), 50, "never quite still");
        assert_eq!(with(Stat::Agility, Stats::MOST).speed(0), 121);
        assert_eq!(with(Stat::Dexterity, Stats::MOST).handling(), 72);
        assert_eq!((weak.sprints(), with(Stat::Stamina, 10).sprints()), (9, 16));
        assert_eq!(with(Stat::Intelligence, 7).crafts(), 7);
        assert_eq!((weak.charms(), with(Stat::Charisma, 9).charms()), (0, 9));
    }

    #[test]
    fn what_is_not_possible_is_refused() {
        assert_eq!(Stats::new([Stats::FIRST - 1, 3, 3, 3, 3, 0]), None);
        assert_eq!(Stats::new([3, 3, 3, 3, 3, Stats::MOST + 1]), None);
        let most = with(Stat::Agility, Stats::MOST);
        assert_eq!(most.with_more(Stat::Agility), None);
        let more = most.with_more(Stat::Strength).unwrap();
        assert_eq!(more.get(Stat::Strength), Stats::FIRST + 1);
    }
}
