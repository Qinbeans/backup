//! Where a strike lands: on whoever is right ahead, or on what is in the way.

use super::shooting::ahead;
use crate::enemies::Enemy;
use crate::health::Side;
use crate::level::Level;
use crate::player::Strike;
use crate::protocol::{Command, Did, Event, Events, Harm};
use crate::utils::angle::Turn;
use crate::utils::vec3::Vec3;

/// How far from the eye it reaches, in metres.
const REACH: f32 = 1.3;
/// It meets what is so far beside the middle of the view, to the right and up in degrees. What
/// comes first is what it meets first, so whoever aims well hits what they look at.
const WIDE: [(f32, f32); 9] = [
    (0.0, 0.0),
    (0.0, -5.0),
    (-6.0, 0.0),
    (6.0, 0.0),
    (0.0, 5.0),
    (-12.0, -3.0),
    (12.0, -3.0),
    (0.0, -12.0),
    (0.0, 10.0),
];

/// Let it land. `by` is the player who strikes. Whoever fights beside them is not struck.
pub fn land(
    level: &Level,
    by: u8,
    enemies: &mut [Option<Enemy>],
    eye: Vec3,
    command: &Command,
    strike: Strike,
    events: &mut Events,
) {
    let ways = WIDE.map(|(right, up)| {
        let turned = |turn: Turn, by| turn.turned(Turn::from_degrees(by).0 as i16 as i32);
        ahead(turned(command.yaw, right), turned(command.pitch, up))
    });
    for way in ways {
        let wall = (level.first_hit(eye, way).at - eye).length().min(REACH);
        let hit = |enemy: &Option<Enemy>| {
            let (away, part) = enemy.as_ref()?.first_hit(eye, way)?;
            (away <= wall).then_some((away, *part))
        };
        let met = (0..).zip(enemies.iter());
        let met = met.filter_map(|(who, enemy)| Some((who, hit(enemy)?)));
        let nearest = met.min_by(|(_, a), (_, b)| a.0.total_cmp(&b.0));
        let Some((who, (away, part))) = nearest else {
            continue;
        };
        let Some(enemy) = &mut enemies[who] else {
            continue;
        };
        let side = Side::hit(way, enemy.facing);
        let wound = part.club(&mut enemy.health, side, strike.damage);
        let who = who as u8;
        let event = Event::Wounded {
            who,
            at: eye + way * away,
            wound,
            weak: part.is_weak(),
            how: Harm::Blow,
        };
        events.tell(by, event);
        if wound.killed {
            events.push(Event::Enemy {
                who,
                at: enemy.position,
                did: Did::Died,
            });
        }
        enemy.reel(strike.pushes, by);
        return;
    }
    let hit = level.first_hit(eye, ways[0]);
    if hit.block.is_solid() && (hit.at - eye).length() <= REACH {
        events.tell(by, Event::Knocked { hit });
    }
}
