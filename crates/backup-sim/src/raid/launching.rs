//! What leaves a launcher.

use super::shooting::Volley;
use crate::enemies::Foe;
use crate::explosives::{Live, lifted};
use crate::level::Level;
use crate::player::Round;

/// How far before the eye it is seen first, in metres.
const BEFORE: f32 = 0.6;

/// The round of this shot, if it is one that goes off.
pub(super) fn launched(level: &Level, by: u8, round: &Round, volley: &Volley) -> Option<Live> {
    let one = Live::launched(round, Foe::Player(by), volley.chances())?;
    let (eye, ahead) = volley.begins();
    let free = (level.first_hit(eye, ahead).at - eye).length() - 0.06;
    let velocity = lifted(ahead, round.speed.into(), volley.zero());
    Some(one.from(eye + ahead * BEFORE.min(free.max(0.0)), velocity))
}
