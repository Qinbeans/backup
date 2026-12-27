use backup_sim::stash::{Grid, Place, Slot};

use super::{Act, Mode, Page, Row, Screen};
use crate::content::placeholders::looks;
use crate::storage::stash::Locker;

/// Where a raid is prepared. Its lines are about the kit, see [`lines`].
///
/// What is in it is still a proposal (docs/GAME.md, "Menus").
pub fn page(mode: Mode) -> Page {
    let ready = match mode {
        Mode::Tunnels => Act::Start(mode),
        Mode::Arena => Act::Open(Screen::Wip(mode.name())),
    };
    let unfinished = |name| Row::Choice(name, Act::Open(Screen::Wip(name)));
    Page {
        title: mode.name(),
        lines: Vec::new(),
        rows: vec![
            Row::Choice("Ready", ready),
            Row::Choice("Stash", Act::Open(Screen::Stash)),
            unfinished("Insurance"),
            unfinished("Org"),
            Row::Choice("Back", Act::Back),
        ],
        ..Page::default()
    }
}

/// Who is coming, with what, and what they may regret.
pub fn lines(locker: &Locker) -> Vec<String> {
    let stash = &locker.stash;
    let weapons: Vec<_> = [Slot::FirstWeapon, Slot::SecondWeapon]
        .into_iter()
        .filter_map(|slot| Some(looks(&stash.worn(slot)?.item.kind).name))
        .collect();
    let taken = |place| match place {
        Place::Worn(_) => true,
        Place::Tiles { grid, .. } => grid == Grid::Backpack,
        // Part of what it is on.
        Place::Fitted { .. } => false,
    };
    let things = stash.things().filter(|(_, p)| taken(p.place)).count();
    let with = match weapons[..] {
        [] => "no weapon".into(),
        _ => weapons.join(" and "),
    };
    let mut lines = vec![format!(
        "You: {with}, {things} {} in all",
        if things == 1 { "thing" } else { "things" }
    )];
    for kind in stash.missing(&locker.catalogue) {
        lines.push(format!("No {} in your backpack", looks(&kind).name));
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn warns_of_a_gun_without_magazines() {
        let mut locker = Locker::with_everything().unwrap();
        assert_eq!(lines(&locker), ["You: no weapon, 0 things in all"]);
        let mut things = locker.stash.things();
        let is = |kind: &str| kind == "placeholder:g9";
        let (g9, _) = things.find(|(_, p)| is(&p.item.kind)).unwrap();
        drop(things);
        let worn = Place::Worn(Slot::FirstWeapon);
        locker.stash.put(g9, worn, &locker.catalogue).unwrap();
        let expected = ["You: G9, 1 thing in all", "No G9 magazine in your backpack"];
        assert_eq!(lines(&locker), expected);
    }
}
