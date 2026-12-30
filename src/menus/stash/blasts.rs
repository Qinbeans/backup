//! What the page of a grenade, or of a round that goes off, says about that.

use super::details::{Number, damage, number};
use crate::content::pack::{Bursts, Grenade};

/// What it does where it goes off.
pub fn bursts(bursts: &Bursts) -> Vec<Number> {
    let splinters = bursts.splinters;
    let mut numbers = vec![
        number("Blast", bursts.damage.to_string()),
        number("Blast reaches", format!("{:.1} m", bursts.reach)),
    ];
    if splinters.count == 0 {
        numbers.push(number("Splinters", "none"));
        return numbers;
    }
    numbers.extend([
        number("Splinters", splinters.count.to_string()),
        number("Each does", damage(1, splinters.damage)),
        number("Go through", format!("up to {}", splinters.penetration)),
        number("Splinters reach", format!("{:.0} m", splinters.reach)),
    ]);
    numbers
}

pub fn grenade(grenade: &Grenade) -> Vec<Number> {
    let seconds = |ms: u32| format!("{:.1} s", ms as f32 / 1000.0);
    let mut numbers = Vec::new();
    if grenade.wakes_ms > 0 {
        let after = seconds(grenade.wakes_ms);
        numbers.push(number("Goes off", format!("on impact after {after}")));
        numbers.push(number("At the latest", seconds(grenade.fuse_ms)));
    } else {
        numbers.push(number("Goes off after", seconds(grenade.fuse_ms)));
    }
    numbers.push(number(
        "Leaves the hand",
        format!("{:.0} m/s", grenade.speed),
    ));
    numbers.extend(bursts(&grenade.bursts));
    numbers
}
