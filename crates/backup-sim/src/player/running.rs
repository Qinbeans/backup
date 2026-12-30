//! Breath: what sprinting and jumping take, and how it comes back.

use super::Player;
use super::movement::WALK_SPEED;
use crate::STEP_RATE;
use crate::character::Stats;
use crate::protocol::Command;
use crate::wire::wire;

/// What sprinting takes at every step, and a jump at once. How much there is depends on how long
/// somebody can sprint for.
const SPRINTING: u16 = 10;
const JUMPING: u16 = 400;
/// The steps in which all of it comes back, and those before, for which nothing does.
const RETURNS: u16 = 600;
const RESTS: u8 = 40;
/// Out of breath, one cannot sprint again before there is this part of it.
const ENOUGH: u16 = 4;

/// How somebody moves beside walking.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Running {
    /// Whether they sprint right now.
    pub sprints: bool,
    /// All the breath they can have, and what is left.
    full: u16,
    breath: u16,
    /// Steps until breath begins to come back.
    rests: u8,
    is_out: bool,
    /// The key to jump was held in the last step.
    held: bool,
}

impl Default for Running {
    fn default() -> Self {
        Self::new(Stats::default())
    }
}

impl Running {
    /// Of somebody with these stats, who is rested.
    pub fn new(stats: Stats) -> Self {
        let full = stats.sprints() as u16 * STEP_RATE as u16 * SPRINTING;
        Self {
            sprints: false,
            full,
            breath: full,
            rests: 0,
            is_out: false,
            held: false,
        }
    }

    /// What is left, from 0 to 1.
    pub fn breath(&self) -> f32 {
        f32::from(self.breath) / f32::from(self.full)
    }

    pub(crate) fn uses(&mut self, breath: u16) {
        self.breath = self.breath.saturating_sub(breath);
        self.rests = RESTS;
        self.is_out |= self.breath == 0;
    }

    pub(crate) fn numbers(&self) -> [u32; 6] {
        let Self {
            sprints,
            full,
            breath,
            rests,
            is_out,
            held,
        } = *self;
        [
            sprints.into(),
            full.into(),
            breath.into(),
            rests.into(),
            is_out.into(),
            held.into(),
        ]
    }
}

impl Player {
    /// Begin to sprint or stop, and return whether they jump now. Whoever wants to do something
    /// with a gun does not sprint.
    pub(crate) fn run(&mut self, command: &Command) -> bool {
        let legs = !self.limps();
        let busy = command.aiming || command.fire || self.hands.is_busy();
        let upright = self.is_upright();
        let running = &mut self.running;
        running.sprints = command.sprint
            && command.forward > 0
            && legs
            && upright
            && !busy
            && !running.is_out
            && (self.stands || running.sprints);
        let jumps = command.jump
            && !running.held
            && self.stands
            && legs
            && upright
            && running.breath >= JUMPING
            && self.treating.is_none();
        running.held = command.jump;
        // Not against a wall.
        if running.sprints && self.velocity.length() > WALK_SPEED / 2.0 {
            running.uses(SPRINTING);
        }
        if jumps {
            running.uses(JUMPING);
        }
        if running.rests > 0 {
            running.rests -= 1;
        } else {
            running.breath = (running.breath + running.full / RETURNS).min(running.full);
        }
        running.is_out &= running.breath < running.full / ENOUGH;
        self.hands.lower(self.running.sprints);
        jumps
    }

    /// Know how they could strike now.
    pub(crate) fn gather_strength(&mut self) {
        let (lies, takes) = (!self.is_on_feet(), self.fumbles());
        self.hands.feel(self.running.breath, lies);
        self.hands.fumble(takes);
    }
}

wire!(struct Running { sprints, full, breath, rests, is_out, held });

#[cfg(test)]
mod tests {
    use super::*;
    use crate::character::Stat;
    use crate::health::Limb;
    use crate::level::{Block, Level};
    use crate::player::Loadout;
    use crate::player::hands::range::PISTOL;
    use crate::protocol::Event;
    use crate::utils::vec3::Vec3;

    const SPRINT: Command = Command {
        forward: 1,
        sprint: true,
        ..NOTHING
    };
    const NOTHING: Command = Command {
        forward: 0,
        right: 0,
        yaw: crate::utils::angle::Turn(0),
        pitch: crate::utils::angle::Turn(0),
        lean: 0,
        posture: crate::player::Posture::Standing,
        sprint: false,
        jump: false,
        light: false,
        goggles: false,
        aiming: false,
        fire: false,
        mode: false,
        reload: false,
        look_over: false,
        count: false,
        chamber: false,
        adjust: false,
        canted: false,
        magnifier: false,
        turn: 0,
        elevate: 0,
        fold: false,
        strike: false,
        throw: false,
        choose: false,
        under: false,
        weapon: 0,
    };

    fn player() -> (Level, Player) {
        let mut level = Level::filled([20, 8, 400], Block::Air);
        level.spawn = Vec3::new(5.0, 0.0, 190.0);
        let player = Player::new(
            &level,
            &Loadout {
                weapons: [Some(PISTOL), None],
                ..Loadout::default()
            },
        );
        (level, player)
    }

    /// In the same order as in a raid. Returns whether there was a shot, too.
    fn act(level: &Level, player: &mut Player, command: Command) -> (Vec<Event>, bool) {
        let mut events = Vec::new();
        let jumps = player.run(&command);
        let shot = player.hands.step(&command, &mut events);
        player.walk(level, &command, jumps, &mut events);
        (events, shot.is_some())
    }

    fn step(level: &Level, player: &mut Player, command: Command) -> Vec<Event> {
        act(level, player, command).0
    }

    /// It all comes back in the same time, so more of it comes back sooner.
    #[test]
    fn stamina_makes_sprints_longer() {
        let mut fit = Stats::default();
        while let Some(more) = fit.with_more(Stat::Stamina) {
            fit = more;
        }
        let lasts = |stats| {
            let (level, mut player) = player();
            player.running = Running::new(stats);
            let mut steps = 0;
            while steps == 0 || player.running.sprints {
                step(&level, &mut player, SPRINT);
                steps += 1;
            }
            let mut rests = 0;
            while player.running.breath() < 1.0 {
                step(&level, &mut player, NOTHING);
                rests += 1;
            }
            (steps / STEP_RATE, rests / STEP_RATE)
        };
        assert_eq!(lasts(Stats::default()), (9, 10));
        assert_eq!(lasts(fit), (16, 10));
    }

    #[test]
    fn one_sprints_for_some_seconds_and_then_has_to_rest() {
        let (level, mut player) = player();
        let mut steps = 0;
        while steps == 0 || player.running.sprints {
            step(&level, &mut player, SPRINT);
            steps += 1;
            if steps == STEP_RATE {
                assert!(player.velocity.length() > WALK_SPEED * 1.4);
            }
        }
        assert!((0..20).contains(&(steps - STEP_RATE * 9)), "{steps}");
        // Held on, it does not begin again before there is enough breath.
        let mut rests = 0;
        while !player.running.sprints {
            step(&level, &mut player, SPRINT);
            rests += 1;
        }
        assert!(rests > STEP_RATE * 2, "{rests}");
        for _ in 0..STEP_RATE * 12 {
            step(&level, &mut player, NOTHING);
        }
        assert_eq!(player.running.breath(), 1.0);
    }

    #[test]
    fn a_gun_has_to_come_up_again_before_it_fires() {
        let (level, mut player) = player();
        for _ in 0..STEP_RATE {
            step(&level, &mut player, SPRINT);
        }
        assert_eq!(player.hands.lowered(), 1.0);
        // The key to sprint stays down, and still the shot comes.
        let fire = Command {
            fire: true,
            ..SPRINT
        };
        assert!(!act(&level, &mut player, fire).1);
        let mut waits = 0;
        while !act(&level, &mut player, SPRINT).1 {
            waits += 1;
            assert!(waits < 30, "it never fires");
        }
        assert!(waits > 5, "{waits}");
        // Aiming keeps one from sprinting, and so do broken legs and going backwards.
        let no = [
            Command {
                aiming: true,
                ..SPRINT
            },
            Command {
                forward: -1,
                ..SPRINT
            },
        ];
        for command in no {
            step(&level, &mut player, command);
            assert!(!player.running.sprints, "{command:?}");
        }
        player.health.left[Limb::RightLeg as usize] = 0;
        step(&level, &mut player, SPRINT);
        assert!(!player.running.sprints);
    }

    /// Hold the key and go ahead. Returns how high the feet get, and where they end up.
    fn jump(level: &Level, player: &mut Player) -> (f32, Vec<Event>) {
        let command = Command {
            forward: 1,
            jump: true,
            ..NOTHING
        };
        let (mut high, mut all) = (0.0f32, Vec::new());
        for _ in 0..STEP_RATE * 2 {
            all.extend(step(level, player, command));
            high = high.max(player.position.y);
        }
        (high, all)
    }

    #[test]
    fn a_jump_goes_up_and_down_once() {
        let (level, mut player) = player();
        let (high, events) = jump(&level, &mut player);
        assert!((0.55..0.75).contains(&high), "{high}");
        assert_eq!(player.position.y, 0.0);
        let count = |wanted: fn(&Event) -> bool| events.iter().filter(|e| wanted(e)).count();
        assert_eq!(
            count(|e| matches!(e, Event::Jumped)),
            1,
            "held is not twice"
        );
        assert_eq!(count(|e| matches!(e, Event::Landed { .. })), 1);
    }

    #[test]
    fn one_gets_onto_a_crate_but_not_over_a_wall() {
        // What can be walked up, and where one gets to with a jump.
        for (blocks, walked, height) in [(1, 0.5, 0.5), (2, 0.0, 1.0), (3, 0.0, 0.0)] {
            let (mut level, mut player) = player();
            // Half a metre ahead, and wide enough to stand on for as long as it takes.
            let edge = (player.position.z / crate::level::BLOCK_SIZE) as i32 - 2;
            level.fill([0, 0, edge - 20], [20, blocks, edge], Block::Crate);
            for _ in 0..STEP_RATE {
                let command = Command {
                    forward: 1,
                    ..NOTHING
                };
                step(&level, &mut player, command);
            }
            assert_eq!(player.position.y, walked, "{blocks} blocks");
            jump(&level, &mut player);
            assert_eq!(player.position.y, height, "{blocks} blocks");
        }
    }
}
