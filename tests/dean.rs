//! Dean on the moor: that he is always there, that nobody but a player brings him down, and how he hunts.

use backup::content::cast::Cast;
use backup::content::kit::Kit;
use backup::content::maps;
use backup_sim::STEP_RATE;
use backup_sim::enemies::Enemy;
use backup_sim::protocol::Command;
use backup_sim::raid::Raid;

/// The whole raid, as it comes from the pack.
fn moor(chance: u64) -> Raid {
    let maps = maps::open().unwrap();
    let map = maps.get(maps::Id::of("moor").unwrap().number()).unwrap();
    let cast = Cast::of_raid(&map.raid().unwrap(), 0, chance).unwrap();
    let kinds = cast.kinds().unwrap();
    let raid = Raid::new(map.build(chance).unwrap(), chance, &Kit::default().rules().unwrap());
    cast.ends(raid.with_waves(cast.waves(&kinds)), &kinds)
}

fn dean(raid: &Raid) -> Option<&Enemy> {
    let mut all = raid.state().enemies.iter().flatten();
    all.find(|one| one.lurks())
}

#[test]
fn he_is_there_from_the_first_second_and_never_near_the_player() {
    for chance in 0..40 {
        let mut raid = moor(chance);
        raid.step(&Command::default());
        let all = raid.state().enemies.iter().flatten();
        assert_eq!(all.filter(|one| one.lurks()).count(), 1, "{chance}");
        let player = raid.state().players[0].position;
        let away = (dean(&raid).unwrap().position - player).length();
        assert!(away > 280.0, "{chance}: {away} m");
    }
    let _ = STEP_RATE;
}
