//! What the screen after dying says of who it was, and with what.

use backup_sim::protocol::Harm;

use crate::content::kit::Gun;
use crate::content::pack::{Npc, Weapon};

/// Nearer than this it is not worth a word how far off they were, in metres.
const CLOSE: f32 = 10.0;

/// The words for a wound that one's own legs did, by walking on broken ones.
pub const HOBBLED: &str = "You walked on two broken legs";
/// And by a fall.
pub const FELL: &str = "You fell too far";

/// An enemy who did this from so many metres away.
pub fn enemy(npc: &Npc, how: Harm, metres: f32) -> String {
    let gun = npc.fires().ok().flatten();
    line(&npc.name, how, gun.as_ref(), metres)
}

/// The same of another player, by name.
pub fn player(name: &str, how: Harm, metres: f32) -> String {
    line(name, how, None, metres)
}

fn line(who: &str, how: Harm, gun: Option<&Gun>, metres: f32) -> String {
    let gun = gun.and_then(|gun| Weapon::load(gun.folder).ok());
    let with = match (how, gun) {
        (Harm::Shot, Some(gun)) => format!(" with the {}", gun.name),
        (Harm::Fire, _) => " with fire".into(),
        (Harm::Blast, _) => " with a shell".into(),
        (Harm::Blow, _) => " with a blow".into(),
        (Harm::Quake, _) => " with a shock".into(),
        _ => String::new(),
    };
    let far = match how {
        Harm::Shot if metres >= CLOSE => format!(", {metres:.0} m away"),
        _ => String::new(),
    };
    format!("{who}{with}{far}")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The narrowest screen has room for so many letters in a line of a page.
    const LETTERS: usize = 46;

    #[test]
    fn it_says_who_it_was_and_with_what() {
        let sniper = Npc::load("sniper").unwrap();
        let line = enemy(&sniper, Harm::Shot, 212.4);
        assert_eq!(line, "Sniper with the HUNTX, 212 m away");
        assert_eq!(enemy(&sniper, Harm::Shot, 3.0), "Sniper with the HUNTX");
        let welder = Npc::load("welder").unwrap();
        assert_eq!(enemy(&welder, Harm::Fire, 3.0), "Welder with fire");
        let bandit = Npc::load("bandit_a").unwrap();
        assert_eq!(enemy(&bandit, Harm::Blow, 1.0), "Bandit with a blow");
        assert_eq!(player("Somebody", Harm::Shot, 4.0), "Somebody");
    }

    #[test]
    fn everybody_who_comes_has_a_line_that_fits_and_shows_no_id() {
        let folder = crate::config::paths::core_pack().unwrap().join("npcs");
        let mut many = 0;
        for file in std::fs::read_dir(folder).unwrap() {
            let path = file.unwrap().path();
            if path.extension().is_none_or(|kind| kind != "json") {
                continue;
            }
            let id = path.file_stem().unwrap().to_str().unwrap().to_owned();
            let Ok(npc) = Npc::load(&id) else { continue };
            many += 1;
            for how in [Harm::Shot, Harm::Blow, Harm::Fire, Harm::Blast, Harm::Quake] {
                let line = enemy(&npc, how, 340.0);
                assert!(line.len() <= LETTERS, "{line}");
                assert!(!line.contains(['_', ':']), "{line}");
            }
        }
        assert!(many > 20, "{many}");
    }
}
