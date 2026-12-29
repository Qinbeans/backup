//! Rounds of several kinds in one magazine or tube.

use crate::wire::{Reader, Wire, Writer, put, take};

/// The most rounds that a magazine holds.
pub const MOST: usize = 60;

/// The rounds in a magazine that are of another kind than the one at the bottom, by their places from
/// there: the kind and one more, or 0. What is not in there is 0 too, so that two with the same rounds
/// are the same.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mixed([u8; MOST]);

impl Default for Mixed {
    fn default() -> Self {
        Self::NONE
    }
}

impl Mixed {
    /// All are of one kind.
    pub const NONE: Self = Self([0; MOST]);

    pub(super) fn at(&self, place: u8) -> Option<u8> {
        self.0.get(usize::from(place))?.checked_sub(1)
    }

    pub(super) fn set(&mut self, place: u8, kind: Option<u8>) {
        if let Some(at) = self.0.get_mut(usize::from(place)) {
            *at = kind.map_or(0, |kind| kind.saturating_add(1));
        }
    }

    /// Everything about it as one number, which is 0 for one kind.
    pub(super) fn number(&self) -> u32 {
        let differs = |sum: u32, kind: &u8| sum.wrapping_mul(16_777_619) ^ u32::from(*kind);
        self.0.iter().fold(0, differs)
    }
}

/// Up to the last that is different, and each after the one before it.
impl Wire for Mixed {
    fn write(&self, _: Option<&Self>, to: &mut Writer) {
        let last = self.0.iter().rposition(|kind| *kind != 0);
        let kinds = &self.0[..last.map_or(0, |last| last + 1)];
        to.number(kinds.len() as u64);
        let mut before = 0;
        for kind in kinds {
            put(kind, Some(&before), to);
            before = *kind;
        }
    }

    fn read(_: Option<&Self>, from: &mut Reader) -> Option<Self> {
        let count = usize::try_from(from.number()?).ok()?;
        let mut mixed = Self::NONE;
        let mut before = 0;
        for kind in mixed.0.get_mut(..count)? {
            *kind = take(Some(&before), from)?;
            before = *kind;
        }
        Some(mixed)
    }
}

#[cfg(test)]
mod tests {
    use super::super::Magazine;
    use super::super::range::PISTOL;
    use super::*;

    #[test]
    fn what_went_in_last_comes_out_first() {
        let kinds = [3, 3, 1, 3, 2, 2];
        let mut magazine = PISTOL.magazine.filled(kinds);
        assert!(magazine.kinds().eq(kinds));
        assert_eq!((magazine.round, magazine.rounds), (3, 6));
        let mut out = Vec::new();
        while let Some(kind) = magazine.pop() {
            out.push(kind);
        }
        assert_eq!(out, [2, 2, 3, 1, 3, 3]);
        assert_eq!(magazine.mixed, Mixed::NONE, "nothing of them is left");
        // Another kind at the bottom, and it is like one that never had others.
        magazine.push(1);
        assert_eq!(magazine, PISTOL.magazine.filled([1]));
    }

    #[test]
    fn a_mixed_magazine_is_the_same_on_the_other_side_in_few_bytes() {
        let bytes = |magazine: Magazine| {
            let mut to = Writer::default();
            put(&magazine, Some(&PISTOL.magazine), &mut to);
            to.done()
        };
        let drum = |kinds: &[u8]| Magazine {
            holds: 60,
            ..PISTOL
                .magazine
                .filled(kinds.iter().copied().cycle().take(60))
        };
        for (kinds, most) in [(&[0][..], 8), (&[0, 0, 4], 56), (&[1, 2, 3], 80)] {
            let magazine = drum(kinds);
            let sent = bytes(magazine);
            assert!(sent.len() <= most, "{kinds:?}: {}", sent.len());
            let read = take(Some(&PISTOL.magazine), &mut Reader::new(&sent));
            assert_eq!(read, Some(magazine));
        }
        let differs = |kinds: &[u8]| drum(kinds).mixed.number();
        assert_ne!(differs(&[0, 0, 4]), differs(&[0, 4, 0]));
        // There is no such magazine.
        let mut to = Writer::default();
        to.number(MOST as u64 + 1);
        assert_eq!(Mixed::read(None, &mut Reader::new(&to.done())), None);
    }
}
