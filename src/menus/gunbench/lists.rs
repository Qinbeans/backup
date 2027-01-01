//! What is bought, what the player has that goes on, and what comes off. Every name is there as a
//! whole: a long one takes two lines, and a list with too many lines is moved with the wheel.

use super::plan::Plan;
use super::{Gunbench, LEFT};
use crate::content::traders::MONEY;
use crate::menus::boxes::Area;
use crate::menus::stash::panel::small;

/// Of the bar beside a list that is longer than its room.
pub const BAR: f32 = 4.0;
/// From the edge of a list to its words, and between a name and its price.
const INSET: f32 = 4.0;
const GAP: f32 = 3.0;
/// So much nearer it is to the line over it than what else may be there.
const ABOVE: f32 = 5.0;
/// Where a name goes on in another line.
const HANGS: &str = "  ";
/// For guns that have holes.
const ANY_HOLE: &str = "Drag a rail to any of its holes";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    /// Over a list.
    Head,
    Bought,
    /// The player has it.
    Used,
    Off,
    Problem,
    Hint,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub words: String,
    /// What stands at its right end.
    pub end: String,
    pub tone: Tone,
}

/// The lines of a list, and how many of them are above what is seen.
#[derive(Clone, Debug, PartialEq)]
pub struct List {
    pub area: Area,
    pub lines: Vec<Line>,
    pub top: usize,
}

impl List {
    /// So many lines are seen at once.
    pub fn seen(&self) -> usize {
        (self.area.high / small::LINE) as usize
    }

    /// How far it can be moved.
    pub fn last(&self) -> usize {
        self.lines.len().saturating_sub(self.seen())
    }

    /// The groove beside it and what moves in that, if there is more than is seen.
    pub fn bar(&self) -> Option<[Area; 2]> {
        let last = Some(self.last()).filter(|last| *last > 0)?;
        let area = self.area;
        let groove = Area {
            x: area.x + area.wide - BAR,
            wide: BAR,
            ..area
        };
        let high = groove.high * self.seen() as f32 / self.lines.len() as f32;
        let high = high.round().max(5.0);
        let down = (groove.high - high) * self.top as f32 / last as f32;
        let knob = Area {
            y: groove.y + down.round(),
            high,
            ..groove
        };
        Some([groove, knob])
    }
}

/// Something that is told, however many lines it takes.
type Told = (String, String, Tone);

/// The lines for that in an area so wide.
fn lines(told: &[Told], wide: f32) -> Vec<Line> {
    let mut all = Vec::new();
    for (words, end, tone) in told {
        let room = wide - 2.0 * INSET;
        let beside = match end.is_empty() {
            true => 0.0,
            false => small::width(end) + GAP,
        };
        let hangs = small::width(HANGS) + 1.0;
        let parts = small::lines(words, room - beside - hangs);
        // One line has all of the room.
        let parts = match small::width(words) <= room - beside {
            true => vec![words.clone()],
            false => parts,
        };
        for (i, part) in parts.into_iter().enumerate() {
            let is_first = i == 0;
            all.push(Line {
                words: match is_first {
                    true => part,
                    false => format!("{HANGS}{part}"),
                },
                end: if is_first { end.clone() } else { String::new() },
                tone: *tone,
            });
        }
    }
    all
}

fn head(words: &str) -> Told {
    (words.into(), String::new(), Tone::Head)
}

fn bought(plan: &Plan) -> Vec<Told> {
    let lines = plan.lines.iter();
    let lines = lines.filter_map(|line| {
        let price = format!("{} {MONEY}", line.price?);
        Some((line.name.clone(), price, Tone::Bought))
    });
    let mut told: Vec<Told> = lines.collect();
    if !told.is_empty() {
        told.insert(0, head("To buy"));
    }
    told
}

/// What the player had goes on, and what comes off goes to the stash.
fn yours(plan: &Plan) -> Vec<Told> {
    let used = plan.lines.iter().filter(|line| line.price.is_none());
    let used = used.map(|line| (format!("+ {}", line.name), String::new(), Tone::Used));
    let off = plan.off.iter();
    let off = off.map(|off| (format!("- {off}"), String::new(), Tone::Off));
    let slid = plan.slid.iter();
    let slid = slid.map(|name| (name.clone(), String::new(), Tone::Used));
    let mut told = Vec::new();
    for (name, list) in [
        ("Yours", used.collect::<Vec<Told>>()),
        ("To another slot", slid.collect()),
        ("To the stash", off.collect()),
    ] {
        if !list.is_empty() {
            told.push(head(name));
            told.extend(list);
        }
    }
    told
}

/// As one list if there is room for it, or else as two beside each other, or else as one that is
/// moved.
fn laid_out(told: &[Told], area: Area) -> Vec<List> {
    let list = |area: Area, lines: Vec<Line>| List {
        area,
        lines,
        top: 0,
    };
    let one = list(area, lines(told, area.wide));
    if one.last() == 0 {
        return vec![one];
    }
    let half = |right: f32| Area {
        x: area.x + right * (area.wide / 2.0).floor(),
        wide: (area.wide / 2.0).floor(),
        ..area
    };
    // The first gets as much as there is room for, but no name of a list without anything below.
    let split = (1..told.len()).rev().find(|many| {
        let left = list(half(0.0), lines(&told[..*many], half(0.0).wide));
        left.last() == 0 && told[many - 1].2 != Tone::Head
    });
    if let Some(split) = split {
        let (left, right) = told.split_at(split);
        let both = [(0.0, left), (1.0, right)];
        let both = both.map(|(at, told)| list(half(at), lines(told, half(at).wide)));
        if both[1].last() == 0 {
            return both.into();
        }
    }
    vec![list(area, lines(told, area.wide - BAR - 1.0))]
}

impl Gunbench {
    /// Where what is used and what comes off is told, if there is room for it on the left of the gun:
    /// where the changes of a part are told otherwise.
    pub(super) fn beside(&self) -> Option<Area> {
        let parts = self.parts.as_ref()?;
        let x = LEFT.x + LEFT.wide + 3.0;
        let is_free = parts.is_wide() && parts.left().is_none() && parts.free().is_some();
        is_free.then(|| Area {
            x,
            wide: parts.middle().x - x - 2.0,
            ..LEFT
        })
    }

    /// Everything that is told now of what it takes.
    pub(super) fn lists(&self) -> Vec<List> {
        let Some(plan) = &self.plan else {
            return Vec::new();
        };
        let below = match &self.parts {
            // Nothing is told there but this.
            Some(parts) => parts.free().map(|free| Area {
                y: free.y - ABOVE,
                high: free.high + ABOVE,
                ..free
            }),
            None => Some(Area {
                x: LEFT.x + LEFT.wide + 6.0,
                wide: 180.0,
                ..LEFT
            }),
        };
        let Some(below) = below else {
            return Vec::new();
        };
        let problems = plan.problems.iter();
        let problem = |why: &String| (why.clone(), String::new(), Tone::Problem);
        let mut told: Vec<Told> = problems.map(problem).collect();
        told.extend(bought(plan));
        let yours = yours(plan);
        let mut lists = Vec::new();
        match self.beside().filter(|_| !yours.is_empty()) {
            Some(area) => {
                let area = Area {
                    y: area.y + 2.0,
                    high: area.high - 3.0,
                    ..area
                };
                let wide = match small_enough(&yours, area) {
                    true => area.wide,
                    false => area.wide - BAR - 1.0,
                };
                lists.push(List {
                    area,
                    lines: lines(&yours, wide),
                    top: 0,
                });
            }
            None => told.extend(yours),
        }
        if plan.is_done() {
            let has_holes = self.rails.0.iter().any(|line| line.side.is_holes());
            let hints = [
                "Trying costs nothing",
                "Arrows and Enter work too",
                "Click a rail: smart placement",
            ];
            let more = has_holes.then_some(ANY_HOLE);
            for hint in hints.into_iter().chain(more) {
                told.push((hint.into(), String::new(), Tone::Hint));
            }
        }
        if !told.is_empty() {
            lists.extend(laid_out(&told, below));
        }
        // Only the longest is ever moved.
        if let Some(long) = lists.iter_mut().max_by_key(|list| list.last()) {
            long.top = self.scrolled.min(long.last());
        }
        lists
    }
}

fn small_enough(told: &[Told], area: Area) -> bool {
    lines(told, area.wide).len() <= (area.high / small::LINE) as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLACE: Area = Area {
        x: 100.0,
        y: 150.0,
        wide: 124.0,
        high: 60.0,
    };

    fn told(many: usize) -> Vec<Told> {
        let part = |i| {
            let name = format!("Rather long name of part {i}");
            (name, "1250 CR".into(), Tone::Bought)
        };
        [head("To buy")]
            .into_iter()
            .chain((0..many).map(part))
            .collect()
    }

    /// Every word is there, in a line that is no wider than its room.
    #[test]
    fn no_name_is_cut() {
        for many in [1, 3, 5, 20] {
            let told = told(many);
            let lists = laid_out(&told, PLACE);
            let mut words = Vec::new();
            for list in &lists {
                let bar = list.bar().map_or(0.0, |_| BAR + 1.0);
                let room = list.area.wide - bar - 2.0 * INSET;
                for line in &list.lines {
                    let end = small::width(&line.end);
                    assert!(small::width(&line.words) + end <= room, "{line:?}");
                    words.extend(line.words.split_whitespace().map(str::to_owned));
                }
            }
            let all = told.iter().flat_map(|(name, ..)| name.split_whitespace());
            assert_eq!(words, all.collect::<Vec<_>>(), "{many}");
        }
    }

    #[test]
    fn only_a_long_one_is_moved() {
        assert!(
            laid_out(&told(2), PLACE)
                .iter()
                .all(|list| list.bar().is_none())
        );
        let long = laid_out(&told(20), PLACE);
        assert_eq!(long.len(), 1);
        let mut long = long[0].clone();
        assert!(long.last() > 0);
        long.top = long.last();
        let [groove, knob] = long.bar().unwrap();
        assert_eq!(knob.y + knob.high, groove.y + groove.high);
    }
}
