//! What time it is in the game. The rules only count steps, so they have to be told.

use std::time::{Instant, SystemTime, UNIX_EPOCH};

use backup_sim::STEP_RATE;
use backup_sim::time::Time;

/// The same for everybody, as it goes by the time of the world. Or, to try things, whatever it was
/// said to be, from when it was said.
#[derive(Clone, Copy, Debug, Default)]
pub struct Now(Option<(Time, Instant)>);

impl Now {
    pub fn said(time: Option<Time>) -> Self {
        Self(time.map(|time| (time, Instant::now())))
    }

    pub fn time(self) -> Time {
        let Some((time, since)) = self.0 else {
            let since = SystemTime::now().duration_since(UNIX_EPOCH);
            return Time::after_1970(since.map_or(0, |since| since.as_millis() as u64));
        };
        time.later((since.elapsed().as_secs_f64() * f64::from(STEP_RATE)) as u64)
    }
}
