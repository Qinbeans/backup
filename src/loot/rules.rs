//! Whoever runs the raid, as far as things need it.

use backup_recording::Recorded;
use backup_sim::protocol::Change;
use backup_sim::raid::Raid;

use crate::content::kit::Gun;
use crate::online::book;

pub trait Rules {
    fn raid(&self) -> &Raid;

    /// A player has other things from now on. `gun` is the one that [`Change::Carry`] tells of.
    /// Returns whether it was done.
    fn change(&mut self, who: u8, change: Change, gun: Option<&Gun>) -> bool;
}

impl Rules for Raid {
    fn raid(&self) -> &Raid {
        self
    }

    fn change(&mut self, who: u8, change: Change, _: Option<&Gun>) -> bool {
        Self::change(self, who, &change)
    }
}

/// A raid alone, which is written down.
impl Rules for Recorded {
    fn raid(&self) -> &Raid {
        self
    }

    fn change(&mut self, who: u8, change: Change, gun: Option<&Gun>) -> bool {
        if who != 0 {
            return self.change_other(who, &change);
        }
        match change {
            Change::Restock {
                magazines,
                shells,
                inside,
                chambers,
            } => self.restock(magazines, shells, inside, chambers),
            Change::Carry {
                place,
                carried,
                under,
            } => {
                let carried = carried.zip(gun);
                let carried =
                    carried.map(|((weapon, loaded), gun)| (book::named(gun), weapon, loaded));
                self.carry(place, carried, under);
            }
            Change::Wear { armour, plates } => self.wear(armour, plates),
            Change::Burden(grams) => self.burden(grams),
            Change::Grenades(left) => self.grenades(left),
            Change::Treat(medicine) => return self.treat(medicine),
        }
        true
    }
}
