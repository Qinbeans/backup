//! What being hurt looks like to whoever is.

use backup_sim::health::{Health, Limb, Wound};
use beam::Color;

use crate::config::constants::PICTURE_HEIGHT;
use crate::menus::{Area, Boxes};

/// Seconds until the red of a hit has gone.
const FADES: f32 = 0.45;
/// Seconds to fall down dead.
const FALLS: f32 = 0.7;
/// How wide the line for all of one's breath is.
const BREATH: f32 = 70.0;
/// Seconds after which one can leave.
const LIES: f32 = 1.8;

#[derive(Clone, Copy, Debug, Default)]
pub struct Pain {
    /// How strongly the picture is red from the last hit, from 0 to 1.
    flash: f32,
    /// Seconds since the end.
    dead: Option<f32>,
}

/// How near the end somebody is, from 0 to 1.
fn badly(health: &Health) -> f32 {
    let left = |limb: Limb| {
        let whole = Health::PERSON[limb as usize];
        f32::from(health.left(limb)) / f32::from(whole)
    };
    1.0 - left(Limb::Head).min(left(Limb::Torso))
}

impl Pain {
    pub fn feel(&mut self, wound: &Wound) {
        let much = f32::from(wound.damage + wound.stopped / 2) / 40.0;
        self.flash = self.flash.max(much.clamp(0.35, 1.0));
        if wound.killed {
            self.dead = Some(0.0);
        }
    }

    pub fn update(&mut self, delta: f32) {
        self.flash = (self.flash - delta / FADES).max(0.0);
        self.dead = self.dead.map(|since| since + delta);
    }

    pub fn is_dead(&self) -> bool {
        self.dead.is_some()
    }

    /// Whether there is nothing more to see of the end.
    pub fn is_over(&self) -> bool {
        self.dead.is_some_and(|since| since > LIES)
    }

    /// How far the body has fallen, from 0 to 1. It falls faster and faster.
    pub fn fallen(&self) -> f32 {
        let part = (self.dead.unwrap_or(0.0) / FALLS).min(1.0);
        part * part
    }

    /// Red over the picture, and along its edges for as long as one is badly hurt.
    pub fn show(&self, health: &Health, boxes: &mut Boxes, width: f32) {
        boxes.clear();
        let high = PICTURE_HEIGHT as f32;
        let red = |strong: f32| Color::new(110, 6, 4, (strong.clamp(0.0, 1.0) * 255.0) as u8);
        let mut fill = |x, y, wide, high, strong| {
            if strong > 0.01 {
                boxes.fill(Area { x, y, wide, high }, red(strong));
            }
        };
        let dead = self.fallen() * 0.45;
        fill(0.0, 0.0, width, high, (self.flash * 0.45).max(dead));
        let badly = badly(health);
        // In steps, as smooth colours were not to be had.
        for (deep, strong) in [(5.0, 0.55), (11.0, 0.35), (19.0, 0.2)] {
            let strong = strong * badly;
            fill(0.0, 0.0, width, deep, strong);
            fill(0.0, high - deep, width, deep, strong);
            fill(0.0, deep, deep, high - deep * 2.0, strong);
            fill(width - deep, deep, deep, high - deep * 2.0, strong);
        }
    }
}

/// How much breath is left, as a thin line at the bottom. With all of it there is none.
pub fn breath(left: f32, boxes: &mut Boxes, width: f32) {
    if left >= 1.0 {
        return;
    }
    let (x, y) = ((width - BREATH) / 2.0, PICTURE_HEIGHT as f32 - 7.0);
    let mut line = |wide, color| {
        let high = 2.0;
        boxes.fill(Area { x, y, wide, high }, color);
    };
    line(BREATH, Color::new(0, 0, 0, 120));
    let short = left < 0.25;
    let color = if short {
        (190, 70, 40)
    } else {
        (200, 196, 180)
    };
    line(
        (BREATH * left).round(),
        Color::new(color.0, color.1, color.2, 190),
    );
}

/// Everything turns green on the way out, and then black. `part` is how far that is.
pub fn out(part: f32, boxes: &mut Boxes, width: f32) {
    let area = Area {
        x: 0.0,
        y: 0.0,
        wide: width,
        high: PICTURE_HEIGHT as f32,
    };
    let bright = 1.0 - (part * 2.0 - 1.0).clamp(0.0, 1.0);
    let channel = |much: f32| (much * bright) as u8;
    let strong = (part * 4.0).clamp(0.0, 1.0) * 255.0;
    boxes.clear();
    let color = Color::new(channel(110.0), channel(255.0), channel(150.0), strong as u8);
    boxes.fill(area, color);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_shows_how_bad_it_is() {
        let mut health = Health::default();
        assert_eq!(badly(&health), 0.0);
        health.left[Limb::Torso as usize] = 45;
        assert_eq!(badly(&health), 0.5);
        health.left[Limb::LeftLeg as usize] = 0;
        assert_eq!(badly(&health), 0.5, "one can live with that");
    }

    #[test]
    fn the_end_takes_a_moment() {
        let mut pain = Pain::default();
        let wound = Wound {
            limb: Limb::Torso,
            damage: 34,
            stopped: 0,
            broke: false,
            killed: true,
        };
        pain.feel(&wound);
        assert!(pain.is_dead() && !pain.is_over());
        pain.update(FALLS / 2.0);
        assert_eq!(pain.fallen(), 0.25);
        pain.update(LIES);
        assert!(pain.is_over());
        assert_eq!(pain.fallen(), 1.0);
    }
}
