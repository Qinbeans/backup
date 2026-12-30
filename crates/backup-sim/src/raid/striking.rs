//! Where a strike lands: on whoever is right ahead, or on what is in the way.

use super::past::Seen;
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

/// Let it land on the enemies as they are seen. `by` is the player who strikes. Whoever fights beside them is not struck.
pub(super) fn land(
    level: &Level,
    by: u8,
    (enemies, seen): (&mut [Option<Enemy>], Seen),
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
        let hit = |who: u8, enemy: &Option<Enemy>| {
            let enemy = enemy.as_ref()?;
            let (feet, facing) = seen.place(who.into(), enemy)?;
            let (away, part) = enemy.first_hit_at(feet, facing, eye, way)?;
            (away <= wall).then_some((away, *part, facing))
        };
        let met = (0u8..).zip(enemies.iter());
        let met = met.filter_map(|(who, enemy)| Some((who, hit(who, enemy)?)));
        let nearest = met.min_by(|(_, a), (_, b)| a.0.total_cmp(&b.0));
        let Some((who, (away, part, facing))) = nearest else {
            continue;
        };
        let Some(enemy) = &mut enemies[usize::from(who)] else {
            continue;
        };
        let side = Side::hit(way, facing);
        let wound = enemy.is_hurt(&part, side, strike.damage, None, events);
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
