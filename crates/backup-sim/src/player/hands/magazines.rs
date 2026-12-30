use super::mixed::Mixed;
use super::weapon::share;
use crate::wire::wire;

/// One magazine, and what is left in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Magazine {
    /// Tells what it fits.
    pub kind: u8,
    pub holds: u8,
    pub rounds: u8,
    /// The kind of the round at the bottom, or of the last that was there if it is empty.
    pub round: u8,
    /// Those further up that are of another kind.
    pub mixed: Mixed,
    /// How long it takes to change it, and to raise a gun to the eye with it in: percent of what
    /// the gun says, as a drum is heavy and in the way.
    pub change: u8,
    pub raise: u8,
    /// Tells where in the backpack it is, for whoever keeps that. One in a gun is nowhere.
    pub id: Option<u32>,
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
    /// What is in something that takes none.
    pub const NOTHING: Self = Self {
        kind: 0,
        holds: 0,
        rounds: 0,
        round: 0,
        mixed: Mixed::NONE,
        change: 100,
        raise: 100,
        id: None,
    };

    /// Everything about it as one number, which is never 0.
    pub(super) fn number(self) -> u32 {
        let round = self.round.saturating_add(1);
        u32::from_le_bytes([round, self.kind, self.holds, self.rounds])
    }

    /// The same with these kinds of rounds in it, from the bottom up.
    pub fn filled(self, kinds: impl IntoIterator<Item = u8>) -> Self {
        let mut filled = Self {
            rounds: 0,
            mixed: Mixed::NONE,
            ..self
        };
        kinds.into_iter().for_each(|kind| filled.push(kind));
        filled
    }

    /// The kinds of all rounds in it, from the bottom up.
    pub fn kinds(self) -> impl DoubleEndedIterator<Item = u8> {
        (0..self.rounds).map(move |place| self.mixed.at(place).unwrap_or(self.round))
    }

    /// The kind that comes out next.
    pub fn top(self) -> Option<u8> {
        self.kinds().next_back()
    }

    /// One more goes in on top.
    pub(super) fn push(&mut self, kind: u8) {
        if self.rounds == 0 {
            self.round = kind;
        }
        let other = (kind != self.round).then_some(kind);
        self.mixed.set(self.rounds, other);
        self.rounds = self.rounds.saturating_add(1);
    }

    /// The last that went in comes out first.
    pub(super) fn pop(&mut self) -> Option<u8> {
        let kind = self.top()?;
        self.rounds -= 1;
        self.mixed.set(self.rounds, None);
        Some(kind)
    }

    /// The rest of it, but for where it is.
    pub(super) fn burden(self) -> u32 {
        u32::from_le_bytes([self.change, self.raise, 0, 0])
    }

    /// How long changing it takes, of so many steps that the gun says.
    pub(super) fn takes(self, steps: u16) -> u16 {
        share(steps, self.change.into())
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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Magazines([Option<Magazine>; Self::MOST + 2]);

impl Default for Magazines {
    fn default() -> Self {
        Self([None; Self::MOST + 2])
    }
}

impl Magazines {
    /// To begin with: one on every tile of the largest pack, which has 50, and of the most pockets.
    /// There is room for two more, the ones in the guns.
    pub const MOST: usize = 56;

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

    /// What came out of the gun goes where the one was that went into it, if they are as large.
    /// Another needs other tiles, and is nowhere until there is room for it.
    pub(super) fn takes_place(&mut self, into: Magazine) {
        let mut all = self.0.iter_mut().flatten();
        let is_alike =
            |m: &&mut Magazine| (m.kind, m.holds) == (into.kind, into.holds) && m.id.is_none();
        if let Some(out) = all.find(is_alike) {
            out.id = into.id;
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
            let of = |tell: fn(Magazine) -> u32| place.map_or(0, tell);
            [
                of(Magazine::number),
                of(|magazine| magazine.mixed.number()),
                of(Magazine::burden),
                place.map_or(0, id),
            ]
        })
    }
}

wire!(struct Magazine { kind, holds, rounds, round, mixed, change, raise, id });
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
            mixed: Mixed::NONE,
            change: 100,
            raise: 100,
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
