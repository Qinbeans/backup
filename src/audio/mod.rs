//! What is heard: which sound, when and how loud. The rules know nothing of it.

use beam::{Manager, MusicPlayer};

use crate::config::paths;
use crate::logging::events;

mod bank;
mod blasts;
mod cues;
mod echo;
mod music;
mod raid;
mod turns;

pub use bank::Bank;
pub use music::Music;
pub use raid::{Loading, Present, Sounds};

/// The manager, if sound can be played here at all. A computer without a sound card, or with
/// one that is taken, is no reason not to play.
pub fn device(manager: &Manager) -> Option<&Manager> {
    let song = paths::core_pack().ok()?.join("music/faraway.ogg");
    match MusicPlayer::new(manager, "test", song.to_str()?) {
        Ok(_) => Some(manager),
        Err(error) => {
            tracing::warn!(event = events::NO_SOUND, reason = %error);
            None
        }
    }
}
