use super::Page;
use crate::content::maps;

/// Worth knowing before a raid. Each is short enough for one line.
const TIPS: [&str; 10] = [
    "[Search] searches bodies, and cars too.",
    "[Count rounds] counts what is left in the magazine.",
    "[Open chamber] looks at the round in the chamber.",
    "[Fire mode] changes how a gun fires. Safe is one of the ways.",
    "[Lean left] and [Lean right] lean round a corner.",
    "The way out closes again after a minute.",
    "Plates wear out. A worn one stops less.",
    "Hurt arms shake, and hurt legs are slow and loud.",
    "Whoever carries too much is slow.",
    "Enemies see a torch or a laser from further off.",
];

/// While a raid on one of the maps, by its number, is getting ready. `chance` picks what is said.
pub fn page(map: usize, chance: usize) -> Page {
    let map = maps::all().get(map);
    Page {
        title: map.map_or("Raid", |map| map.name),
        lines: vec![
            map.map_or("", |map| map.says).into(),
            String::new(),
            TIPS[chance % TIPS.len()].into(),
        ],
        title_top: 150.0,
        body: (24.0, 176.0),
        ..Page::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::bindings::Bindings;
    use crate::config::constants::PICTURE_HEIGHT;

    #[test]
    fn everything_said_fits_on_the_narrowest_screen() {
        for map in 0..maps::all().len() {
            for chance in 0..TIPS.len() {
                let page = page(map, chance);
                let said = page
                    .lines
                    .iter()
                    .map(|line| Bindings::default().fill(line).len());
                let longest = said.max().unwrap();
                assert!(longest as f32 * 5.6 < 320.0 - 24.0, "{:?}", page.lines);
                assert!(page.body.1 + 3.0 * 14.0 < PICTURE_HEIGHT as f32 - 14.0);
            }
        }
    }
}
