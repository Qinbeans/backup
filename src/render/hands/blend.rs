//! Going from one movement to another without a jump. When what is wanted changes, how far
//! what is shown is from it is remembered, and dies away.

use backup_sim::utils::vec3::Vec3;

use crate::content::models::Placed;
use crate::utils::rotation::Rotation;

/// Something that is moved, with what was shown of it last.
#[derive(Clone, Copy, Debug, Default)]
pub struct Blend {
    shown: Option<Placed>,
    /// Turned and moved in a second, just now.
    speed: Off,
    /// What is left of the way from the last movement.
    left: Option<Left>,
}

/// A turn, along its axis and in degrees, and a way.
#[derive(Clone, Copy, Debug, Default)]
struct Off {
    turn: Vec3,
    by: Vec3,
}

/// How many seconds it takes to get there.
#[derive(Clone, Copy, Debug)]
pub struct Takes {
    pub turn: f32,
    /// Left and right.
    pub side: f32,
    /// Up and down, near and far.
    pub rest: f32,
}

#[derive(Clone, Copy, Debug)]
struct Left {
    from: Off,
    speed: Off,
    seconds: f32,
    takes: Takes,
}

impl Blend {
    /// From now on something else is wanted, and it takes this many seconds to get there.
    pub fn change(&mut self, wanted: Placed, takes: f32) {
        self.change_in(wanted, Takes::all(takes));
    }

    /// The same, but not all of it is there at the same time.
    pub fn change_in(&mut self, wanted: Placed, takes: Takes) {
        self.left = self.shown.map(|shown| Left {
            from: Off::between(wanted, shown),
            speed: self.speed,
            seconds: 0.0,
            takes,
        });
    }

    /// The same for what looks as it did after every turn by so many degrees. It never goes back by a whole
    /// one.
    pub fn change_alike(&mut self, wanted: Placed, takes: f32, alike: f32) {
        self.shown = self.shown.map(|shown| {
            let off = Off::between(wanted, shown);
            let turned = off.turn.length().max(0.001);
            let left = turned - (turned / alike).round() * alike;
            let turn = off.turn * (left / turned);
            Off { turn, ..off }.on(wanted)
        });
        self.change(wanted, takes);
    }

    /// How far what was shown last is from this, in metres.
    pub fn way_to(&self, wanted: Placed) -> f32 {
        self.shown
            .map_or(0.0, |shown| (wanted.by - shown.by).length())
    }

    /// Be there at once, now and next time.
    pub fn cut(&mut self) {
        *self = Self::default();
    }

    /// What to show, `delta` seconds after the last time.
    pub fn follow(&mut self, wanted: Placed, delta: f32) -> Placed {
        let mut now = wanted;
        if let Some(left) = &mut self.left {
            left.seconds += delta;
            if left.seconds < left.takes.longest() {
                now = left.off().on(wanted);
            } else {
                self.left = None;
            }
        }
        if let Some(before) = self.shown.filter(|_| delta > 0.0) {
            let Off { turn, by } = Off::between(before, now);
            self.speed = Off {
                turn: turn * (1.0 / delta),
                by: by * (1.0 / delta),
            };
        }
        self.shown = Some(now);
        now
    }
}

impl Left {
    /// It goes on as fast as it was going, and comes to rest.
    fn off(&self) -> Off {
        let along = |from: Vec3, speed: Vec3, takes: f32| {
            let part = (self.seconds / takes).min(1.0);
            let stays = (2.0 * part - 3.0) * part * part + 1.0;
            let goes = part * (1.0 - part) * (1.0 - part) * takes;
            // But not much further than it was, however fast.
            let most = from.length() * 3.0 / takes;
            let fast = speed.length();
            let speed = if fast > most {
                speed * (most / fast)
            } else {
                speed
            };
            from * stays + speed * goes
        };
        let Takes { turn, side, rest } = self.takes;
        let (from, speed) = (self.from.by, self.speed.by);
        let [across, other] = [Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 1.0)];
        let only = |of: Vec3, axes: Vec3| Vec3::new(of.x * axes.x, of.y * axes.y, of.z * axes.z);
        Off {
            turn: along(self.from.turn, self.speed.turn, turn),
            by: along(only(from, across), only(speed, across), side)
                + along(only(from, other), only(speed, other), rest),
        }
    }
}

impl Takes {
    pub const fn all(seconds: f32) -> Self {
        Self {
            turn: seconds,
            side: seconds,
            rest: seconds,
        }
    }

    fn longest(self) -> f32 {
        self.turn.max(self.side).max(self.rest)
    }
}

impl Off {
    fn between(from: Placed, to: Placed) -> Self {
        Self {
            turn: from.turn.back().then(to.turn).as_one(),
            by: to.by - from.by,
        }
    }

    fn on(self, placed: Placed) -> Placed {
        Placed {
            turn: placed.turn.then(Rotation::of_one(self.turn)),
            by: placed.by + self.by,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DELTA: f32 = 1.0 / 60.0;

    fn at(x: f32) -> Placed {
        Placed {
            turn: Rotation::about(1, x * 60.0),
            by: Vec3::new(x, 0.0, 0.0),
        }
    }

    #[test]
    fn it_leaves_slowly_arrives_slowly_and_is_there_in_time() {
        let mut blend = Blend::default();
        assert_eq!(blend.follow(at(0.0), DELTA), at(0.0));
        blend.change(at(1.0), 12.0 * DELTA);
        let way: Vec<f32> = (0..12).map(|_| blend.follow(at(1.0), DELTA).by.x).collect();
        assert!(way[0] > 0.0 && way[0] < 0.03, "{way:?}");
        assert!(way.is_sorted() && way[5] > 0.45 && way[5] < 0.55, "{way:?}");
        assert!(way[10] > 0.97);
        assert!((way[11] - 1.0).abs() < 1e-5);
    }

    #[test]
    fn a_drum_does_not_turn_back() {
        for (from, left) in [
            (0.0, 0.0),
            (60.0, 0.0),
            (180.0, 0.0),
            (70.0, 10.0),
            (110.0, -10.0),
        ] {
            let turned = |degrees| Placed {
                turn: Rotation::about(1, degrees),
                by: Vec3::ZERO,
            };
            let mut blend = Blend::default();
            blend.follow(turned(from), DELTA);
            blend.change_alike(turned(0.0), 12.0 * DELTA, 60.0);
            let off = blend.follow(turned(0.0), 0.0).turn.as_one() - turned(left).turn.as_one();
            assert!(off.length() < 0.1, "{from}: {off:?}");
        }
    }

    #[test]
    fn turned_back_halfway_it_does_not_stop_dead() {
        let mut blend = Blend::default();
        blend.follow(at(0.0), DELTA);
        blend.change(at(1.0), 12.0 * DELTA);
        let mut way: Vec<f32> = (0..6).map(|_| blend.follow(at(1.0), DELTA).by.x).collect();
        blend.change(at(0.0), 12.0 * DELTA);
        way.extend((0..12).map(|_| blend.follow(at(0.0), DELTA).by.x));
        let speeds: Vec<f32> = way.windows(2).map(|w| w[1] - w[0]).collect();
        let jerk = speeds.windows(2).map(|w| (w[1] - w[0]).abs());
        assert!(jerk.fold(0.0, f32::max) < 0.06, "{speeds:?}");
        assert!(way[17].abs() < 1e-5);
    }

    #[test]
    fn what_was_not_seen_before_is_there_at_once() {
        let mut blend = Blend::default();
        blend.change(at(1.0), 1.0);
        assert_eq!(blend.follow(at(1.0), DELTA), at(1.0));
    }
}
