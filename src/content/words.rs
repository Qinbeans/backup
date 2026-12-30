//! What things of the rules are called on the screen.

use std::borrow::Cow;

use backup_sim::player::Mode;

use super::{pack, placeholders};

pub fn mode(mode: Mode) -> &'static str {
    match mode {
        Mode::Safe => "Safe",
        Mode::Semi => "Semi",
        Mode::Pump => "Pump",
        Mode::Bolt => "Bolt",
        Mode::Auto => "Auto",
        Mode::Burst(2) => "2-round",
        Mode::Burst(3) => "3-round",
        Mode::Burst(_) => "4-round",
    }
}

/// The kind of grenade that has this number.
pub fn grenade(kind: u8) -> &'static str {
    let mut all = placeholders::grenades();
    let own = all.nth(kind.into());
    own.map_or("a grenade", |own| placeholders::looks(own).name)
}

/// The kind of round that has this number.
pub fn round(kind: u8) -> Cow<'static, str> {
    let ammo = pack::numbered("ammo", kind).and_then(|id| pack::Ammo::load(&id));
    ammo.map_or(Cow::Borrowed("a round"), |ammo| ammo.name.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounds_are_called_what_their_file_says() {
        let kind = pack::number("ammo", "core:5_56_open_tip").unwrap();
        assert_eq!(round(kind), "5.56 open tip");
        assert_eq!(round(255), "a round");
    }
}
