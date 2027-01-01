//! What is drawn over the gun while parts are moved along its rails: the slots, the good spots, what
//! the ghost is about, and the buttons below.

use backup_sim::stash::Side;
use backup_sim::utils::vec3::Vec3;
use beam::Color;

use super::{COMES, begins, buttons};
use crate::config::bindings::Bindings;
use crate::content::placeholders::looks;
use crate::menus::boxes::{Area, Fill};
use crate::menus::gunbench::Gunbench;
use crate::menus::gunbench::view::{BETTER, CHOSEN, LIT, WORSE};
use crate::menus::stash::inspect::{BACK, FAINT, NAME, PLAIN};
use crate::menus::stash::panel::{Sketch, small};

/// The slots that are free, and the good spots that are not chosen.
const FREE: Color = Color::rgb(70, 136, 78);
/// From a rail to its slots, to its good spots and to the words about them, in pixels.
const SLOTS: f32 = 1.0;
const SPOTS: f32 = 5.0;
const WORDS: f32 = 13.0;
/// Around words in a box.
const INSET: f32 = 3.0;
const HIGH: f32 = 9.0;
const HOW: &str = "Drag it along the rail";
const ARROWS: &str = "Arrows move it too";
/// The same for a section of rail, and for what is on one.
const HOLES: &str = "Drag it from hole to hole";
const ITSELF: &str = "Its rail comes along too";
const BACK_AGAIN: &str = "Let go: it goes back";
const THERE: &str = "Let go: it goes there";
const PAST: &str = "Same arrow: on past it";
const TOO_CLOSE: &str = "Too close for goggles";
const ROOMY: &str = "Goggles fit behind it";
const CLICK: &str = "Done, then click a +";
/// Each of these has one line, below what it is about.
#[cfg(test)]
pub const HOW_TO: [&str; 10] = [
    HOW, ARROWS, HOLES, ITSELF, BACK_AGAIN, THERE, PAST, TOO_CLOSE, ROOMY, CLICK,
];
/// How large holes are marked, in pixels.
const HOLE: f32 = 4.0;

/// Words in boxes that never lie over each other.
struct Tags<'a> {
    room: Area,
    there: Vec<Area>,
    on: &'a mut Sketch,
}

impl Tags<'_> {
    /// Around this point, unless something is there already.
    fn put(&mut self, (x, y): (f32, f32), words: &str, ink: Color, edge: Option<Color>) {
        let wide = small::width(words) + 2.0 * INSET;
        let room = self.room;
        let end = room.x + room.wide - wide - 1.0;
        let area = Area {
            x: (x - wide / 2.0)
                .clamp(room.x + 1.0, end.max(room.x + 1.0))
                .round(),
            y: y.clamp(room.y + 2.0, room.y + room.high - HIGH - 2.0)
                .round(),
            wide,
            high: HIGH,
        };
        if self.there.iter().any(|other| other.meets(area)) {
            return;
        }
        let grown = Area {
            x: area.x - 1.0,
            y: area.y - 1.0,
            wide: area.wide + 2.0,
            high: area.high + 2.0,
        };
        self.there.push(grown);
        if let Some(edge) = edge {
            self.on.fill(grown, edge);
        }
        self.on.fill(area, BACK);
        small::write(self.on, (area.x + INSET, area.y + 2.0), words, ink);
    }
}

/// A button with words in its middle. The key for it is only said where there is room.
fn button(
    on: &mut Sketch,
    area: Area,
    (words, keys): (&str, &Bindings),
    (is_first, is_on_it): (bool, bool),
) {
    let (back, ink) = match (is_first, is_on_it) {
        (true, false) => (CHOSEN, BACK),
        (true, true) => (NAME, BACK),
        (false, true) => (CHOSEN, BACK),
        (false, false) => (BACK, CHOSEN),
    };
    on.fill(area, CHOSEN);
    let inside = Area {
        x: area.x + 1.0,
        y: area.y + 1.0,
        wide: area.wide - 2.0,
        high: area.high - 2.0,
    };
    on.fill(inside, back);
    let whole = keys.fill(words);
    let alone = words.rsplit("]  ").next().unwrap_or(words);
    let has_room = small::width(&whole) <= inside.wide - 2.0;
    let words = if has_room { whole.as_str() } else { alone };
    let x = area.x + (area.wide - small::width(words)) / 2.0;
    small::write(on, (x.round(), area.y + 3.0), words, ink);
}

/// The button while one has zoomed in on a rail, or how to get there while one points at a rail.
pub fn offer(bench: &Gunbench, keys: &Bindings, pointer: (f32, f32), on: &mut Sketch) {
    let Some(parts) = &bench.parts else { return };
    let (area, room) = (begins(parts), parts.room());
    // The first of these that there is room for, as far as to here.
    let says = |on: &mut Sketch, end: f32, all: &[&str]| {
        let room_for = end - room.x - 3.0 * INSET;
        let mut fitting = all.iter().filter(|words| small::width(words) <= room_for);
        let words = fitting.next().or(all.last()).copied().unwrap_or_default();
        let mut tags = Tags {
            room,
            there: Vec::new(),
            on,
        };
        let x = room.x + INSET + small::width(words) / 2.0;
        tags.put((x, area.y + 1.0), words, PLAIN, None);
    };
    if let Some(line) = bench.offers() {
        match line.side.is_holes() {
            true => says(
                on,
                area.x,
                &["Drag the rail to other holes", "Move a rail", "Holes"],
            ),
            false => says(on, area.x, &[line.name()]),
        }
        let is_on_it = area.holds(pointer);
        button(
            on,
            area,
            ("[Search]  Smart placement", keys),
            (false, is_on_it),
        );
    } else if bench.waits_for_a_section() {
        let end = room.x + room.wide;
        let short = "Then drag it to any hole";
        says(on, end, &["Choose a rail, then drag it to any hole", short]);
    } else if let Some(line) = bench.points_at(pointer) {
        let words = format!("{}: click to slide parts", line.name());
        says(on, room.x + room.wide, &[&words]);
    }
}

pub fn draw(bench: &Gunbench, keys: &Bindings, pointer: (f32, f32), on: &mut Sketch) {
    let (Some(placing), Some((parts, draft, gun))) = (&bench.placing, bench.seen()) else {
        return;
    };
    let part = bench.moves();
    if let Some(line) = bench.rails.on(placing.side) {
        let (stash, all) = (&draft.after.stash, &draft.after.catalogue);
        let taken = stash.taken(gun, line.side, part.as_ref().map(|part| part.id), all);
        // Away from the gun on the screen. What is at a side is seen from the front, and has all above.
        let up = match line.side.rail() {
            Side::Below => 1.0,
            _ => -1.0,
        };
        let room = parts.room();
        // Where a slot is seen, so far beside the rail, which may come along.
        let by = part.as_ref().and_then(|part| bench.comes_along(part));
        let by = by.unwrap_or(Vec3::ZERO);
        let seen = |slot: u8, off: f32| {
            let (x, y) = parts.seen_at(line.at(slot)? + by);
            Some((x, y + up * off))
        };
        let fill = |on: &mut Sketch, (x, y): (f32, f32), wide: f32, high: f32, ink| {
            let (left, right) = (x.max(room.x), (x + wide).min(room.x + room.wide));
            let (top, foot) = (y.max(room.y), (y + high).min(room.y + room.high));
            if right > left && foot > top {
                let area = Area {
                    x: left,
                    y: top,
                    wide: right - left,
                    high: foot - top,
                };
                on.fill(area, ink);
            }
        };
        let ghost = placing.ghost.as_ref();
        let is_bad = ghost.is_some_and(|ghost| ghost.why.is_some());
        let covered = part.as_ref().map(|part| {
            let slot = ghost.map_or(part.slot, |ghost| ghost.to.slot);
            part.reach.covered(slot)
        });
        for slot in line.slots.each() {
            let is_hole = line.side.is_holes();
            let Some((x, y)) = seen(slot, if is_hole { 0.0 } else { SLOTS }) else {
                continue;
            };
            let is_under = covered.is_some_and(|all| all.hold(one(slot)));
            let ink = match is_under {
                true if is_bad => WORSE,
                true => BETTER,
                false if taken.hold(one(slot)) => FAINT,
                false => FREE,
            };
            if is_hole {
                // On the hole itself, with a dark edge, as it is seen on a handguard of any colour.
                let at = (x - HOLE / 2.0).round();
                let top = (y - HOLE / 2.0).round();
                let wide = HOLE + 2.0;
                fill(on, (at - 1.0, top - 1.0), wide, wide, BACK);
                fill(on, (at, top), HOLE, HOLE, ink);
                continue;
            }
            fill(on, (x.round(), y.round() - 1.0), 1.0, 3.0, ink);
        }
        let mut tags = Tags {
            room,
            there: Vec::new(),
            on,
        };
        if let Some(ghost) = ghost {
            let (words, ink) = match &ghost.why {
                Some(why) => (why.short.to_owned(), WORSE),
                None => (bench.called(line, ghost.to), BETTER),
            };
            let at = covered.and_then(|all| seen(all.last()?, WORDS + 14.0));
            if let Some((x, y)) = at.or_else(|| seen(ghost.to.slot, WORDS + 14.0)) {
                let x = x + small::width(&words) / 2.0 + INSET + 4.0;
                tags.put((x, y), &words, ink, Some(ink));
            }
        }
        // Those are for as long as the rail stays where it is.
        let stays = ghost.is_none_or(|ghost| ghost.to.hole.is_none());
        if let Some(part) = part.as_ref().filter(|_| stays) {
            for good in &placing.good {
                let now = ghost.map_or(part.slot, |ghost| ghost.to.slot);
                let is_it = good.slot == now;
                let covered = part.reach.covered(good.slot);
                let ends = covered.first().zip(covered.last());
                let ends = ends.and_then(|(a, b)| Some((seen(a, SPOTS)?, seen(b, SPOTS)?)));
                let Some(((a, y), (b, _))) = ends else {
                    continue;
                };
                let ink = if is_it { BETTER } else { FREE };
                fill(
                    tags.on,
                    (a.min(b).round(), y.round()),
                    (a - b).abs(),
                    2.0,
                    ink,
                );
                if let Some((x, y)) = seen(good.slot, WORDS) {
                    let y = if up > 0.0 { y - HIGH + 4.0 } else { y };
                    let ink = if is_it { BETTER } else { PLAIN };
                    tags.put((x, y), good.name, ink, None);
                }
            }
        }
        if placing.is_dragging() && !line.side.is_holes() {
            let first = line.slots.first().unwrap_or(0);
            for slot in line
                .slots
                .each()
                .filter(|slot| (slot - first + 1) % 10 == 0)
            {
                if let Some(at) = seen(slot, WORDS) {
                    tags.put(at, &line.called(slot), FREE, None);
                }
            }
        }
    }

    let foot = parts.foot();
    on.fill(Area { high: 1.0, ..foot }, LIT);
    let wide = foot.wide - 2.0 * INSET;
    let mut y = foot.y + 4.0;
    for (words, ink) in told(bench) {
        for line in small::lines(&words, wide) {
            if y + small::LINE > buttons(parts)[0].y {
                break;
            }
            small::write(on, (foot.x + INSET + 1.0, y), &line, ink);
            y += small::LINE;
        }
    }
    let [all, done] = buttons(parts);
    let is_on = |area: Area| area.holds(pointer);
    button(
        on,
        all,
        ("[Search]  Place all for me", keys),
        (false, is_on(all)),
    );
    button(on, done, ("Done", keys), (true, is_on(done)));
}

fn one(slot: u8) -> backup_sim::stash::Slots {
    backup_sim::stash::Slots::row(slot, 1)
}

/// The two lines below the gun: what it is about, and what one can do. The first may need both.
pub fn told(bench: &Gunbench) -> Vec<(String, Color)> {
    let Some(placing) = &bench.placing else {
        return Vec::new();
    };
    let Some(line) = bench.rails.on(placing.side) else {
        return vec![("There is no rail".into(), FAINT)];
    };
    let Some(part) = bench.moves() else {
        let rail = line.name().to_lowercase();
        let words = match line.side.is_holes() {
            true => format!("No rail is in the {rail} yet"),
            false => format!("Nothing is on the {rail} yet"),
        };
        return vec![(words, NAME), (CLICK.into(), FAINT)];
    };
    let name = looks(&part.kind).name;
    match &placing.ghost {
        Some(ghost) => match &ghost.why {
            Some(why) if placing.is_dragging() => {
                vec![(why.says.clone(), WORSE), (BACK_AGAIN.into(), FAINT)]
            }
            Some(why) => vec![(why.says.clone(), WORSE), (PAST.into(), FAINT)],
            None => {
                let good = placing.good.iter();
                let good =
                    { good }.find(|good| good.slot == ghost.to.slot && ghost.to.hole.is_none());
                let good = good.map_or(String::new(), |good| format!(", {}", good.name));
                let words = match ghost.to.hole {
                    Some(_) => COMES.to_owned(),
                    None => format!("{}{good}", line.called(ghost.to.slot)),
                };
                let (then, tone) = match ghost.lifts_goggles {
                    Some(true) => (TOO_CLOSE, WORSE),
                    Some(false) => (ROOMY, BETTER),
                    None => (THERE, FAINT),
                };
                vec![(words, BETTER), (then.into(), tone)]
            }
        },
        None if placing.is_dragging() => vec![
            (
                match line.side.is_holes() {
                    true => "It is too far from the holes".into(),
                    false => "It is too far from the rail".into(),
                },
                WORSE,
            ),
            (BACK_AGAIN.into(), FAINT),
        ],
        None => {
            let first = match &placing.says {
                Some((says, true)) => (says.clone(), BETTER),
                Some((says, false)) => (says.clone(), WORSE),
                None => (format!("{name}: {}", line.called(part.slot)), NAME),
            };
            // Whoever uses the mouse has done it already.
            let has_section = || {
                let on = bench.on_rails();
                let mut sections = on.iter().filter(|one| one.side.is_holes());
                sections.any(|one| one.side.rail() == part.side)
            };
            let how = match (part.side.is_holes(), placing.says.is_some()) {
                (true, true) => HOLES,
                (true, false) => ARROWS,
                (false, true) => HOW,
                (false, false) if has_section() => ITSELF,
                (false, false) => ARROWS,
            };
            vec![first, (how.into(), FAINT)]
        }
    }
}
