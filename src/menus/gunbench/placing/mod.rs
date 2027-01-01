//! Smart placement: the gun is seen closely, and the parts on its rails are moved along them with the
//! mouse or the arrows. A ghost snaps from slot to slot and says what is in the way.

mod along;
mod carried;
mod checks;
mod ghost;
mod spots;
mod view;
mod why;

use backup_sim::stash::{Id, Side};
use backup_sim::utils::vec3::Vec3;

pub use crate::menus::stash::parts::rails::{Line, Rails};
use along::{Along, Carrier, To};
use checks::Wanted;
pub use checks::Why;
pub use ghost::{Ghosts, Moved};
pub use spots::Good;
pub use view::{draw, offer};
pub use why::{Clamped, clamped};

use super::Gunbench;
use super::plan::{self, Plan};
use crate::menus::boxes::Area;
use crate::menus::input::Input;
use crate::menus::stash::parts::Parts;
use crate::menus::stash::pictures::Shown;
use crate::storage::stash::Locker;

/// How many times as large as at first the gun is seen once one has zoomed in.
const ZOOMED: f32 = 1.4;
/// A rail is pointed at if it is no further away than that, in pixels.
const NEAR: f32 = 9.0;
/// So far the pointer goes with the button down until a part comes along.
const PULL: f32 = 3.0;
/// How far from the rail a part is held, for its ghost to be seen.
const LIFTED: f32 = 16.0;
/// How much nearer to the eye it is then, as a part of the way there.
const IN_FRONT: f32 = 0.03;
/// The buttons, from the edges of what is below the gun.
const BUTTON: Area = Area {
    x: 3.0,
    y: 15.0,
    wide: 86.0,
    high: 12.0,
};
const DONE: f32 = 28.0;
/// Said of the section of rail that a part is on.
const COMES: &str = "The rail comes along";

/// A part that the mouse has hold of.
#[derive(Clone, Copy, Debug)]
struct Held {
    at: u8,
    /// Where the pointer took it. Without that it has it where it is clamped.
    from: Option<(f32, f32)>,
}

/// Where a part would go.
#[derive(Clone, Debug, PartialEq)]
pub struct Ghost {
    pub to: To,
    /// Why it cannot.
    pub why: Option<Why>,
    /// Whether goggles go up when one aims through it there. None if it is nothing to look through.
    pub lifts_goggles: Option<bool>,
}

/// What is done at a rail.
#[derive(Clone, Debug)]
pub struct Placing {
    pub side: Side,
    held: Option<Held>,
    pub ghost: Option<Ghost>,
    /// How far the part is dragged, in pixels.
    by: Option<(f32, f32)>,
    /// The good spots of the chosen part, once they are worked out.
    pub good: Vec<Good>,
    /// What those were worked out for.
    of: Option<u8>,
    /// What came of the last thing that was done, and whether it went well.
    pub says: Option<(String, bool)>,
}

impl Placing {
    fn at(side: Side) -> Self {
        Self {
            side,
            held: None,
            ghost: None,
            by: None,
            good: Vec::new(),
            of: None,
            says: None,
        }
    }

    /// The gun is not as it was.
    pub fn forget(&mut self) {
        self.of = None;
    }

    /// Whether the mouse has a part.
    pub fn is_dragging(&self) -> bool {
        self.by.is_some()
    }

    fn let_go(&mut self) {
        (self.held, self.ghost, self.by) = (None, None, None);
    }
}

/// Where the button for it is, in the picture of the gun.
pub fn begins(parts: &Parts) -> Area {
    let room = parts.room();
    Area {
        x: room.x + room.wide - BUTTON.wide - BUTTON.x,
        y: room.y + room.high - BUTTON.high - 2.0,
        ..BUTTON
    }
}

/// Where the one is that places everything, and the one that ends it.
pub fn buttons(parts: &Parts) -> [Area; 2] {
    let foot = parts.foot();
    let all = Area {
        x: foot.x + BUTTON.x,
        y: foot.y + foot.high - BUTTON.y,
        ..BUTTON
    };
    let done = Area {
        x: foot.x + foot.wide - DONE - BUTTON.x,
        wide: DONE,
        ..all
    };
    [all, done]
}

impl Gunbench {
    /// The gun as it would be, and where its rails are seen.
    pub(super) fn seen(&self) -> Option<(&Parts, &Plan, Id)> {
        let draft = self.draft.as_ref()?;
        Some((self.parts.as_ref()?, draft, draft.gun?))
    }

    /// Everything on the rails of the gun, from one rail to the next and from the rear to the front.
    fn on_rails(&self) -> Vec<Clamped> {
        let Some((_, draft, gun)) = self.seen() else {
            return Vec::new();
        };
        let mut all = clamped(&draft.after, gun);
        all.retain(|part| self.rails.on(part.side).is_some());
        all.sort_by_key(|part| (part.side, part.slot));
        all
    }

    /// The part that is moved now.
    pub(super) fn moves(&self) -> Option<Clamped> {
        self.placing.as_ref()?;
        let at = self.parts.as_ref()?.chosen_place()?;
        self.on_rails().into_iter().find(|part| part.at == at)
    }

    /// The rail that one has zoomed in on.
    pub(super) fn offers(&self) -> Option<&Line> {
        let parts = self.parts.as_ref().filter(|_| self.placing.is_none())?;
        let on = self.on_rails();
        // What is chosen says which one is meant, from however far it is seen.
        if let Some(side) = parts.chosen_place().and_then(|at| self.side_of(at)) {
            return self.rails.on(side).filter(|line| is_of_use(line, &on));
        }
        if parts.nearer() < ZOOMED {
            // Nobody would know that a section can go elsewhere, so that is there from the start.
            let section = on.iter().find(|part| part.side.is_holes())?;
            return self.rails.on(section.side);
        }
        let near = self.near.and_then(|side| self.rails.on(side));
        let side = || {
            let room = parts.room();
            let middle = (room.x + room.wide / 2.0, room.y + room.high / 2.0);
            let wanted = |line: &Line| is_of_use(line, &on);
            self.rails
                .on(self.rails.near(parts, middle, f32::MAX, wanted)?)
        };
        let near = near.filter(|line| line.is_seen(parts) && is_of_use(line, &on));
        near.or_else(side)
    }

    /// Whether the chosen place is one for a section of rail, with nothing there yet.
    pub(super) fn waits_for_a_section(&self) -> bool {
        let at = self.parts.as_ref().and_then(Parts::chosen_place);
        let side = at.and_then(|at| self.side_of(at));
        let is_empty = |at| self.on_rails().iter().all(|part| Some(part.at) != at);
        side.is_some_and(Side::is_holes) && is_empty(at)
    }

    /// The side that a place is on, if it is for a rail.
    fn side_of(&self, at: u8) -> Option<Side> {
        let (_, draft, gun) = self.seen()?;
        let all = &draft.after.catalogue;
        let kind = all.kind(&draft.after.stash.get(gun)?.item)?;
        kind.mounts.get(usize::from(at))?.side
    }

    /// A click on the mark of an empty place on a rail brings that rail closer, with the button.
    pub(super) fn bring_to(&mut self, at: u8) {
        let is_empty = self.on_rails().iter().all(|part| part.at != at);
        let side = self
            .side_of(at)
            .filter(|side| self.rails.on(*side).is_some());
        if let Some(side) = side.filter(|_| is_empty) {
            (self.near, self.is_brought) = (Some(side), true);
            self.face(side);
        }
    }

    /// Away from the rail again that a click brought closer.
    pub(super) fn go_back(&mut self) {
        if std::mem::take(&mut self.is_brought)
            && let Some(parts) = &mut self.parts
        {
            parts.look_from_afar();
        }
    }

    /// The rail that is pointed at, if nothing on it is.
    pub(super) fn points_at(&self, pointer: (f32, f32)) -> Option<&Line> {
        let parts = self.parts.as_ref()?;
        let is_free = parts.room().holds(pointer) && parts.pointed(pointer).is_none();
        let on = is_free.then(|| self.on_rails())?;
        let wanted = |line: &Line| is_of_use(line, &on);
        let side = self.rails.near(parts, pointer, NEAR, wanted)?;
        self.rails.on(side)
    }

    /// Before it is begun: the wheel, the button and its key. Returns whether it is begun.
    pub(super) fn begin(&mut self, input: &Input) -> bool {
        let Some(parts) = &self.parts else {
            return false;
        };
        if input.wheel != 0.0 && parts.room().holds(input.pointer) {
            let most = 3.0 * NEAR;
            let on = self.on_rails();
            let wanted = |line: &Line| is_of_use(line, &on);
            let near = self.rails.near(parts, input.pointer, most, wanted);
            self.near = near.or(self.near);
        }
        let on_button = input.click && begins(parts).holds(input.pointer);
        let side = match self.offers() {
            Some(line) if on_button || input.search => Some(line.side),
            None if input.search => {
                // The rail of the chosen place, or the first.
                let at = parts.chosen_place();
                let parts = self.on_rails();
                let on = parts.iter().find(|part| Some(part.at) == at);
                on.or(parts.first()).map(|part| part.side).or(self
                    .rails
                    .0
                    .first()
                    .map(|line| line.side))
            }
            _ => None,
        };
        // The bare rail itself is as good as a button.
        let pointed = || self.points_at(input.pointer).filter(|_| input.click);
        let side = side.or_else(|| pointed().map(|line| line.side));
        let Some(side) = side else { return false };
        let chosen = self.parts.as_ref().and_then(Parts::chosen_place);
        self.place_on(side, chosen);
        true
    }

    /// Begin it on a rail, with this part if it is on that, or else with the first one there.
    fn place_on(&mut self, side: Side, at: Option<u8>) {
        let on: Vec<u8> = self
            .on_rails()
            .into_iter()
            .filter(|part| part.side == side)
            .map(|part| part.at)
            .collect();
        let at = at.filter(|at| on.contains(at)).or(on.first().copied());
        if let Some(parts) = &mut self.parts {
            parts.look_closely(true);
            parts.choose(at);
        }
        self.placing = Some(Placing::at(side));
        self.face(side);
    }

    /// Look at a rail from its side.
    fn face(&mut self, side: Side) {
        let Some(parts) = &mut self.parts else { return };
        let Some(ends) = self.rails.on(side).and_then(Line::ends) else {
            return;
        };
        let is_from_left = parts.yaw().to_radians().sin() > 0.0;
        let yaw = if is_from_left { 90.0 } else { -90.0 };
        let from = match side {
            Side::Top => (yaw, -10.0),
            Side::Below | Side::LowerHoles => (yaw, 10.0),
            Side::Right | Side::RightHoles => (-90.0, -4.0),
            Side::Left | Side::LeftHoles => (90.0, -4.0),
        };
        parts.face(from, ends);
    }

    pub(super) fn stop_placing(&mut self) {
        if self.placing.take().is_some()
            && let Some(parts) = &mut self.parts
        {
            parts.look_closely(false);
        }
        self.go_back();
    }

    /// A new part that was just tried is dragged on from the list.
    pub(super) fn drag_on(&mut self, input: &Input) {
        let Some((from, at)) = self.grabs else { return };
        if !input.holding {
            self.grabs = None;
        } else if (from.0 - input.pointer.0).hypot(from.1 - input.pointer.1) > PULL {
            self.grabs = None;
            self.take(at, None);
        }
    }

    /// Take hold of a part on a rail. Pulled `from` a point it stays in its slot until the pointer goes on,
    /// however the gun is turned for it. Without that it is where the pointer is.
    pub(super) fn take(&mut self, at: u8, from: Option<(f32, f32)>) {
        let on = self.on_rails();
        let Some(part) = on.iter().find(|part| part.at == at) else {
            return;
        };
        self.place_on(part.side, Some(at));
        if let Some(placing) = &mut self.placing {
            placing.held = Some(Held { at, from });
        }
    }

    /// Whatever is done at it in a frame.
    pub(super) fn place(&mut self, input: &Input, locker: &Locker, delta: f32) {
        let Some(parts) = &self.parts else { return };
        let [all, done] = buttons(parts);
        let clicks = |area: Area| input.click && area.holds(input.pointer);
        if clicks(done) || input.choose {
            return self.stop_placing();
        }
        if clicks(all) || input.search {
            self.place_all(locker, input.width);
        }
        self.choose_part(input);
        self.step(input, locker);
        self.look_for_good();
        self.drag(input, locker);
        let is_busy = self.placing.as_ref().is_some_and(|now| now.held.is_some());
        if let Some(parts) = &mut self.parts {
            parts.tell(None, input.pointer, delta);
            parts.turn(input, is_busy, delta);
        }
    }

    /// Another part, with a click on it or the keys, or another rail without any.
    fn choose_part(&mut self, input: &Input) {
        let Some(parts) = &self.parts else { return };
        let Some(placing) = &self.placing else { return };
        let on = self.on_rails();
        let down = i32::from(input.down) - i32::from(input.up);
        if down != 0 && !on.is_empty() {
            let now = on
                .iter()
                .position(|part| Some(part.at) == parts.chosen_place());
            let next = now.map_or(0, |now| {
                (now as i32 + down).rem_euclid(on.len() as i32) as usize
            });
            let (at, side) = (on[next].at, on[next].side);
            let is_same = side == placing.side;
            self.choose_at(side, Some(at));
            if !is_same {
                self.face(side);
            }
            return;
        }
        if !input.click || !parts.room().holds(input.pointer) {
            return;
        }
        // The clamp of a part is thin, and the rail is seen through it: what is over a slot is meant too.
        let over = || {
            let line = self.rails.on(placing.side)?;
            let (slot, off) = line.nearest(parts, input.pointer)?;
            let covers = |part: &&Clamped| {
                let is_here = part.side == placing.side && off <= NEAR;
                is_here && part.reach.covered(part.slot).each().any(|one| one == slot)
            };
            on.iter().find(covers).map(|part| part.at)
        };
        let under = parts.part_under(input.pointer);
        let under = under.filter(|at| on.iter().any(|part| part.at == *at));
        let under = under.or_else(over);
        if let Some(part) = on.iter().find(|part| Some(part.at) == under) {
            let from = Some(input.pointer);
            let (at, side) = (part.at, part.side);
            self.choose_at(side, Some(at));
            if let Some(placing) = &mut self.placing {
                placing.held = Some(Held { at, from });
            }
        } else if let Some(side) =
            (self.rails).near(parts, input.pointer, NEAR, |line| is_of_use(line, &on))
            && side != placing.side
        {
            self.choose_at(side, None);
        }
    }

    fn choose_at(&mut self, side: Side, at: Option<u8>) {
        if let Some(parts) = &mut self.parts {
            parts.choose(at);
        }
        self.placing = Some(Placing::at(side));
    }

    fn look_for_good(&mut self) {
        let part = self.moves();
        let now = part.as_ref().map(|part| part.at);
        let is_known = self
            .placing
            .as_ref()
            .is_none_or(|placing| placing.of == now);
        if is_known && now.is_some() {
            return;
        }
        let good = part.zip(self.seen());
        let good = good.map(|(part, (_, draft, gun))| spots::good(&draft.after, gun, &part));
        if let Some(placing) = &mut self.placing {
            (placing.good, placing.of) = (good.unwrap_or_default(), now);
        }
    }

    /// Left and right: one slot along the rail, and at the end of a section one hole with that. Where it
    /// cannot be, only its ghost goes on, so that it gets past what is in the way.
    fn step(&mut self, input: &Input, locker: &Locker) {
        let right = i32::from(input.right) - i32::from(input.left);
        let is_dragged = self.placing.as_ref().is_none_or(|now| now.held.is_some());
        if right == 0 || is_dragged {
            return;
        }
        let Some((part, (parts, draft, gun))) = self.moves().zip(self.seen()) else {
            return;
        };
        let Some(line) = self.rails.on(part.side) else {
            return;
        };
        let across = |slot| line.at(slot).map(|at| parts.seen_at(at).0);
        let is_to_the_right = across(part.slot + 1) > across(part.slot);
        let by = if is_to_the_right { right } else { -right };
        let ghost = self.placing.as_ref().and_then(|now| now.ghost.as_ref());
        let own = To {
            slot: part.slot,
            hole: None,
        };
        let along = Along::of(&draft.after, gun, &part);
        let next = along.next(ghost.map_or(own, |ghost| ghost.to), by > 0);
        let why = next.and_then(|to| along.why(&draft.after, gun, to));
        let Some(to) = next else {
            let is_holes = part.side.is_holes() || along.carrier.is_some();
            if let Some(placing) = self.placing.as_mut().filter(|now| now.ghost.is_none()) {
                let says = match is_holes {
                    true => "The holes end here",
                    false => "The rail ends here",
                };
                placing.says = Some((says.into(), false));
            }
            return;
        };
        if let Some(placing) = &mut self.placing {
            placing.says = None;
            placing.ghost = None;
            if why.is_some() || to == own {
                placing.ghost = (to != own).then_some(Ghost {
                    to,
                    why,
                    lifts_goggles: None,
                });
                return;
            }
        }
        self.slide_to(&part, to);
        self.look(locker, input.width);
        if let Some(placing) = self.placing.as_mut().filter(|_| to.hole.is_some()) {
            placing.says = Some((COMES.into(), true));
        }
    }

    /// Where the part goes that the mouse has, and letting go of it there.
    fn drag(&mut self, input: &Input, locker: &Locker) {
        let Some(held) = self.placing.as_ref().and_then(|placing| placing.held) else {
            return;
        };
        let Some((part, (parts, draft, gun))) = self.moves().zip(self.seen()) else {
            return;
        };
        if held.at != part.at {
            return;
        }
        let Some(line) = self.rails.on(part.side) else {
            return;
        };
        let Some(placing) = &self.placing else { return };
        if !input.holding {
            let ghost = placing.ghost.clone().filter(|_| placing.by.is_some());
            if let Some(placing) = &mut self.placing {
                placing.let_go();
                placing.says = ghost
                    .as_ref()
                    .and_then(|ghost| Some((ghost.why.as_ref()?.says.clone(), false)));
            }
            let is_elsewhere = |to: To| to.hole.is_some() || to.slot != part.slot;
            let fine = ghost.filter(|ghost| ghost.why.is_none() && is_elsewhere(ghost.to));
            if let Some(ghost) = fine {
                self.slide_to(&part, ghost.to);
                self.look(locker, input.width);
            }
            return;
        }
        let Some(own) = line.at(part.slot).map(|at| parts.seen_at(at)) else {
            return;
        };
        let (x, y) = held.from.unwrap_or(own);
        let by = (input.pointer.0 - x, input.pointer.1 - y);
        if placing.by.is_none() && by.0.hypot(by.1) <= PULL {
            return;
        }
        let to = (own.0 + by.0, own.1 + by.1);
        let along = Along::of(&draft.after, gun, &part);
        let to = along.nearest((parts, &self.rails), &placing.good, to);
        let ghost = to.map(|to| {
            let wanted = Wanted {
                locker: &draft.after,
                gun,
                part: part.id,
                side: part.side,
                slot: to.slot,
            };
            Ghost {
                to,
                why: along.why(&draft.after, gun, to),
                lifts_goggles: checks::lifts_goggles(&wanted),
            }
        });
        if let Some(placing) = &mut self.placing {
            (placing.by, placing.ghost, placing.says) = (Some(by), ghost, None);
        }
    }

    /// Have a part in another slot, and the section that it is on in the hole that it comes along to.
    fn slide_to(&mut self, part: &Clamped, to: To) {
        let section = self.carrier(part).zip(to.hole);
        if let Some(design) = &mut self.design {
            design.slots.insert(part.at, to.slot);
            design
                .slots
                .extend(section.map(|(section, hole)| (section.at, hole)));
            self.preset = None;
            self.lost.clear();
        }
    }

    /// The section of rail that a part is on, if it is on one.
    fn carrier(&self, part: &Clamped) -> Option<Clamped> {
        let (_, draft, gun) = self.seen()?;
        let along = Along::of(&draft.after, gun, part);
        along.carrier.map(|carrier| carrier.section)
    }

    /// Everything on the gun goes to the slot that is best for it.
    fn place_all(&mut self, locker: &Locker, width: f32) {
        let Some((_, draft, gun)) = self.seen() else {
            return;
        };
        let slots = all_placed(&draft.after, gun);
        let says = match &slots {
            Some(_) => ("Everything has a good slot", true),
            None => ("It is too full to move anything", false),
        };
        if let (Some(slots), Some(design)) = (slots, &mut self.design) {
            design.slots.extend(slots);
            self.preset = None;
            self.lost.clear();
        }
        if let Some(placing) = &mut self.placing {
            placing.let_go();
            placing.says = Some((says.0.into(), says.1));
        }
        self.look(locker, width);
    }

    /// The part that is moved with the gun that it is on, and where it and its ghost are seen.
    pub(super) fn moved(&self) -> Option<(carried::Wanted, Option<Moved>)> {
        if self.placing.is_none() {
            // What is chosen may be pulled next, and it is ready for that then.
            let (parts, draft, gun) = self.seen()?;
            let at = parts.chosen_place()?;
            let part = self.on_rails().into_iter().find(|part| part.at == at)?;
            return Some(((Shown::of(gun, &draft.after)?, part.place), None));
        }
        let (part, (parts, draft, gun)) = self.moves().zip(self.seen())?;
        let wanted = (Shown::of(gun, &draft.after)?, part.place.clone());
        let placing = self.placing.as_ref()?;
        if placing.ghost.is_none() && placing.by.is_none() {
            return Some((wanted, None));
        }
        let line = self.rails.on(part.side)?;
        let own = line.at(part.slot)?;
        let ghost = placing.ghost.as_ref();
        let slot = ghost.map_or(part.slot, |ghost| ghost.to.slot);
        let held = placing.by.map_or(Vec3::ZERO, |(right, down)| {
            let up = if part.side.rail() == Side::Below {
                LIFTED
            } else {
                -LIFTED
            };
            let by = parts.moved((right, down + up));
            by + (parts.eye() - own - by) * IN_FRONT
        });
        let is_fine = ghost.is_none_or(|ghost| ghost.why.is_none());
        if let Some(by) = self.comes_along(&part) {
            // The section is moved as one, with the part on it where it will be.
            let section = self.carrier(&part)?;
            let moved = Moved {
                part: held + own - line.at(slot)?,
                ghost: by,
                is_fine,
            };
            return Some((with_section(wanted, slot, &section), Some(moved)));
        }
        let moved = Moved {
            part: held,
            ghost: line.at(slot)? - own,
            is_fine,
        };
        Some((wanted, Some(moved)))
    }

    /// What a slot is called, or the hole that the section comes along to.
    fn called(&self, line: &Line, to: To) -> String {
        let holes = Side::ALL
            .into_iter()
            .find(|side| side.is_holes() && side.rail() == line.side);
        let holes = holes.and_then(|side| self.rails.on(side)).zip(to.hole);
        holes.map_or_else(|| line.called(to.slot), |(holes, hole)| holes.called(hole))
    }

    /// How far the section below the part that is moved comes along with it.
    fn comes_along(&self, part: &Clamped) -> Option<Vec3> {
        let to = self.placing.as_ref()?.ghost.as_ref()?.to;
        let section = self.carrier(part).filter(|_| to.hole.is_some())?;
        let holes = self.rails.on(section.side)?;
        Some(holes.at(to.hole?)? - holes.at(section.slot)?)
    }

    /// What may be seen next, and takes longer to be made than a frame: a part that is pulled on past
    /// either end of its section, with that.
    pub(super) fn soon(&self) -> Vec<carried::Wanted> {
        let Some((part, (_, draft, gun))) = self.moves().zip(self.seen()) else {
            return Vec::new();
        };
        let along = Along::of(&draft.after, gun, &part);
        let shown = Shown::of(gun, &draft.after);
        let (Some(Carrier { section, .. }), Some(shown)) = (&along.carrier, shown) else {
            return Vec::new();
        };
        let wanted = (shown, part.place.clone());
        let ends = along.ends().into_iter().flatten();
        ends.map(|slot| with_section(wanted.clone(), slot, section))
            .collect()
    }
}

/// The same with the part in this slot, and for the section that it is on.
fn with_section((shown, place): carried::Wanted, slot: u8, section: &Clamped) -> carried::Wanted {
    let shown = match shown {
        Shown::Model(gun, magazine) => Shown::Model(gun.in_slot(&place, slot), magazine),
        other => other,
    };
    (shown, section.place.clone())
}

/// Without a section in them there is nothing to do at holes.
fn is_of_use(line: &Line, on: &[Clamped]) -> bool {
    !line.side.is_holes() || on.iter().any(|part| part.side == line.side)
}

/// The best slots for everything on the rails of a gun, by the numbers of their places. None if they are
/// so full that nothing gets past anything else.
fn all_placed(locker: &Locker, gun: Id) -> Option<std::collections::BTreeMap<u8, u8>> {
    let best = spots::best(locker, gun);
    let wanted = best.iter().map(|(place, slot)| (place.as_str(), *slot));
    let mut after = locker.clone();
    let all = locker.catalogue.clone();
    after.stash.seat_at(gun, wanted, &all).ok()?;
    plan::design(&after, gun).map(|design| design.slots)
}

#[cfg(test)]
mod tests;
