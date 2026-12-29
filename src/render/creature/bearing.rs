//! What makes one of a kind different from the next: how upright they are, how they hold their head, and when they do what
//! they do. Without it all of them would move as one.

use backup_sim::enemies::{Enemy, Mood};
use backup_sim::health::Limb;

use crate::content::models::{Placed, Shape};
use crate::render::body::POSES;
use crate::utils::rotation::Rotation;

/// How far apart in time two of them are who come one after the other, in seconds. No clip is as long as several of
/// these.
const LATER: f32 = 3.77;
/// How much slower or faster somebody is while they stand.
const PACE: f32 = 0.1;
/// How far somebody stoops or is upright, tips and turns the head, and how far they look to a side while
/// they walk, in degrees.
const STOOPS: f32 = 3.5;
const TIPS: f32 = 3.0;
const TURNS: f32 = 5.0;
const LOOKS: f32 = 24.0;
/// How far a hit turns the body, in degrees, more than its clip does.
const REELS: f32 = 14.0;
/// Seconds from one look to a side to the next.
const LOOKS_EVERY: f32 = 6.5;

#[derive(Clone, Copy, Debug)]
pub struct Bearing {
    /// Three numbers from -1 to 1 that are theirs.
    own: [f32; 3],
    later: f32,
}

impl Bearing {
    /// Of the one with this number, after so many others who had it.
    pub fn new(who: usize, before: u16) -> Self {
        let number = who as f32 + f32::from(before) * 7.0;
        // Each is far from the one before it, whatever number they begin with.
        let own =
            [0.618_034, 0.754_878, 0.569_84].map(|step| (number * step + 0.3).fract() * 2.0 - 1.0);
        Self {
            own,
            later: number * LATER,
        }
    }

    /// What time it is for whoever only stands there.
    pub fn time(&self, time: f32) -> f32 {
        (time + self.later) * (1.0 + PACE * self.own[1])
    }

    /// How far they look to their left while they walk along: mostly ahead, and now and then aside.
    fn looks(&self, time: f32) -> f32 {
        let part = (self.time(time) * POSES).floor() / POSES / LOOKS_EVERY;
        let wave =
            (part * std::f32::consts::TAU).sin() + 0.4 * (part * 2.3 * std::f32::consts::TAU).sin();
        LOOKS * wave.signum() * (wave.abs() - 0.35).clamp(0.0, 0.7) / 0.7
    }

    /// Change where the pieces are `moved` to. The feet stay where they are, and so does a gun that is aimed.
    pub fn show(&self, shape: &Shape, enemy: &Enemy, time: f32, moved: &mut [Placed]) {
        let is_struck = enemy.is_flinching() || enemy.mood == Mood::Recovering;
        let [stoops, tips, turns] = self.own;
        let (bend, head) = match enemy.mood {
            _ if enemy.is_dead() || enemy.is_game() => return,
            _ if is_struck => {
                // Each hit another way.
                let left: u16 = Limb::ALL.iter().map(|limb| enemy.health.left(*limb)).sum();
                let side = if left % 2 == 0 { 1.0 } else { -1.0 };
                (Rotation::about(1, REELS * side), None)
            }
            Mood::Standing | Mood::Searching | Mood::Roaming | Mood::Stalking | Mood::Hunting => {
                let looks = match enemy.mood {
                    Mood::Roaming => self.looks(time),
                    _ => 0.0,
                };
                let head =
                    Rotation::about(2, TIPS * tips).then(Rotation::about(1, TURNS * turns + looks));
                (Rotation::about(0, STOOPS * stoops), Some(head))
            }
            _ => return,
        };
        let torso = shape.pieces.iter().position(|piece| piece.name == "torso");
        // Whoever goes on hands and feet has the torso on something else, and bends nothing.
        let is_upright = torso.is_some_and(|torso| shape.pieces[torso].parent.is_none());
        let bend = if is_upright { bend } else { Rotation::NONE };
        for (number, (piece, moved)) in shape.pieces.iter().zip(moved).enumerate() {
            if Some(number) == torso {
                moved.turn = bend.then(moved.turn);
            }
            if torso.is_none() || piece.parent != torso {
                continue;
            }
            match (piece.name.as_str(), head) {
                ("leg_left" | "leg_right", _) => moved.turn = moved.turn.then(bend.back()),
                ("head", Some(head)) => moved.turn = moved.turn.then(head).then(bend.back()),
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_two_of_them_are_alike() {
        let all: Vec<_> = (0..12).map(|who| Bearing::new(who, 0)).collect();
        for (i, one) in all.iter().enumerate() {
            assert!(one.own.iter().all(|part| part.abs() <= 1.0));
            for other in &all[..i] {
                let apart = one.own.iter().zip(other.own);
                let apart = apart.map(|(a, b)| (a - b).abs()).fold(0.0, f32::max);
                assert!(apart > 0.15, "{one:?} {other:?}");
                assert!((one.time(5.0) - other.time(5.0)).abs() > 0.5);
            }
        }
    }

    #[test]
    fn they_look_ahead_and_to_both_sides() {
        let one = Bearing::new(3, 1);
        let looks: Vec<_> = (0..400).map(|i| one.looks(i as f32 * 0.25)).collect();
        let ahead = looks.iter().filter(|look| look.abs() < 1.0).count();
        assert!((60..300).contains(&ahead), "{ahead}");
        assert!(looks.iter().any(|look| *look > 15.0) && looks.iter().any(|look| *look < -15.0));
    }
}
