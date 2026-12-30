//! What leaves the hands of somebody with its pin out.

use super::{Raid, ahead};
use crate::enemies::Foe;
use crate::explosives::{self, Hand, Live};
use crate::level::Level;
use crate::party::MOST_PLAYERS;
use crate::player::Player;
use crate::protocol::{Command, Events, Snapshot};
use crate::utils::rng::Rng;
use crate::utils::vec3::Vec3;

/// How much of it is left if it is thrown gently, lying down, or with an arm that is broken.
const GENTLY: f32 = 0.42;
const LYING: f32 = 0.6;
const BROKEN: f32 = 0.7;
/// It goes up a little more than one looks.
const UP: f32 = 0.17;
/// How far before the eye it leaves the hand, and how far below, in metres.
const BEFORE: f32 = 0.45;
const BELOW: f32 = 0.08;
/// So near to a wall it is not put.
const CLEAR: f32 = 0.06;

/// Each has chances of its own.
fn chances(seed: u64, who: u8, number: u16) -> Rng {
    let own = u64::from(who) << 32 | u64::from(number);
    Rng::new(Rng::new(seed ^ 0x4752_454e).next_u64() ^ own)
}

/// As it leaves the hand of a player who looks where the command says.
pub(super) fn thrown(
    level: &Level,
    seed: u64,
    who: u8,
    player: &Player,
    command: &Command,
    hand: Hand,
) -> Live {
    let rng = chances(seed, who, player.grenades.count());
    let one = Live::thrown(&hand.grenade, hand.left, Foe::Player(who), rng);
    let eye = player.eye();
    if hand.left == 0 {
        return one.from(eye - Vec3::new(0.0, 0.3, 0.0), Vec3::ZERO);
    }
    let way = ahead(command.yaw, command.pitch);
    let free = (level.first_hit(eye, way).at - eye).length() - CLEAR;
    let at = eye + way * BEFORE.min(free.max(0.0));
    let down = Vec3::new(0.0, -1.0, 0.0);
    let below = (level.first_hit(at, down).at - at).length() - CLEAR;
    let at = at + down * BELOW.min(below.max(0.0));
    let mut speed = f32::from(hand.grenade.speed) / 10.0;
    if !hand.is_far {
        speed *= GENTLY;
    }
    if !player.is_on_feet() {
        speed *= LYING;
    }
    if player.has_broken_arm() {
        speed *= BROKEN;
    }
    let way = (way + Vec3::new(0.0, UP, 0.0)).normalized();
    one.from(at, way * speed + player.velocity * 0.7)
}

impl Raid {
    /// Whatever has been thrown or fired goes on, whatever becomes of whoever did it.
    pub(super) fn let_live_fly(&mut self, events: &mut Events) {
        let Snapshot {
            players,
            enemies,
            live,
            ..
        } = &mut *self.state;
        if live.iter().any(Option::is_some) {
            explosives::step(&self.level, live, enemies, players, events);
        }
    }

    /// Whoever has died with the pin out has it fall from the hand.
    pub(super) fn drop_grenades(&mut self) {
        let Snapshot { players, live, .. } = &mut *self.state;
        for who in 0..MOST_PLAYERS as u8 {
            let member = players.get_mut(who);
            let Some(member) = member.filter(|one| one.player.health.is_dead()) else {
                continue;
            };
            let player = &mut member.player;
            if let Some(hand) = player.grenades.drops() {
                let rng = chances(self.seed, who, player.grenades.count());
                let one = Live::thrown(&hand.grenade, hand.left, Foe::Player(who), rng);
                let at = player.position + Vec3::new(0.0, 0.6, 0.0);
                explosives::put(live, one.from(at, Vec3::ZERO));
            }
        }
    }
}
