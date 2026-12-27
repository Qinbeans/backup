use super::Magazine;

/// What the rules have to know about a weapon. Times are in steps, and angles in the steps
/// of a [`Turn`](crate::utils::angle::Turn).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Weapon {
    /// From the hip to the eye. Bigger guns take longer.
    pub aim_steps: u16,
    /// Taking it out, until it can be used, and putting it away.
    pub draw: u16,
    pub stow: u16,
    /// What is in it to begin with. A tube under the barrel counts as one that stays in.
    pub magazine: Magazine,
    pub loading: Loading,
    /// How it can fire. The first is how it does to begin with.
    pub modes: [Option<Mode>; 2],
    /// From one shot to the next, at least.
    pub between_shots: u16,
    pub recoil: Recoil,
    /// How far a shot can be off to each side, from the hip and with the eye at the sights.
    pub spread: [u16; 2],
    /// How many fly out at once, and how far each can be off from the others.
    pub pellets: u8,
    pub pattern: u16,
    /// What each of them does to whoever it hits.
    pub damage: u16,
    /// Looking how much is loaded.
    pub check: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// One shot for each pull of the trigger.
    Single,
    /// For as long as the trigger is held.
    Automatic,
}

/// How rounds get into it, and how long each stage of that takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Loading {
    /// One magazine is swapped for another of its kind. Each shot brings up the next round.
    Magazines {
        out: u16,
        back_in: u16,
        slide_forward: u16,
    },
    /// Shells of its magazine's kind go into the tube one by one, and the pump, worked by
    /// hand, brings up the next.
    Shells { each: u16, pump: u16 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Recoil {
    /// How far a shot throws up the view, which does not come down again by itself.
    pub up: u16,
    /// How far it throws it to the left or right, at most.
    pub side: u16,
    /// Until the gun itself, which jumps as far again, is back in line.
    pub recover: u16,
}
