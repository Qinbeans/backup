//! What things of the rules are called on the screen.

use backup_sim::player::Mode;

pub fn mode(mode: Mode) -> &'static str {
    match mode {
        Mode::Safe => "Safe",
        Mode::Semi => "Semi",
        Mode::Pump => "Pump",
        Mode::Auto => "Auto",
        Mode::Burst(2) => "2-round",
        Mode::Burst(3) => "3-round",
        Mode::Burst(_) => "4-round",
    }
}
