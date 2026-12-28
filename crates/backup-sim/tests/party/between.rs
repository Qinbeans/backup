//! What is seen between two moments.

use backup_sim::protocol::Command;
use backup_sim::utils::angle::Turn;

use crate::people::*;

#[test]
fn between_two_moments_everybody_is_on_their_way() {
    let mut raid = party(2);
    let walks = Command {
        forward: 1,
        yaw: Turn(65_000),
        ..Command::default()
    };
    let turns = Command {
        yaw: Turn(500),
        ..walks
    };
    for _ in 0..60 {
        raid.step_all(&only(1, walks));
    }
    let before = raid.snapshot();
    let mut there = Vec::new();
    for _ in 0..4 {
        raid.step_all(&only(1, turns));
        there.push(raid.snapshot());
    }
    let after = there[3];
    assert_eq!(before.between(&after, 1.0), after);
    assert_eq!(before.between(&before, 0.5), before);
    for (i, was) in there.iter().take(3).enumerate() {
        let part = (i + 1) as f32 / 4.0;
        let shown = before.between(&after, part);
        assert_eq!(shown.step, was.step);
        let off = shown.players[1].position - was.players[1].position;
        assert!(off.length() < 0.02, "{off:?}");
        // The short way round.
        let yaw = shown.players.get(1).unwrap().wants.yaw.0;
        assert!(!(500..=65_000).contains(&yaw), "{yaw}");
    }
    let start = before.players[1].position;
    raid.put_player(1, at(20.0, 40.0));
    let shown = before.between(&raid.snapshot(), 0.5);
    assert_eq!(shown.players[1].position, start, "nobody walks that far");
}
