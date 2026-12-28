use crate::player::Posture;
use crate::utils::angle::Turn;

/// What one player wants during one step.
///
/// Whole numbers only, so that it can be recorded, sent and repeated exactly.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Command {
    /// 1 forward, -1 back.
    pub forward: i8,
    /// 1 to the right, -1 to the left.
    pub right: i8,
    /// Where the player looks: 0 is towards -z, and more is to the right.
    pub yaw: Turn,
    /// How far up they look, from the horizon.
    pub pitch: Turn,
    /// Lean over: 1 to the right, -1 to the left.
    pub lean: i8,
    /// How low to be.
    pub posture: Posture,
    /// Go ahead as fast as one can.
    pub sprint: bool,
    /// The key to jump is held. Each jump takes a new press.
    pub jump: bool,
    /// Bring the eye to the sights.
    pub aiming: bool,
    /// The trigger is held. Each shot takes a new pull, unless the weapon is automatic.
    pub fire: bool,
    /// The key for the next way to fire is held.
    pub mode: bool,
    /// The key to reload is held. A short press reloads, a long one checks what is loaded.
    pub reload: bool,
    /// The key to look the weapon over is held.
    pub look_over: bool,
    /// The key to count what is in the magazine is held.
    pub count: bool,
    /// The key to look into the chamber is held.
    pub chamber: bool,
    /// The key to set the sight in the next way is held.
    pub adjust: bool,
    /// Set the sight that the eye is at one way further, or one back with -1, and not round
    /// from the last to the first.
    pub turn: i8,
    /// Set the scope that the eye is at for one step further, or for one nearer with -1.
    pub elevate: i8,
    /// The key to fold the stock, or to open it, is held.
    pub fold: bool,
    /// The key to strike with the gun is held. Each strike takes a new press.
    pub strike: bool,
    /// Whatever shines on the gun is switched on.
    pub light: bool,
    /// The weapon to have out: 0 or 1.
    pub weapon: u8,
}
