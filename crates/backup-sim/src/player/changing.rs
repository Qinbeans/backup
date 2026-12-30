//! What a player does with their things beside the commands of each step.

use super::{Player, Treating};
use crate::protocol::Change;

impl Player {
    /// Returns whether it could be done.
    pub(crate) fn change(&mut self, change: &Change) -> bool {
        match change {
            Change::Restock {
                magazines,
                shells,
                inside,
                chambers,
            } => {
                let magazines = magazines.iter().copied();
                self.hands.restock(magazines, *shells, *inside, *chambers);
            }
            Change::Carry {
                place,
                carried,
                under,
            } => {
                let carried = carried.map(|(weapon, loaded)| (self.stats.handle(weapon), loaded));
                let under = under.map(|under| self.stats.handle(under));
                self.hands.carry(*place, carried, under);
            }
            Change::Wear { armour, plates } => {
                (self.health.armour, self.health.plates) = (*armour, *plates);
            }
            Change::Grenades(left) => self.grenades.restock(*left),
            Change::Burden(grams) => self.grams = *grams,
            Change::Treat(medicine) => {
                if self.treating.is_some()
                    || self.grenades.is_busy()
                    || !self.health.is_helped(medicine)
                {
                    return false;
                }
                let (medicine, done) = (*medicine, 0);
                self.treating = Some(Treating { medicine, done });
            }
        }
        true
    }
}
