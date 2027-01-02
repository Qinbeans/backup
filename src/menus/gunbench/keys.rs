//! The gunbench without a mouse. As long as no place of the gun is chosen, up and down go along what
//! is left of it, and Enter does what is there. Left and right go along the places of the gun.

use super::plan::guns;
use super::{GUNS, Gunbench, PRESETS, Spot};
use crate::menus::input::Input;
use crate::storage::stash::Locker;

/// Let the row at `at` be among those that are seen, of which there are so many.
fn seen_from(top: usize, at: usize, seen: usize) -> usize {
    top.clamp((at + 1).saturating_sub(seen), at)
}

impl Gunbench {
    /// Everything on the left, from the top down.
    fn stops(&self, locker: &Locker) -> Vec<Spot> {
        let guns = (0..guns(locker).len()).map(Spot::Gun);
        let presets = (0..locker.presets.len()).map(Spot::Preset);
        let mut stops: Vec<Spot> = guns.chain(presets).collect();
        if self.design.is_some() {
            stops.push(Spot::Save);
        }
        if self.preset.is_some() {
            stops.extend([Spot::Rename, Spot::Delete]);
        }
        stops.push(Spot::Build);
        stops
    }

    /// Whether the arrows are for what is on the left now.
    fn walks(&self) -> bool {
        let parts = self.parts.as_ref();
        self.placing.is_none() && parts.is_none_or(|parts| parts.chosen_place().is_none())
    }

    /// What the arrows are on, if they are there now.
    pub(super) fn walks_on(&self) -> Option<Spot> {
        self.on.filter(|_| self.walks())
    }

    /// Go along it. Returns what is chosen there.
    pub(super) fn walk(&mut self, input: &Input, locker: &Locker) -> Option<Spot> {
        if !self.walks() {
            return None;
        }
        let stops = self.stops(locker);
        let last = stops.len() - 1;
        // Something may have gone since.
        let now = self
            .on
            .and_then(|on| stops.iter().position(|one| *one == on));
        let next = match (input.down, input.up, now) {
            _ if input.home => Some(0),
            _ if input.end => Some(last),
            (true, false, Some(now)) => Some(if now == last { 0 } else { now + 1 }),
            (true, false, None) => Some(0),
            (false, true, Some(now)) if now > 0 => Some(now - 1),
            (false, true, _) => Some(last),
            _ => now,
        };
        let moved = next != now;
        self.on = next.map(|next| stops[next]);
        if moved {
            self.deletes = false;
            match self.on {
                Some(Spot::Gun(at)) => self.tops.0 = seen_from(self.tops.0, at, GUNS),
                Some(Spot::Preset(at)) => self.tops.1 = seen_from(self.tops.1, at, PRESETS),
                _ => {}
            }
        }
        self.on.filter(|_| input.choose && !input.click)
    }

    /// Move the list of what it takes, if it is longer than its room.
    pub(super) fn scroll(&mut self, input: &Input) {
        let pages = i32::from(input.page_down) - i32::from(input.page_up);
        if pages == 0 && input.wheel == 0.0 {
            return;
        }
        let long = self.lists().into_iter().find(|list| list.last() > 0);
        let Some(long) = long else { return };
        let wheel = match long.area.holds(input.pointer) {
            true => -input.wheel.signum() as i32 * i32::from(input.wheel != 0.0),
            false => 0,
        };
        let by = wheel + pages * (long.seen() as i32 - 1);
        self.scrolled = (long.top as i32 + by).clamp(0, long.last() as i32) as usize;
    }
}
