//! What a player does in one step, as far as it only concerns them and what stands around them. So
//! it can also be worked out ahead by whoever plays them, see [`Ahead`](crate::party::Ahead).

use super::{BODY, Player, Shot, Strike};
use crate::enemies::Enemy;
use crate::explosives::Hand;
use crate::level::{Block, Level};
use crate::protocol::{Command, Event};
use crate::raid::ahead;
use crate::utils::vec3::Vec3;

/// How much further a shot can be off for whoever fires it in a jump: 3 degrees.
const IN_THE_AIR: u16 = 546;

/// Whoever goes through a friend is pushed out of them no faster than this, in metres a step: nobody
/// keeps the others from getting through a door.
const SQUEEZES: f32 = 0.03;

/// Somebody whom one cannot be in the same place with.
#[derive(Clone, Copy, Debug)]
pub(crate) struct InTheWay {
    pub at: Vec3,
    /// How near to that one can get, in metres.
    pub apart: f32,
    /// How far one steps out of them at once.
    pub most: f32,
    pub high: f32,
}

impl InTheWay {
    /// All who are alive.
    pub fn enemies(all: &[Option<Enemy>]) -> impl Iterator<Item = Self> + Clone + '_ {
        let alive = all.iter().flatten().filter(|enemy| !enemy.is_dead());
        alive.map(|enemy| Self {
            at: enemy.position,
            apart: BODY.half_width + enemy.kind().body.half_width,
            most: f32::INFINITY,
            high: enemy.kind().body.height,
        })
    }

    /// How far along this way they are, if they are on it.
    fn on_the_way(&self, from: Vec3, way: Vec3) -> Option<f32> {
        let to = self.at - from;
        let flat = way.x * way.x + way.z * way.z;
        let far = (to.x * way.x + to.z * way.z) / flat.max(0.01);
        let off = Vec3::new(to.x - way.x * far, 0.0, to.z - way.z * far);
        let over = way.y * far - to.y;
        let is_met = far > 0.0
            && off.length() <= self.apart - BODY.half_width
            && (0.0..=self.high).contains(&over);
        is_met.then_some(far)
    }

    /// Another player.
    pub fn friend(player: &Player) -> Self {
        Self {
            at: player.position,
            apart: BODY.half_width * 2.0,
            most: SQUEEZES,
            high: BODY.height,
        }
    }
}

/// What of it reaches others.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Acts {
    /// A blow with the gun that lands now.
    pub strike: Option<Strike>,
    /// A grenade that leaves the hand.
    pub throws: Option<Hand>,
    /// A shot, and where the gun really points.
    pub shot: Option<(Shot, Command)>,
}

impl Player {
    /// The same for somebody whose hands are busy with something else.
    fn without_hands(command: Command, out: u8) -> Command {
        Command {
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
            fold: false,
            strike: false,
            throw: false,
            choose: false,
            weapon: out,
            ..command
        }
    }

    /// Let one step pass for somebody who is alive. `others` are in their way.
    pub(crate) fn act(
        &mut self,
        level: &Level,
        command: &Command,
        others: impl Iterator<Item = InTheWay> + Clone,
        events: &mut Vec<Event>,
    ) -> Acts {
        let mut command = *command;
        if let Some(treating) = &mut self.treating {
            treating.done += 1;
            // There is no hand left for anything else.
            command = Command {
                sprint: false,
                jump: false,
                ..Self::without_hands(command, self.hands.out())
            };
            if treating.done >= treating.medicine.takes {
                self.health.heal(&treating.medicine);
                self.treating = None;
                events.push(Event::Treated);
            }
        }
        let can = self.treating.is_none() && !self.hands.is_striking() && !self.running.sprints;
        let throws = self.grenades.step(&command, can, events);
        if self.grenades.is_busy() {
            command = Command {
                sprint: false,
                throw: command.throw,
                choose: command.choose,
                ..Self::without_hands(command, self.hands.out())
            };
        }
        if self.hands.is_swung() {
            command = command.with_a_swing();
        }
        let command = &command;
        self.goggles = command.goggles;
        self.suffer();
        self.take_posture(level, command.posture);
        let jumps = self.run(command);
        let (eye, way) = (self.eye(), ahead(command.yaw, command.pitch));
        let wall = level.first_hit(eye, way);
        let room = (wall.at - eye).length();
        self.hands.fit_into(room);
        self.hands.find(|| {
            let people = others
                .clone()
                .filter_map(|other| other.on_the_way(eye, way));
            // What is hit in the sky is air.
            let wall = (wall.block != Block::Air).then_some(room);
            people.chain(wall).reduce(f32::min)
        });
        self.gather_strength();
        let shot = self.hands.step(command, events);
        if let Some(breath) = self.hands.strained() {
            self.running.uses(breath);
        }
        self.walk(level, command, jumps, events);
        for other in others {
            self.make_way(level, &other);
        }
        let leans = !self.running.sprints;
        let lean = if leans { command.lean } else { 0 };
        self.lean(level, &Command { lean, ..*command });
        let shot = shot.map(|mut shot| {
            shot.steady(self.steadies());
            if !self.stands {
                shot.spread += IN_THE_AIR;
            }
            (shot, self.points(command))
        });
        Acts {
            strike: self.hands.strike(),
            throws,
            shot,
        }
    }
}
