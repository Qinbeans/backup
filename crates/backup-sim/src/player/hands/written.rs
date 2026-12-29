//! What is in a weapon as bytes, for a recording of the raid.

use super::{Loaded, Magazine, TUBE};

impl Loaded {
    /// Everything but the magazine.
    pub fn to_bytes(self) -> [u8; 5 + TUBE] {
        let Self {
            chambered,
            spent,
            magazine: _,
            round,
            last,
            under,
            turned,
            set,
            flipped,
            aside,
        } = self;
        let mut bytes = [0; 5 + TUBE];
        let is = u8::from(chambered)
            | u8::from(spent) << 1
            | u8::from(flipped) << 2
            | u8::from(aside) << 3;
        bytes[..5].copy_from_slice(&[is, round, last, turned, set]);
        bytes[5..].copy_from_slice(&under);
        bytes
    }

    /// The same again. None if there is no such thing.
    pub fn from_bytes(bytes: [u8; 5 + TUBE], magazine: Option<Magazine>) -> Option<Self> {
        let [is, round, last, turned, set, under @ ..] = bytes;
        (is < 16).then_some(Self {
            chambered: is & 1 != 0,
            spent: is & 2 != 0,
            magazine,
            round,
            last,
            under,
            turned,
            set,
            flipped: is & 4 != 0,
            aside: is & 8 != 0,
        })
    }
}
