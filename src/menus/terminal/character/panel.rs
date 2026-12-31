//! The figure in a panel over the computer, large, like a thing that is inspected.

use anyhow::Result;
use backup_sim::stash::Slot;
use beam::Scene;

use super::Mirror;
use crate::content::looks::Kind;
use crate::content::outfit::Outfit;
use crate::menus::boxes::{Area, Boxes};
use crate::menus::letters;
use crate::menus::portrait::Portrait;
use crate::menus::stash::{EDGES, FAINT, HOW, LINE, NAME, PLAIN, Words, frame, panel};
use crate::stage::Stage;
use crate::storage::stash::Locker;

/// What G does, with the gear on and with it off.
const GEAR: [&str; 2] = ["G: gear off", "G: gear on"];

pub struct Panel {
    boxes: Boxes,
    portrait: Portrait,
}

impl Panel {
    /// It is drawn over all that the scene has already.
    pub fn new(scene: &Scene, stage: &Stage) -> Result<Self> {
        Ok(Self {
            boxes: Boxes::new(scene, 2),
            portrait: Portrait::new("oneself, large", scene, stage, 0.0)?,
        })
    }

    pub fn clear(&mut self) {
        self.boxes.clear();
        self.portrait.clear();
    }

    /// Show it if it is open. Returns the words that go with it.
    pub fn show(
        &mut self,
        mirror: &Mirror,
        outfit: &Outfit,
        locker: &Locker,
        width: f32,
        time: f32,
    ) -> Vec<Words> {
        self.clear();
        let Some(turning) = mirror.panel() else {
            return Vec::new();
        };
        let area = panel(width);
        frame(&mut self.boxes, area);
        let foot = area.y + area.high - LINE - 3.0;
        let room = Area {
            y: area.y + 2.0,
            high: foot - area.y - 4.0,
            ..area
        };
        self.portrait.show(outfit, turning, room, width, time);
        let left = area.x + EDGES;
        let mut words = Vec::new();
        let mut write = |text: &str, at, color| {
            let text = text.into();
            words.push(Words {
                words: text,
                at,
                color,
            });
        };
        write("You", (left, area.y + 4.0), NAME);
        let top = area.y + 4.0 + LINE * 1.5;
        for (line, (name, is_gear)) in (0u8..).zip(worn(outfit, locker)) {
            let color = if is_gear { PLAIN } else { FAINT };
            write(&name, (left, top + f32::from(line) * LINE), color);
        }
        write(HOW, (left, foot), FAINT);
        let gear = if mirror.is_bare() { GEAR[1] } else { GEAR[0] };
        let end = area.x + area.wide - EDGES;
        write(gear, (end - letters::width(gear), area.y + 4.0), FAINT);
        words
    }
}

/// What the figure has on, by name, and whether that is gear and not clothes.
fn worn(outfit: &Outfit, locker: &Locker) -> Vec<(String, bool)> {
    let is_seen = |slot| match slot {
        Slot::FirstWeapon | Slot::SecondWeapon => outfit.gun.is_some(),
        Slot::Helmet => outfit.helmet.is_some(),
        Slot::Vest | Slot::Backpack => !outfit.gear.is_empty(),
        Slot::Gloves => outfit.gloves.is_some(),
        Slot::Mask => outfit.mask.is_some(),
        Slot::Container => false,
    };
    let named = |slot| {
        let thing = locker.stash.get(locker.worn(slot)?)?;
        Some(locker.named(&thing.item))
    };
    // Only one of the guns is in the hands.
    let gun = [Slot::FirstWeapon, Slot::SecondWeapon].into_iter();
    let gun = gun.filter(|slot| is_seen(*slot)).find_map(named);
    let others = [
        Slot::Helmet,
        Slot::Mask,
        Slot::Vest,
        Slot::Backpack,
        Slot::Gloves,
    ]
    .into_iter();
    let others = others.filter(|slot| is_seen(*slot)).filter_map(named);
    let looks = [Kind::Shirt, Kind::Pants].into_iter();
    let looks = looks.filter_map(|kind| Some(outfit.looks.get(kind)?.name.clone()));
    let gear = gun.into_iter().chain(others).map(|name| (name, true));
    gear.chain(looks.map(|name| (name, false))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::looks::Looks;

    #[test]
    fn it_says_what_is_on_the_figure() {
        let locker = Locker::dressed();
        let outfit = locker.outfit(Looks::default());
        let all = worn(&outfit, &locker);
        assert!(all.len() > 4, "{all:?}");
        let bare = worn(&outfit.without_gear(), &locker);
        assert!(bare.len() == 2 && bare.iter().all(|(_, is_gear)| !is_gear));
        // The figure is in the middle, and a name goes no further.
        let room = panel(427.0).wide / 2.0 - EDGES - 40.0;
        for (name, _) in all {
            assert!(letters::width(&name) <= room, "{name}");
        }
    }
}
