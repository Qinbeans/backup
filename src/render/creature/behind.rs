//! Who is behind a hill or a house, so that they need not be drawn.

use backup_sim::enemies::Enemy;
use backup_sim::level::Level;
use backup_sim::protocol::MOST_ENEMIES;
use backup_sim::utils::vec3::Vec3;

/// Whoever is nearer than this is always drawn, in metres.
const NEAR: f32 = 40.0;
/// One looks again after so many frames, and not for all of them in the same.
const AGAIN: usize = 4;
/// So far above their eyes and to the side of them nothing may be seen either, in metres. The
/// ground is drawn a little lower than the rules have it.
const ABOVE: f32 = 0.9;
const ASIDE: f32 = 0.7;

pub struct Behind {
    frame: usize,
    hidden: [bool; MOST_ENEMIES],
}

impl Default for Behind {
    fn default() -> Self {
        Self {
            frame: 0,
            hidden: [false; MOST_ENEMIES],
        }
    }
}

impl Behind {
    /// Another frame begins.
    pub fn next(&mut self) {
        self.frame = self.frame.wrapping_add(1);
    }

    /// Whether somebody cannot be seen from an eye.
    pub fn has(&mut self, who: usize, enemy: &Enemy, eye: Vec3, level: &Level) -> bool {
        let away = enemy.middle() - eye;
        let Some(hidden) = self.hidden.get_mut(who) else {
            return false;
        };
        if away.length() < NEAR {
            *hidden = false;
        } else if (self.frame + who) % AGAIN == 0 {
            let aside = Vec3::new(-away.z, 0.0, away.x).normalized() * ASIDE;
            let middle = enemy.middle() + Vec3::new(0.0, ASIDE, 0.0);
            let top = enemy.feet() + Vec3::new(0.0, enemy.kind().eyes + ABOVE, 0.0);
            let mut parts = [top, middle + aside, middle - aside].into_iter();
            *hidden = parts.all(|part| !level.is_open_land(eye, part));
        }
        *hidden
    }
}

#[cfg(test)]
mod tests {
    use backup_sim::level::Block;
    use backup_sim::utils::angle::Turn;

    use super::*;
    use crate::content::cast::Cast;

    #[test]
    fn only_whoever_is_far_away_and_behind_something_is_not_drawn() {
        let kind = Cast::new(1, &[]).unwrap().kinds().unwrap()[0];
        let mut level = Level::filled([20, 60, 300], Block::Air);
        level.fill([0, 0, 60], [20, 8, 62], Block::Rock);
        let mut behind = Behind::default();
        let mut has = |z: f32, up: f32| {
            let one = Enemy::new(kind, Vec3::new(5.0, up, z), Turn::default());
            (0..AGAIN).for_each(|_| {
                behind.next();
                behind.has(0, &one, Vec3::new(5.0, 1.6, 2.0), &level);
            });
            behind.has(0, &one, Vec3::new(5.0, 1.6, 2.0), &level)
        };
        assert!(has(100.0, 0.0), "behind the wall");
        assert!(!has(100.0, 12.0), "high above it");
        assert!(!has(20.0, 0.0), "before it");
        assert!(!has(35.0, 0.0), "near by");
    }
}
