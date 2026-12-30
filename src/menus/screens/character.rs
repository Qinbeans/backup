//! The pages of the computer that are about the player, one for each name beside them.

use backup_sim::character::Stat;

use super::{Act, Page, Row, Screen, Tab};
use crate::content::looks::{self, Kind};
use crate::menus::terminal::layout::{PITCH, PLACE, TOP};

/// The page of the stats is the one that the tab opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Stats,
    Records,
    Looks(Kind),
}

/// Where the rows of the stats start, and those of looks.
pub const STATS: f32 = 80.0;
pub const LOOKS: f32 = PLACE.0;
/// How many looks there is room for.
pub const LOOKS_AT_ONCE: usize = 9;
const LOOKS_PITCH: f32 = 14.0;

impl Section {
    pub const ALL: [Self; 6] = [
        Self::Stats,
        Self::Records,
        Self::Looks(Kind::Face),
        Self::Looks(Kind::Hair),
        Self::Looks(Kind::Shirt),
        Self::Looks(Kind::Pants),
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Stats => "STATS",
            Self::Records => "RECORDS",
            Self::Looks(kind) => kind.name(),
        }
    }

    pub fn screen(self) -> Screen {
        match self {
            Self::Stats => Screen::Terminal(Tab::Character),
            Self::Records => Screen::Records,
            Self::Looks(kind) => Screen::Looks(kind),
        }
    }

    /// The one above or below it, if there is one.
    pub fn beside(self, below: bool) -> Option<Self> {
        let at = Self::ALL.iter().position(|one| *one == self)?;
        let next = if below { at + 1 } else { at.checked_sub(1)? };
        Self::ALL.get(next).copied()
    }

    /// Whether it is about the head, which is looked at from close by and without a helmet.
    pub fn is_on_head(self) -> bool {
        matches!(self, Self::Looks(Kind::Face | Kind::Hair))
    }

    pub fn page(self) -> Page {
        let page = Page {
            body: (STATS, TOP),
            pitch: PITCH,
            reach: PLACE.1 - STATS,
            ..Page::default()
        };
        match self {
            Self::Stats => {
                let spend = |stat| Row::Choice(stat_name(stat), Act::Spend(stat));
                let rows = Stat::ALL.into_iter().map(spend).collect();
                Page { rows, ..page }
            }
            Self::Records => page,
            Self::Looks(kind) => {
                let count = looks::all(kind).len();
                let window = if count > LOOKS_AT_ONCE {
                    LOOKS_AT_ONCE
                } else {
                    0
                };
                Page {
                    rows: (0..count).map(Row::Look).collect(),
                    body: (LOOKS, TOP),
                    pitch: LOOKS_PITCH,
                    reach: PLACE.1 - LOOKS,
                    window,
                    ..page
                }
            }
        }
    }
}

pub fn stat_name(stat: Stat) -> &'static str {
    match stat {
        Stat::Strength => "STRENGTH",
        Stat::Dexterity => "DEXTERITY",
        Stat::Agility => "AGILITY",
        Stat::Stamina => "STAMINA",
        Stat::Intelligence => "INTELLIGENCE",
        Stat::Charisma => "CHARISMA",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_page_is_beside_the_next() {
        let mut section = Section::Stats;
        assert_eq!(section.beside(false), None);
        let mut seen = vec![section];
        while let Some(next) = section.beside(true) {
            assert_eq!(next.beside(false), Some(section));
            assert_eq!(next.screen().section(), Some(next));
            assert_eq!(next.screen().tab(), Some(Tab::Character));
            section = next;
            seen.push(next);
        }
        assert_eq!(seen, Section::ALL);
        assert_eq!(Screen::Terminal(Tab::Market).section(), None);
    }
}
