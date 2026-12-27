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
    /// Bring the eye to the sights.
    pub aiming: bool,
    /// The trigger is held. Each shot takes a new pull.
    pub fire: bool,
    /// The key to reload is held. A short press reloads, a long one checks the magazine.
    pub reload: bool,
    /// The weapon to have out: 0 or 1.
    pub weapon: u8,
}
