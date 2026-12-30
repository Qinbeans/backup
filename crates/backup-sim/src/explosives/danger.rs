use super::live::{Live, NEVER};
use crate::utils::vec3::Vec3;

/// Something that lies or flies near somebody and is about to go off, as they know it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Danger {
    pub at: Vec3,
    /// How far off one had better be, in metres.
    pub wide: f32,
}

impl Danger {
    /// Nobody gets out of the way of what comes straight at them.
    pub fn of(live: &Live) -> Option<Self> {
        (live.left != NEVER && live.wakes != 0).then_some(Self {
            at: live.at,
            wide: live.fears(),
        })
    }
}
