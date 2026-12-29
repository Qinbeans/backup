//! What is in a weapon as bytes, for a recording of the raid.

use super::{Loaded, Magazine};

impl Loaded {
    /// Everything but the magazine.
    pub fn to_bytes(self) -> [u8; 5] {
        let Self {
            chambered,
            spent,
            magazine: _,
            round,
            last,
            cleared,
            turned,
            set,
            flipped,
            aside,
        } = self;
        let is = [chambered, spent, flipped, cleared, aside];
        let is = is.into_iter().rev();
        let is = is.fold(0, |all, is| all << 1 | u8::from(is));
        [is, round, last, turned, set]
    }

    /// The same again. None if there is no such thing.
    pub fn from_bytes(bytes: [u8; 5], magazine: Option<Magazine>) -> Option<Self> {
        let [is, round, last, turned, set] = bytes;
        (is < 32).then_some(Self {
            chambered: is & 1 != 0,
            spent: is & 2 != 0,
            magazine,
            round,
            last,
            cleared: is & 8 != 0,
            turned,
            set,
            flipped: is & 4 != 0,
            aside: is & 16 != 0,
        })
    }
}
