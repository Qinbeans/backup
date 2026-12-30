//! When grenades and whatever goes off are heard.

use backup_sim::explosives::Explosive;
use backup_sim::level::Surface;
use backup_sim::party::MOST_PLAYERS;
use backup_sim::protocol::{Did, Event, Snapshot, Told};
use backup_sim::utils::vec3::Vec3;

use super::cues::{Cue, Source, carried};
use crate::content::placeholders::{grenade_rules, is_heavy};

/// From how far off a blast is only a thump, in metres, and how far off one becomes quieter as usual.
const FAR: f32 = 45.0;
const CARRIES: f32 = 26.0;
/// How often a flying round is heard, in steps.
const HISSES: u64 = 6;
/// How far below somebody's eyes their hands are, in metres.
const HANDS: f32 = 0.35;
/// How fast something hits the ground for as loud a knock as there is, in metres a second.
const HARD: f32 = 7.0;
/// The same for rolling, with one on hard ground.
const SPINS: f32 = 3.0;
/// How much louder all that is than other small things, as it is the only warning, and up to how far
/// off it is as loud as if it were near by, in metres.
const NEAR_BY: f32 = 3.0;
const CLEAR: f32 = 11.0;

/// How one sounds that lands on this.
fn lands(surface: Surface, is_heavy: bool) -> &'static str {
    match (surface, is_heavy) {
        (Surface::Concrete | Surface::Tile | Surface::Wet, true) => "bounce_hard_heavy",
        (Surface::Concrete | Surface::Tile | Surface::Wet, false) => "bounce_hard_light",
        (Surface::Metal | Surface::Grating, true) => "bounce_metal_heavy",
        (Surface::Metal | Surface::Grating, false) => "bounce_metal_light",
        (Surface::Wood, true) => "bounce_wood_heavy",
        (Surface::Wood, false) => "bounce_wood_light",
        (_, true) => "bounce_soft_heavy",
        (_, false) => "bounce_soft_light",
    }
}

/// And how it sounds once around as it rolls there.
fn rolls(surface: Surface, is_heavy: bool) -> &'static str {
    match (surface, is_heavy) {
        (Surface::Concrete | Surface::Tile | Surface::Wet, true) => "roll_hard_heavy",
        (Surface::Concrete | Surface::Tile | Surface::Wet, false) => "roll_hard_light",
        (Surface::Metal | Surface::Grating, true) => "roll_metal_heavy",
        (Surface::Metal | Surface::Grating, false) => "roll_metal_light",
        (Surface::Wood, true) => "roll_wood_heavy",
        (Surface::Wood, false) => "roll_wood_light",
        (_, true) => "roll_soft_heavy",
        (_, false) => "roll_soft_light",
    }
}

/// Whether a sound is one of those.
pub fn is_of_the_ground(name: &str) -> bool {
    name.starts_with("bounce_") || name.starts_with("roll_")
}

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
            Event::Thrown { kind, .. } => {
                add("throw", at, 1.0);
                // The lever is off only now, unless it was held on to without it.
                let all = now.live.iter().flatten();
                let mut own = all.filter(|one| one.what == Explosive::Grenade(kind));
                let fuse = grenade_rules().ok().and_then(|all| all[usize::from(kind)]);
                let fuse = fuse.map_or(0, |grenade| grenade.fuse);
                if own.any(|one| one.has_just_begun(who, fuse)) {
                    add("lever", at, 1.0);
                }
            }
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
            Event::Bounced {
                what,
                at,
                speed,
                surface,
            } => {
                let name = match what {
                    Explosive::Grenade(kind) => lands(surface, is_heavy(kind)),
                    Explosive::Round(_) => "clank",
                };
                let loud = (speed / HARD).clamp(0.3, 1.0) * NEAR_BY;
                add(name, Some(carried(ears, at, CLEAR)), loud);
            }
            Event::Rolled {
                what,
                at,
                speed,
                surface,
            } => {
                let is_heavy = matches!(what, Explosive::Grenade(kind) if is_heavy(kind));
                let loud = (speed / SPINS).clamp(0.35, 1.0) * NEAR_BY;
                let at = Some(carried(ears, at, CLEAR));
                add(rolls(surface, is_heavy), at, loud);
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::bank;
    use crate::config::paths;

    const ALL: [Surface; 10] = [
        Surface::Concrete,
        Surface::Metal,
        Surface::Wood,
        Surface::Grating,
        Surface::Tile,
        Surface::Wet,
        Surface::Earth,
        Surface::Grass,
        Surface::Gravel,
        Surface::Water,
    ];

    #[test]
    fn every_ground_has_its_sounds() {
        let folder = paths::core_pack().unwrap().join("sounds/blasts");
        let files = bank::files(&folder).unwrap();
        for surface in ALL {
            for is_heavy in [true, false] {
                for name in [lands(surface, is_heavy), rolls(surface, is_heavy)] {
                    assert!(files.contains_key(name), "{name}");
                    assert!(is_of_the_ground(name));
                }
            }
        }
    }

    /// Nothing on the screen tells of one, so ears have to.
    #[test]
    fn one_that_lies_near_is_loud_enough_to_be_a_warning() {
        let steps = bank::loudness(2.5);
        for far in [3.0, 6.0, 10.0] {
            let slow = 0.35 * NEAR_BY * bank::loudness(far);
            println!("{far} m: {slow}");
            assert!(slow > steps * if far < 7.0 { 0.35 } else { 0.18 }, "{far}");
        }
    }
}
