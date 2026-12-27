use crate::level::Surface;

/// Something that happened during a step, for the game to show, play or log.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// A foot came down.
    Footstep { surface: Surface },
    /// The player ran into something. Once per collision, not while leaning on it.
    Bumped { speed: f32 },
}
