//! How the gun in an enemy's hand is kept out of what they stand close to: its muzzle goes up as far
//! as it has to. It is only to be seen, and they shoot as they did.

use std::cell::Cell;

use backup_sim::level::Level;
use backup_sim::utils::vec3::Vec3;

use crate::content::models::Placed;
use crate::render::body::Stance;
use crate::utils::rotation::Rotation;

/// How far up it can go, in degrees, and in steps of how many that is tried.
const TIPS: f32 = 85.0;
const TRIED: f32 = 5.0;
/// It begins to go up when this much is left between the muzzle and a wall, in metres.
const GAP: f32 = 0.25;
/// What is always left, so that no corner of the gun comes through.
const LEAST: f32 = 0.04;
/// Degrees in a second.
const HASTE: f32 = 240.0;
/// Somebody who was out of sight for so many seconds has it where it belongs at once.
const FORGETS: f32 = 0.25;

/// How far the gun of one of them is up, and when that was, in seconds.
#[derive(Default)]
pub struct Room(Cell<Option<(f32, f32)>>);

/// Whether nothing is between the grip and so many metres beyond the muzzle.
fn fits(level: &Level, grip: Vec3, to: Vec3, beyond: f32) -> bool {
    level.is_seen(grip, to + (to - grip).normalized() * beyond)
}

/// How far up a gun has to be for that, in degrees. `muzzle` is seen from the grip.
fn needs(level: &Level, held: &Placed, muzzle: Vec3, beyond: f32) -> f32 {
    let tries = (TIPS / TRIED) as u8;
    let mut tips = (0..=tries).map(|n| f32::from(n) * TRIED);
    let is_free = |tip: &f32| {
        let at = held.by + Rotation::about(0, *tip).then(held.turn).turn(muzzle);
        fits(level, held.by, at, beyond)
    };
    tips.find(is_free).unwrap_or(TIPS)
}

impl Room {
    /// Nobody has it in their hand.
    pub fn forget(&self) {
        self.0.set(None);
    }

    /// Hold the gun of this stance out of the walls. `held` is where its grip is then, `muzzle` is seen
    /// from that, and `chest` is inside of who holds it.
    pub fn keep(
        &self,
        stance: Stance,
        level: &Level,
        (held, muzzle): (&Placed, Vec3),
        chest: Vec3,
        time: f32,
    ) -> Stance {
        // The hand itself can be in the wall: then the gun stays on this side of it.
        let from = Vec3::new(chest.x, held.by.y, chest.z);
        let back = back(level, from, held.by);
        let held = Placed {
            turn: held.turn,
            by: held.by + back,
        };
        let [wanted, least] = [GAP, LEAST].map(|beyond| needs(level, &held, muzzle, beyond));
        let before = self.0.get();
        let before = before.filter(|(_, then)| (0.0..FORGETS).contains(&(time - then)));
        let up = before.map_or(wanted, |(up, then)| {
            let most = HASTE * (time - then);
            wanted.clamp(up - most, up + most).max(least)
        });
        self.0.set(Some((up, time)));
        stance.with_gun_kept(up, back)
    }
}

/// How far a hand has to come back to be in the open, on its way from the middle of the body.
fn back(level: &Level, from: Vec3, hand: Vec3) -> Vec3 {
    let way = hand - from;
    let long = way.length();
    if long < 0.01 {
        return Vec3::ZERO;
    }
    let ahead = way * (1.0 / long);
    if level.is_seen(from, hand + ahead * LEAST) {
        return Vec3::ZERO;
    }
    let room = (level.first_hit(from, ahead).at - from).length();
    ahead * ((room - 2.0 * LEAST).clamp(0.0, long) - long)
}

#[cfg(test)]
mod tests {
    use backup_sim::level::rooms::test_room;

    use super::*;

    const MUZZLE: Vec3 = Vec3 {
        x: 0.0,
        y: 0.05,
        z: -0.6,
    };

    /// Straight ahead from the middle of the test room, whatever way that is turned.
    fn ways() -> impl Iterator<Item = Rotation> {
        (0..12).map(|n| Rotation::about(1, n as f32 * 30.0))
    }

    /// Where there is air around, and what is hit from there.
    fn wall(level: &Level, turn: Rotation) -> (Vec3, Vec3, f32) {
        let from = level.spawn + Vec3::new(0.0, 1.3, 0.0);
        let ahead = turn.turn(Vec3::new(0.0, 0.0, -1.0));
        let far = (level.first_hit(from, ahead).at - from).length();
        (from, ahead, far)
    }

    #[test]
    fn a_gun_is_straight_ahead_where_there_is_room_and_goes_up_at_a_wall() {
        let level = test_room(1);
        for turn in ways() {
            let (from, ahead, far) = wall(&level, turn);
            let up = |away: f32| {
                let by = from + ahead * (far - away);
                needs(&level, &Placed { turn, by }, MUZZLE, GAP)
            };
            assert_eq!(up(1.0), 0.0);
            let ups = [0.8, 0.6, 0.4, 0.2].map(up);
            assert!(ups[1] > 0.0, "{ups:?}");
            assert!(ups.windows(2).all(|two| two[0] <= two[1]), "{ups:?}");
        }
    }

    #[test]
    fn a_muzzle_goes_up_and_not_down() {
        let turned = Rotation::about(0, 60.0).turn(MUZZLE);
        assert!(turned.y > 0.4, "{turned:?}");
    }

    #[test]
    fn no_muzzle_is_ever_behind_a_wall() {
        let level = test_room(1);
        for turn in ways() {
            let (from, ahead, far) = wall(&level, turn);
            for cm in 0..100 {
                // The body stays a little out of the wall, and the hand is ahead of it.
                let chest = from + ahead * (far - 0.3 - f32::from(cm as u8) / 100.0);
                let hand = chest + ahead * 0.45;
                let by = hand + back(&level, chest, hand);
                assert!(level.is_seen(chest, by), "the hand at {cm} cm");
                let held = Placed { turn, by };
                let up = needs(&level, &held, MUZZLE, LEAST);
                let muzzle = by + Rotation::about(0, up).then(turn).turn(MUZZLE);
                assert!(level.is_seen(by, muzzle), "{up} degrees at {cm} cm");
            }
        }
    }
}
