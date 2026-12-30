//! When grenades and whatever goes off are heard.

use backup_sim::explosives::Explosive;
use backup_sim::party::MOST_PLAYERS;
use backup_sim::protocol::{Did, Event, Snapshot, Told};
use backup_sim::utils::vec3::Vec3;

use super::cues::{Cue, Source, carried};

/// From how far off a blast is only a thump, in metres, and how far off one becomes quieter as usual.
const FAR: f32 = 45.0;
const CARRIES: f32 = 26.0;
/// How often a flying round is heard, in steps.
const HISSES: u64 = 6;
/// How far below somebody's eyes their hands are, in metres.
const HANDS: f32 = 0.35;
/// How fast something hits the ground for as loud a knock as there is, in metres a second.
const HARD: f32 = 9.0;

/// What is heard of them at a step by the player with the number `me`.
pub fn heard(me: u8, now: &Snapshot, told: &[Told]) -> Vec<Cue> {
    let ears = now.players[me].eye();
    let mut cues = Vec::new();
    let mut add = |name, at: Option<Vec3>, loud| {
        let source = Source::Blast;
        cues.push(Cue {
            source,
            name,
            at,
            loud,
        });
    };
    for told in told {
        let who = told.who.unwrap_or(me);
        let is_other = who != me && usize::from(who) < MOST_PLAYERS;
        let other = now.players.get(who).filter(|_| is_other);
        let at = other.map(|one| one.player.eye() - Vec3::new(0.0, HANDS, 0.0));
        match told.event {
            Event::Pinned { .. } => add("pin", at, 1.0),
            Event::Unpinned { .. } => add("pin_back", at, 1.0),
            Event::Cooks { .. } => add("lever", at, 1.0),
            Event::Thrown { .. } => add("throw", at, 1.0),
            Event::GrenadeChosen { .. } if !is_other => add("chosen", at, 1.0),
            Event::Enemy {
                did: Did::Pinned,
                at,
                ..
            } => add("pin", Some(at), 1.6),
            Event::Enemy {
                did: Did::Threw,
                at,
                ..
            } => add("lever", Some(at), 1.4),
            // It closes with a clack that nobody mistakes for anything else.
            Event::Enemy {
                did: Did::Levelled,
                at,
                ..
            } => add("levelled", Some(carried(ears, at, CARRIES)), 1.0),
            Event::Bounced { what, at, speed } => {
                let name = match what {
                    Explosive::Grenade(_) => "bounce",
                    Explosive::Round(_) => "clank",
                };
                add(name, Some(at), (speed / HARD).clamp(0.15, 1.0));
            }
            Event::Exploded { at, .. } => {
                let far = (at - ears).length();
                let name = if far < FAR { "blast" } else { "blast_far" };
                add(name, Some(carried(ears, at, CARRIES)), 1.0);
            }
            _ => {}
        }
    }
    // As long as one flies it hisses, from where it is.
    if now.step % HISSES == 0 {
        let flying = now.live.iter().flatten();
        let flying = flying.filter(|one| matches!(one.what, Explosive::Round(_)) && !one.is_dud());
        for one in flying {
            add("hiss", Some(one.at), 1.0);
        }
    }
    cues
}
