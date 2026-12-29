use crate::wire::wire;

/// One magazine, and what is left in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Magazine {
    /// Tells what it fits.
    pub kind: u8,
    pub holds: u8,
    pub rounds: u8,
    /// The kind of round in it. For a tube, the kind that it began with.
    pub round: u8,
    /// The kind of tracers among them, if there are any. [`is_traced`] says which.
    pub tracer: Option<u8>,
    /// Tells where in the backpack it is, for whoever keeps that. One in a gun is nowhere.
    pub id: Option<u32>,
}

/// Whether the round at this place in a magazine with tracers among the others is one of them, counted
/// from 0 at the bottom: every third is. As the last in is the first out, that needs no other memory.
pub fn is_traced(place: u16) -> bool {
    place % 3 == 2
}

/// What a look at a magazine tells: never a number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fullness {
    Empty,
    NearlyEmpty,
    AboutHalf,
    NearlyFull,
    Full,
}

impl Magazine {
    /// Everything about it as one number, which is never 0.
    pub(super) fn number(self) -> u32 {
        let round = self.round.saturating_add(1);
        u32::from_le_bytes([round, self.kind, self.holds, self.rounds])
    }

    /// The kind of round at this place, counted from 0 at the bottom.
    pub(super) fn round_at(self, place: u8) -> u8 {
        let tracer = self.tracer.filter(|_| is_traced(place.into()));
        tracer.unwrap_or(self.round)
    }

    /// The tracers in it as one number, which is 0 for none.
    pub(super) fn traced(self) -> u32 {
        self.tracer.map_or(0, |kind| u32::from(kind) + 1)
    }

    pub fn fullness(self) -> Fullness {
        let (rounds, holds) = (u16::from(self.rounds), u16::from(self.holds));
        match rounds * 4 {
            0 => Fullness::Empty,
            _ if rounds >= holds => Fullness::Full,
            four if four <= holds => Fullness::NearlyEmpty,
            four if four >= holds * 3 => Fullness::NearlyFull,
            _ => Fullness::AboutHalf,
        }
    }
}

/// The magazines that are carried but not in a gun.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Magazines([Option<Magazine>; Self::MOST + 2]);

impl Magazines {
    /// To begin with. There is room for two more, the ones in the guns.
    pub const MOST: usize = 25;

    /// From now on there are these beside the ones that are nowhere in the backpack, which are
    /// in the hands just then. If those are not `busy`, one that is there now and was not before is
    /// the one from the hands: it was put away, and is not in both.
    pub(super) fn restock(&mut self, magazines: impl IntoIterator<Item = Magazine>, busy: bool) {
        let mut nowhere: Vec<_> = self.iter().filter(|m| m.id.is_none()).collect();
        let mut all = Self::new(magazines);
        for new in all.iter().filter(|_| !busy) {
            if self.iter().all(|m| m.id != new.id) {
                let put_away = |m: &Magazine| Magazine { id: new.id, ..*m } == new;
                let at = nowhere.iter().position(put_away);
                at.map(|at| nowhere.remove(at));
            }
        }
        for magazine in nowhere.into_iter().take(2) {
            all.put(magazine);
        }
        *self = all;
    }

    /// What came out of the gun goes where the one was that went into it.
    pub(super) fn takes_place(&mut self, kind: u8, id: Option<u32>) {
        let mut all = self.0.iter_mut().flatten();
        if let Some(out) = all.find(|m| m.kind == kind && m.id.is_none()) {
            out.id = id;
        }
    }

    /// Any beyond [`Self::MOST`] are left behind.
    pub fn new(magazines: impl IntoIterator<Item = Magazine>) -> Self {
        let mut all = Self::default();
        for (place, magazine) in all.0.iter_mut().zip(magazines).take(Self::MOST) {
            *place = Some(magazine);
        }
        all
    }

    pub fn iter(&self) -> impl Iterator<Item = Magazine> + '_ {
        self.0.iter().copied().flatten()
    }

    pub(super) fn put(&mut self, magazine: Magazine) {
        let free = self.0.iter_mut().find(|place| place.is_none());
        *free.expect("a place for each magazine") = Some(magazine);
    }

    /// The one that comes next, unless all are empty: of those that fit, the fullest with this
    /// kind of round, or else the fullest there is.
    pub(super) fn next(&self, fits: impl Fn(Magazine) -> bool, round: u8) -> Option<Magazine> {
        let helps = self.iter().filter(|m| fits(*m) && m.rounds > 0);
        helps.max_by_key(|m| (m.round == round, m.rounds))
    }

    /// Take out the one that comes next.
    pub(super) fn take(&mut self, fits: impl Fn(Magazine) -> bool, round: u8) -> Option<Magazine> {
        let next = self.next(fits, round)?;
        self.0
            .iter_mut()
            .find(|place| **place == Some(next))?
            .take()
    }

    /// Everything about them as numbers, to compare them by.
    pub(super) fn numbers(&self) -> impl Iterator<Item = u32> + '_ {
        let id = |magazine: Magazine| magazine.id.map_or(0, |id| id.wrapping_add(1));
        self.0.iter().flat_map(move |place| {
            [
                place.map_or(0, Magazine::number),
                place.map_or(0, Magazine::traced),
                place.map_or(0, id),
            ]
        })
    }
}

wire!(struct Magazine { kind, holds, rounds, round, tracer, id });
wire!(
    enum Fullness {
        Empty,
        NearlyEmpty,
        AboutHalf,
        NearlyFull,
        Full,
    }
);
wire!(struct Magazines(one));

#[cfg(test)]
mod tests {
    use super::*;

    fn magazine(kind: u8, rounds: u8) -> Magazine {
        Magazine {
            kind,
            holds: 15,
            rounds,
            round: 0,
            tracer: None,
            id: None,
        }
    }

    fn of(kind: u8) -> impl Fn(Magazine) -> bool {
        move |magazine| magazine.kind == kind
    }

    #[test]
    fn what_was_put_away_is_not_in_the_hands_any_more() {
        let of = |id| Magazine {
            id,
            ..magazine(0, 7)
        };
        let ids = |all: &Magazines| all.iter().map(|m| m.id).collect::<Vec<_>>();
        let hands = Magazines::new([of(Some(1)), of(None)]);
        // It has no room, or the hands are still at it.
        let mut all = hands;
        all.restock([of(Some(1))], false);
        assert_eq!(ids(&all), [Some(1), None]);
        all.restock([of(Some(1)), of(Some(5))], true);
        assert_eq!(ids(&all), [Some(1), Some(5), None]);
        let mut all = hands;
        all.restock([of(Some(1)), of(Some(5))], false);
        assert_eq!(ids(&all), [Some(1), Some(5)]);
    }

    #[test]
    fn a_look_tells_roughly() {
        let look = |rounds| magazine(0, rounds).fullness();
        assert_eq!(look(0), Fullness::Empty);
        assert_eq!(
            (look(1), look(3)),
            (Fullness::NearlyEmpty, Fullness::NearlyEmpty)
        );
        assert_eq!(
            (look(4), look(11)),
            (Fullness::AboutHalf, Fullness::AboutHalf)
        );
        assert_eq!(
            (look(12), look(14)),
            (Fullness::NearlyFull, Fullness::NearlyFull)
        );
        assert_eq!(look(15), Fullness::Full);
    }

    #[test]
    fn the_fullest_that_fits_comes_first() {
        let mut all = Magazines::new([magazine(0, 3), magazine(1, 15), magazine(0, 9)]);
        assert_eq!(all.take(of(0), 0), Some(magazine(0, 9)));
        assert_eq!(all.take(of(0), 0), Some(magazine(0, 3)));
        assert_eq!(all.take(of(0), 0), None);
        all.put(magazine(0, 0));
        assert_eq!(all.next(of(1), 0), Some(magazine(1, 15)));
        assert_eq!(all.take(of(0), 0), None, "an empty one is no help");
    }

    #[test]
    fn the_kind_that_was_in_last_comes_before_a_fuller_one() {
        let other = |rounds| Magazine {
            round: 1,
            ..magazine(0, rounds)
        };
        let mut all = Magazines::new([magazine(0, 15), other(2), other(7)]);
        assert_eq!(all.take(of(0), 1), Some(other(7)));
        assert_eq!(all.take(of(0), 1), Some(other(2)));
        assert_eq!(all.take(of(0), 1), Some(magazine(0, 15)));
    }
}
