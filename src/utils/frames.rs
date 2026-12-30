//! Counting and timing frames, and stopping or taking a picture at one of them.

use std::path::PathBuf;

use beam::Manager;

use crate::logging::events;

/// Seconds between two reports of frame times.
const REPORT_EVERY: f32 = 10.0;
/// Longer than this, in milliseconds, and a frame counts as slow.
const SLOW: f32 = 1000.0 / 30.0;
/// The frame to take a picture of if there is no last one.
const PICTURED: u32 = 60;

#[derive(Debug)]
pub struct Frames {
    limit: Option<u32>,
    shot: Option<PathBuf>,
    /// More pictures of the same run, each of the frame with this number.
    also: Vec<u32>,
    count: u32,
    /// In milliseconds, since the last report, each with the number of its frame.
    times: Vec<(f32, u32)>,
    rate: Rate,
}

/// How many frames there are in a second, told often enough to follow and seldom enough to read.
#[derive(Clone, Copy, Debug, Default)]
struct Rate {
    frames: u32,
    seconds: f32,
    told: Option<u32>,
}

impl Rate {
    /// Seconds between two numbers.
    const EVERY: f32 = 0.5;

    fn count(&mut self, delta: f32) {
        self.frames += 1;
        self.seconds += delta;
        if self.seconds >= Self::EVERY {
            self.told = Some((self.frames as f32 / self.seconds).round() as u32);
            (self.frames, self.seconds) = (0, 0.0);
        }
    }
}

impl Frames {
    pub fn new(limit: Option<u32>, shot: Option<PathBuf>, also: Vec<u32>) -> Self {
        Self {
            limit,
            shot,
            also,
            count: 0,
            times: Vec::new(),
            rate: Rate::default(),
        }
    }

    /// To be called in every frame's update, with the seconds the last one took.
    pub fn tick(&mut self, delta: f32, manager: &Manager) {
        self.count += 1;
        // The first has no frame before it to have taken any time.
        if self.count > 1 {
            self.rate.count(delta);
            self.times.push((delta * 1000.0, self.count - 1));
        }
        if self.times.iter().map(|(ms, _)| ms).sum::<f32>() >= REPORT_EVERY * 1000.0 {
            self.report();
        }
        if let Some(path) = &self.shot
            && self.also.contains(&self.count)
        {
            let path = path.with_extension(format!("{}.png", self.count));
            manager.save_screenshot(&path.to_string_lossy());
        }
        if self.count == self.limit.unwrap_or(PICTURED) {
            // Saved once this frame is finished, which it still is after closing.
            if let Some(path) = self.shot.take() {
                manager.save_screenshot(&path.to_string_lossy());
            }
        }
        if self.limit.is_some_and(|limit| self.count >= limit) {
            manager.close();
        }
    }

    /// How many there were in a second lately, once that is known.
    pub fn per_second(&self) -> Option<u32> {
        self.rate.told
    }

    fn report(&mut self) {
        let mut times = std::mem::take(&mut self.times);
        if times.is_empty() {
            return;
        }
        times.sort_by(|a, b| a.0.total_cmp(&b.0));
        let round = |(ms, _): (f32, u32)| (f64::from(ms) * 100.0).round() / 100.0;
        tracing::info!(
            event = events::FRAME_TIMES,
            frames = times.len(),
            median_ms = round(times[times.len() / 2]),
            p95_ms = round(times[times.len() * 95 / 100]),
            worst_ms = round(times[times.len() - 1]),
            worst_frame = times[times.len() - 1].1,
            slow_frames = times.iter().filter(|(ms, _)| *ms > SLOW).count(),
        );
    }
}

/// What is left over is reported when the game closes.
impl Drop for Frames {
    fn drop(&mut self) {
        self.report();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_are_counted_over_half_a_second() {
        let mut rate = Rate::default();
        rate.count(0.1);
        assert_eq!(rate.told, None);
        (0..70).for_each(|_| rate.count(1.0 / 120.0));
        // The slow one still counts in the first number.
        assert!(rate.told < Some(120));
        (0..70).for_each(|_| rate.count(1.0 / 120.0));
        assert_eq!(rate.told, Some(120));
    }
}
