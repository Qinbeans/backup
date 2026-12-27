use super::Magazine;

/// What the rules have to know about a weapon. Times are in steps, and angles in the steps
/// of a [`Turn`](crate::utils::angle::Turn).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Weapon {
    /// From the hip to the eye. Bigger guns take longer.
    pub aim_steps: u16,
    /// How it is fired and loaded. Without it, it can only be held.
    pub action: Option<Action>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Action {
    /// What is in it to begin with. Only others of its kind fit.
    pub magazine: Magazine,
    /// From one shot to the next, at least.
    pub between_shots: u16,
    pub recoil: Recoil,
    /// How far a shot can be off to each side, from the hip and with the eye at the sights.
    pub spread: [u16; 2],
    pub reload: Reload,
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

/// How long each stage takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reload {
    pub magazine_out: u16,
    pub magazine_in: u16,
    pub slide_forward: u16,
    /// Looking how full the magazine is.
    pub check: u16,
}
