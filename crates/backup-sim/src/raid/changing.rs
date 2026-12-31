//! What is done to a raid beside its steps.

use super::Raid;
use crate::explosives::GRENADES;
use crate::health::{Armour, Medicine, PLATES};
use crate::party::Out;
use crate::player::{KINDS, Loaded, Magazine, Weapon};
use crate::protocol::{Change, Snapshot};

impl Raid {
    /// A player does something with their things. Returns whether they could: the dead and those who
    /// have left cannot be treated, and nobody whom it would not help.
    pub fn change(&mut self, who: u8, change: &Change) -> bool {
        let Some(member) = self.state.players.get_mut(who) else {
            return false;
        };
        let is_there = member.is_there();
        (is_there || !matches!(change, Change::Treat(_))) && member.player.change(change)
    }

    /// Take this for how it is now. For whoever only looks at a raid that goes on somewhere else, with
    /// what they have heard of it: nothing else about it is true any more.
    pub fn show(&mut self, state: &Snapshot) {
        *self.state = *state;
    }

    /// A player gives up, or does not come back: they are gone from now on, with everything they had,
    /// and the others go on without them. Whoever may come back has no commands meanwhile, see
    /// [`Commands`](crate::protocol::Commands), and their body stays.
    pub fn give_up(&mut self, who: u8) {
        let member = self.state.players.get_mut(who);
        if let Some(member) = member.filter(|member| member.is_there()) {
            member.out = Some(Out::GaveUp);
        }
    }

    // The same as `change` for the first player, who is the only one in a raid alone.

    /// See [`Change::Wear`].
    pub fn wear(&mut self, armour: [Armour; 4], plates: [Armour; PLATES]) {
        self.change(0, &Change::Wear { armour, plates });
    }

    /// See [`Change::Restock`].
    pub fn restock(
        &mut self,
        magazines: impl IntoIterator<Item = Magazine>,
        shells: [u16; KINDS],
        inside: [Option<Magazine>; 2],
        chambers: [Option<u8>; 2],
    ) {
        let magazines = magazines.into_iter().collect();
        let change = Change::Restock {
            magazines,
            shells,
            inside,
            chambers,
        };
        self.change(0, &change);
    }

    /// See [`Change::Carry`].
    pub fn carry(&mut self, place: u8, carried: Option<(Weapon, Loaded)>, under: Option<Weapon>) {
        let change = Change::Carry {
            place,
            carried,
            under,
        };
        self.change(0, &change);
    }

    /// See [`Change::Burden`].
    pub fn burden(&mut self, grams: u32) {
        self.change(0, &Change::Burden(grams));
    }

    /// See [`Change::Grenades`].
    pub fn grenades(&mut self, left: [u8; GRENADES]) {
        self.change(0, &Change::Grenades(left));
    }

    /// See [`Change::Treat`]. Returns whether they begin.
    pub fn treat(&mut self, medicine: Medicine) -> bool {
        self.change(0, &Change::Treat(medicine))
    }
}
