//! Shots of somebody who sees everybody else later than they are.

use backup_sim::protocol::Event;
use backup_sim::raid::MOST_LATE;
use backup_sim::utils::angle::Turn;
use backup_sim::utils::vec3::Vec3;

use crate::people::*;

/// Somebody walks a tenth of a metre in each step. Player 1 shoots at where their chest was so many
/// steps ago, and sees them so late. Returns whether that hits.
fn hits(aims: f32, sees: f32, is_afar: bool) -> bool {
    let walks = |step: f32| at(3.0 + step / 10.0, 35.0);
    let mut raid = party(2).with_enemy_at(dummy(), walks(0.0), Turn(0));
    raid.put_player(0, at(38.0, 58.0));
    if is_afar {
        raid = raid.from_afar();
    }
    let mut told = Vec::new();
    for step in 0..90u16 {
        raid.put_enemy(0, walks(step.into()));
        let mut command = look(&raid, 1, walks(60.0 - aims) + Vec3::new(0.0, 1.1, 0.0));
        command.aiming = true;
        command.fire = step == 60;
        // What the shot meets after its way.
        raid.sees_late(1, sees);
        told.extend(raid.step_all(&only(1, command)));
    }
    let fired = |event: &Event| matches!(event, Event::Fired { .. });
    assert_eq!(count(&told, 1, fired), 1);
    count(&told, 1, |event| matches!(event, Event::Wounded { .. })) == 1
}

#[test]
fn what_they_see_is_what_they_hit() {
    // It is on its way for about two steps, and nobody is wider than two either way.
    assert!(hits(-2.0, 0.0, false) && hits(-2.0, 0.0, true));
    assert!(!hits(10.0, 0.0, true));
    assert!(hits(10.0, 12.0, true));
    assert!(!hits(10.0, 12.0, false), "only from afar");
    assert!(!hits(-2.0, 12.0, true), "it is not there for them yet");
}

#[test]
fn nobody_shoots_at_what_is_long_gone() {
    let most = MOST_LATE - 2.0;
    for sees in [MOST_LATE, 40.0, 1e9] {
        assert!(hits(most, sees, true), "{sees}");
        assert!(!hits(38.0, sees, true), "{sees}");
    }
    assert!(!hits(38.0, f32::INFINITY, true) && hits(-2.0, f32::NAN, true));
}
