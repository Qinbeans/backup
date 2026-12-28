//! Leaning to the sides, to look and shoot round corners.

use super::Player;
use crate::level::Level;
use crate::level::collision::Body;
use crate::protocol::Command;
use crate::utils::vec3::Vec3;
use crate::wire::{rounded, wire};

/// How far the eye goes to the side and down, in metres.
const ASIDE: f32 = 0.35;
const DOWN: f32 = 0.05;
/// Steps to lean over all the way.
const STEPS: f32 = 12.0;
/// The room an eye needs around it. Nearer than this, one could see into a wall.
const HEAD: Body = Body {
    half_width: 0.12,
    height: 0.24,
};
/// How finely the room to lean is felt out: in this many parts, and then halved this often.
const PARTS: i32 = 16;
const HALVED: i32 = 6;
/// Seconds ahead in which somebody who walks makes themselves narrow for what comes.
const AHEAD: f32 = 0.12;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Leaning {
    /// How long it has been going on, from -1, all the way to the left, to 1.
    share: f32,
    /// How far the eye is from where it is when standing upright.
    pub(super) moved: Vec3,
}

impl Leaning {
    /// How far over, from -1, all the way to the left, to 1.
    pub fn over(self) -> f32 {
        eased(self.share.abs()) * self.share.signum()
    }

    /// How it was at this part of the way to a later one.
    pub(crate) fn between(self, after: Self, part: f32) -> Self {
        Self {
            share: self.share + (after.share - self.share) * part,
            moved: self.moved.lerp(after.moved, part),
        }
    }

    pub(super) fn as_seen(self) -> Self {
        Self {
            share: rounded(self.share),
            moved: self.moved.map(rounded),
        }
    }

    /// Everything about it, to compare it by.
    pub(crate) fn numbers(self) -> [f32; 4] {
        let Self { share, moved } = self;
        [share, moved.x, moved.y, moved.z]
    }
}

/// Slow to start and to stop.
fn eased(share: f32) -> f32 {
    share * share * (3.0 - 2.0 * share)
}

/// The share at which so much of the way is made.
fn share_at(way: f32) -> f32 {
    let (mut low, mut high) = (0.0, 1.0);
    for _ in 0..16 {
        let middle = (low + high) / 2.0;
        if eased(middle) <= way {
            low = middle;
        } else {
            high = middle;
        }
    }
    low
}

impl Player {
    /// Lean as the command says, but only as far as there is room.
    pub(crate) fn lean(&mut self, level: &Level, command: &Command) {
        let (sin, cos) = command.yaw.sin_cos();
        let right = Vec3::new(cos, 0.0, sin);
        let wanted = f32::from(command.lean.signum());
        let soon = share_at(room(
            level,
            self.upright() + self.velocity * AHEAD,
            right * wanted,
        ));
        let before = self.leaning.share;
        let step = 1.0 / STEPS;
        let share = before + (wanted * soon - before).clamp(-step, step);
        // Whatever it takes, the eye never goes into a wall.
        let side = if share < 0.0 { -1.0 } else { 1.0 };
        let most = share_at(room(level, self.upright(), right * side));
        let share = share.abs().min(most) * side;
        let way = eased(share.abs());
        self.leaning = Leaning {
            share,
            moved: right * (way * side * ASIDE) - Vec3::new(0.0, way * way * DOWN, 0.0),
        };
    }
}

/// How much of the way to the side is free, from 0 to 1.
fn room(level: &Level, eye: Vec3, side: Vec3) -> f32 {
    let free = |way: f32| {
        let moved = side * (way * ASIDE) - Vec3::new(0.0, way * way * DOWN, 0.0);
        let under = eye + moved - Vec3::new(0.0, HEAD.height / 2.0, 0.0);
        !HEAD.is_stuck(level, under)
    };
    let parts = (1..=PARTS).map(|part| part as f32 / PARTS as f32);
    let mut last = 0.0;
    for way in parts {
        if free(way) {
            last = way;
            continue;
        }
        let mut blocked = way;
        for _ in 0..HALVED {
            let middle = (last + blocked) / 2.0;
            if free(middle) {
                last = middle;
            } else {
                blocked = middle;
            }
        }
        break;
    }
    last
}

wire!(struct Leaning { share, moved });

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::{BLOCK_SIZE, Block};
    use crate::player::Loadout;
    use crate::utils::angle::Turn;

    /// Looking towards -z, at `x` in the middle of a room 10 m wide, with a wall that fills
    /// everything from x 6 m on.
    fn at(x: f32) -> (Level, Player) {
        let mut level = Level::filled([20, 6, 20], Block::Air);
        level.fill([12, 0, 0], [20, 6, 20], Block::Concrete);
        level.spawn = Vec3::new(x, 0.0, 5.0);
        let player = Player::new(&level, &Loadout::default());
        (level, player)
    }

    fn steps(level: &Level, player: &mut Player, lean: i8, count: usize) -> Vec<Vec3> {
        let command = Command {
            lean,
            ..Default::default()
        };
        let mut all = Vec::new();
        for _ in 0..count {
            player.lean(level, &command);
            all.push(player.eye() - player.upright());
        }
        all
    }

    #[test]
    fn the_eye_goes_to_the_side_and_back() {
        let (level, mut player) = at(3.0);
        for (lean, side) in [(1, 1.0), (-1, -1.0)] {
            let way = steps(&level, &mut player, lean, STEPS as usize);
            let end = way[way.len() - 1];
            assert!((end - Vec3::new(side * ASIDE, -DOWN, 0.0)).length() < 1e-4);
            assert!((player.leaning.over() - side).abs() < 1e-4);
            // It starts and stops slowly, and never jumps.
            let fastest = way.windows(2).map(|w| (w[1] - w[0]).length());
            assert!(fastest.fold(0.0, f32::max) < 0.05);
            assert!(way[0].length() < 0.01, "{:?}", way[0]);
            steps(&level, &mut player, 0, STEPS as usize);
            assert_eq!(player.eye(), player.upright());
        }
    }

    #[test]
    fn a_wall_leaves_less_room() {
        // As near to it as a body gets.
        let (level, mut player) = at(5.699);
        let wall = 12.0 * BLOCK_SIZE;
        steps(&level, &mut player, 1, 60);
        let eye = player.eye();
        assert!(eye.x + HEAD.half_width <= wall, "{eye:?}");
        assert!(eye.x > wall - 0.15, "as far as there is room: {eye:?}");
        steps(&level, &mut player, -1, 60);
        assert!(
            (player.leaning.over() + 1.0).abs() < 1e-4,
            "the other side is free"
        );
    }

    /// Walk past the edge of a pillar while leaning towards it.
    #[test]
    fn walking_into_less_room_never_jumps_nor_ends_in_the_wall() {
        let mut level = Level::filled([20, 6, 20], Block::Air);
        level.fill([12, 0, 8], [14, 6, 10], Block::Concrete);
        level.spawn = Vec3::new(5.69, 0.0, 7.0);
        let mut player = Player::new(&level, &Loadout::default());
        let command = Command {
            forward: 1,
            lean: 1,
            yaw: Turn(0),
            ..Default::default()
        };
        let mut before = player.eye() - player.upright();
        let mut least: f32 = 1.0;
        for step in 0..120 {
            player.walk(&level, &command, false, &mut Vec::new());
            player.lean(&level, &command);
            let moved = player.eye() - player.upright();
            assert!((moved - before).length() < 0.06, "step {step}: {moved:?}");
            let under = player.eye() - Vec3::new(0.0, HEAD.height / 2.0, 0.0);
            assert!(!HEAD.is_stuck(&level, under), "step {step}");
            before = moved;
            if step > 20 {
                least = least.min(moved.x);
            }
        }
        assert!(
            least < 0.25 && before.x > ASIDE - 0.001,
            "{least} {before:?}"
        );
    }
}
