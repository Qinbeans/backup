//! What the player does with their own figure: it is turned with the mouse like a thing that is
//! inspected, seen without the gear, or large.

use crate::content::looks::Looks;
use crate::content::outfit::Outfit;
use crate::menus::boxes::Area;
use crate::menus::input::Input;
use crate::menus::pages::Pages;
use crate::menus::portrait::HEAD;
use crate::menus::screens::Section;
use crate::menus::stash::panel;
use crate::menus::terminal::layout::{self, FIGURE};
use crate::menus::turning::Turning;
use crate::storage::stash::Locker;

/// From a little to the side and above. It looks at whoever looks at it.
const FIRST: (f32, f32) = (200.0, -8.0);
/// How close the head is seen.
const CLOSE: f32 = 2.3;

/// How many notches of the wheel closer it is in the panel.
const LARGER: f32 = 1.2;

#[derive(Clone, Copy, Debug)]
pub struct Mirror {
    /// On the glass.
    turning: Turning,
    /// In the panel, while that is open.
    closely: Option<Turning>,
    /// Without the gear.
    is_bare: bool,
    /// Whether it is the head that is seen.
    on_head: bool,
}

impl Default for Mirror {
    fn default() -> Self {
        Self {
            turning: Turning::new(FIRST, false),
            closely: None,
            is_bare: false,
            on_head: false,
        }
    }
}

/// Where the figure is in a picture this wide.
fn figure(width: f32) -> Area {
    Area {
        x: FIGURE.x + layout::shift(width),
        ..FIGURE
    }
}

impl Mirror {
    /// Call every frame, before moving along the rows. Returns what is left to do for those.
    pub fn update(&mut self, pages: &Pages, input: &Input, delta: f32) -> Input {
        let Some(section) = pages.screen().section() else {
            // Whoever comes back is seen from ahead again.
            *self = Self::default();
            return *input;
        };
        let mut left = *input;
        if section.is_on_head() != self.on_head {
            self.on_head = section.is_on_head();
            let (close, above) = if self.on_head {
                (CLOSE, HEAD)
            } else {
                (1.0, 0.0)
            };
            self.turning.go_to(close, above);
        }
        self.is_bare ^= std::mem::take(&mut left.own);
        let nothing = Input {
            pointer: input.pointer,
            width: input.width,
            ..Input::default()
        };
        if let Some(turning) = &mut self.closely {
            let area = panel(input.width);
            let is_beside = (input.click || input.context) && !area.holds(input.pointer);
            if input.back || input.details || is_beside {
                self.closely = None;
            } else {
                let keys = f32::from(i8::from(input.up) - i8::from(input.down));
                turning.update(input, area, input.wheel + keys, delta);
            }
            return nothing;
        }
        if input.details {
            // As it is on the glass, but there is more room.
            let mut turning = self.turning;
            turning.get_closer(LARGER);
            self.closely = Some(turning);
            return nothing;
        }
        let area = figure(input.width);
        let is_over = area.holds(input.pointer);
        let closer = if is_over { input.wheel } else { 0.0 };
        self.turning.update(input, area, closer, delta);
        if is_over {
            (left.click, left.context, left.wheel) = (false, false, 0.0);
        }
        left
    }

    /// Whether the figure is seen large.
    pub fn is_close(&self) -> bool {
        self.closely.is_some()
    }

    pub fn is_bare(&self) -> bool {
        self.is_bare
    }

    /// Where the figure is seen on the glass, and how.
    pub fn glass(&self, width: f32) -> Option<(Area, &Turning)> {
        let is_there = self.closely.is_none();
        is_there.then(|| (figure(width), &self.turning))
    }

    /// How it is seen in the panel, while that is open.
    pub fn panel(&self) -> Option<&Turning> {
        self.closely.as_ref()
    }

    /// What the figure has on: what the player wears, but for the look that is chosen now.
    pub fn outfit(&self, pages: &Pages, worn: Looks, locker: &Locker) -> Outfit {
        let looks = match pages.screen().section() {
            Some(Section::Looks(kind)) => worn.with(kind, pages.selected()),
            _ => worn,
        };
        let outfit = locker.outfit(looks);
        match (self.is_bare, self.on_head) {
            (true, _) => outfit.without_gear(),
            (false, true) => outfit.bare_headed(),
            (false, false) => outfit,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::looks::Kind;
    use crate::menus::screens::{Screen, Tab};

    const WIDTH: f32 = 427.0;
    const FRAME: f32 = 1.0 / 60.0;

    fn at(pointer: (f32, f32)) -> Input {
        Input {
            pointer,
            width: WIDTH,
            ..Input::default()
        }
    }

    fn on_figure() -> Input {
        let area = figure(WIDTH);
        at((area.x + 30.0, area.y + 60.0))
    }

    #[test]
    fn what_is_done_on_the_figure_does_nothing_else() {
        let pages = Pages::new(&[Screen::Looks(Kind::Shirt)]);
        let mut mirror = Mirror::default();
        let mut input = on_figure();
        (input.click, input.holding, input.wheel) = (true, true, 1.0);
        let left = mirror.update(&pages, &input, FRAME);
        assert!(!left.click && left.wheel == 0.0 && mirror.turning.is_held());
        // Beside it, the list gets all of it.
        let mut mirror = Mirror::default();
        input.pointer = (100.0, 100.0);
        assert_eq!(mirror.update(&pages, &input, FRAME), input);
        assert!(!mirror.turning.is_held());
    }

    #[test]
    fn the_panel_is_closed_before_the_page() {
        let pages = Pages::new(&[Screen::Terminal(Tab::Character)]);
        let mut mirror = Mirror::default();
        let mut open = |input: Input| {
            let details = Input {
                details: true,
                ..on_figure()
            };
            mirror.update(&pages, &details, FRAME);
            assert!(mirror.is_close() && mirror.glass(WIDTH).is_none());
            let left = mirror.update(&pages, &input, FRAME);
            assert_eq!(left, at(input.pointer), "nothing else comes of it");
            let is_closed = !mirror.is_close();
            mirror.closely = None;
            is_closed
        };
        let over = on_figure();
        assert!(open(Input { back: true, ..over }));
        assert!(open(Input {
            details: true,
            ..over
        }));
        assert!(open(Input {
            click: true,
            ..at((3.0, 60.0))
        }));
        assert!(!open(Input {
            click: true,
            tab_left: true,
            choose: true,
            ..over
        }));
        assert!(!open(Input { own: true, ..over }));
        assert!(mirror.is_bare());
        let market = Pages::new(&[Screen::Terminal(Tab::Market)]);
        assert_eq!(mirror.update(&market, &over, FRAME), over);
        assert!(!mirror.is_bare(), "it was left");
    }

    #[test]
    fn a_look_is_seen_before_it_is_worn() {
        let locker = Locker::dressed();
        let mut mirror = Mirror::default();
        let worn = Looks::default();
        let mut seen = |screen, row| {
            let mut pages = Pages::new(&[screen]);
            pages.select(row);
            mirror.update(&pages, &on_figure(), FRAME);
            mirror.outfit(&pages, worn, &locker)
        };
        let all = seen(Screen::Terminal(Tab::Character), 3);
        assert_eq!(all, locker.outfit(worn));
        assert!(all.helmet.is_some() && all.gun.is_some());
        let shirt = seen(Screen::Looks(Kind::Shirt), 3);
        assert_eq!(shirt.looks, worn.with(Kind::Shirt, 3));
        assert_eq!(shirt.helmet, all.helmet);
        let hair = seen(Screen::Looks(Kind::Hair), 1);
        assert_eq!(hair.looks, worn.with(Kind::Hair, 1), "the shirt is gone");
        assert_eq!((hair.helmet, &hair.gear), (None, &all.gear));
    }
}
