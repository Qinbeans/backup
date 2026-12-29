//! The panel with the details of one thing, over everything else.

use backup_sim::stash::Item;
use beam::{Color, Scene};

use super::details::{Details, Other, Tone};
use super::drag::Subject;
use super::layout::Area;
use super::view::{LETTER, Words};
use crate::config::constants::PICTURE_HEIGHT;
use crate::menus::boxes::Boxes;
use crate::menus::fits::{self, Line};
use crate::menus::radar::{Colors, Radar};
use crate::storage::stash::Locker;

const BACK: Color = Color::rgb(14, 19, 16);
const EDGE: Color = Color::rgb(168, 184, 152);
const NAME: Color = Color::rgb(232, 232, 212);
const PLAIN: Color = Color::rgb(168, 184, 152);
const FAINT: Color = Color::rgb(104, 118, 98);
const BETTER: Color = Color::rgb(96, 196, 104);
const WORSE: Color = Color::rgb(232, 96, 72);
/// The shape of what is worn.
const OTHER: Color = Color::rgb(232, 168, 72);
const COLORS: Colors = Colors {
    grid: Color::rgb(46, 58, 49),
    fill: Color::rgb(52, 84, 58),
    edge: Color::rgb(120, 200, 128),
};

const LINE: f32 = 10.0;
const EDGES: f32 = 6.0;
/// Where the numbers are, from the left of the list.
const VALUES: f32 = 68.0;
const LIST: f32 = 140.0;
/// The diagram, with the names of its axes.
const DIAGRAM: (f32, f32) = (114.0, 82.0);
const RADIUS: f32 = 28.0;
/// Under the words at the top of the screen, which are drawn over all boxes.
const TOP: f32 = 46.0;
/// Letters are narrower than the widest of them.
const USUAL_LETTER: f32 = 5.7;

/// What it shows, to work it out only when that changes: also with everything that there is, since
/// that is what something fits or not.
type Key = (Subject, Vec<Item>);

struct Seen {
    key: Key,
    details: Details,
    /// The name and the shape of what it is compared with.
    other: Option<Other>,
}

pub struct Card {
    boxes: Boxes,
    seen: Option<Seen>,
}

impl Card {
    /// Two shapes in the diagram, and the panel with its edge.
    const MOST: usize = 640;

    pub fn new(scene: &Scene) -> Self {
        Self {
            boxes: Boxes::new(scene, Self::MOST),
            seen: None,
        }
    }

    pub fn clear(&mut self) {
        self.boxes.clear();
    }

    /// Show this thing or place, beside where it is.
    pub fn show(
        &mut self,
        locker: &Locker,
        subject: Subject,
        in_raid: bool,
        beside: Area,
        width: f32,
        words: &mut Vec<Words>,
    ) {
        self.clear();
        if let Err(error) = self.look_up(locker, subject, in_raid) {
            tracing::warn!(
                event = crate::logging::events::DETAILS_MISSING,
                error = format!("{error:#}")
            );
        }
        let Some(Seen { details, other, .. }) = &self.seen else {
            return;
        };
        let (area, fits, about) = place(details, other.is_some(), beside, width);
        let grown = Area {
            x: area.x - 1.0,
            y: area.y - 1.0,
            wide: area.wide + 2.0,
            high: area.high + 2.0,
        };
        // Words are over all boxes.
        words.retain(|words| !covers(grown, words));
        self.boxes.fill(grown, EDGE);
        self.boxes.fill(area, BACK);
        let mut write = |text: &str, x: f32, y: f32, color| {
            words.push(Words {
                words: text.into(),
                at: (x, y),
                color,
            });
        };
        let (x, mut y) = (area.x + EDGES, area.y + 4.0);
        write(&details.name, x, y, NAME);
        y += LINE + 3.0;
        let mut list = x;
        if let Some(shape) = &details.shape {
            let middle = (x + DIAGRAM.0 / 2.0 - 4.0, y + DIAGRAM.1 / 2.0);
            let (radius, of) = (RADIUS, shape.axes.len());
            let radar = Radar { middle, radius };
            radar.draw(&mut self.boxes, &shape.shares, COLORS);
            if let Some((name, shares)) = other {
                radar.outline(&mut self.boxes, shares, OTHER);
                write(&format!("- {name}, worn"), x, y + DIAGRAM.1 + 4.0, OTHER);
            }
            for (name, (at, middle)) in shape.axes.iter().zip(radar.names(of, 9.0)) {
                let wide = name.len() as f32 * LETTER;
                // Away from the diagram on both sides, and in the middle above and below it.
                let x = match at - radar.middle.0 {
                    ..-5.0 => at + 6.0 - wide,
                    5.0.. => at - 6.0,
                    _ => at - wide / 2.0,
                };
                write(name, x.round(), middle - 5.0, FAINT);
            }
            list += DIAGRAM.0;
        }
        for number in &details.numbers {
            let color = match number.tone {
                Tone::Plain => PLAIN,
                Tone::Better => BETTER,
                Tone::Worse => WORSE,
            };
            write(number.what, list, y, FAINT);
            write(&number.value, list + VALUES, y, color);
            y += LINE;
        }
        let lines = fits.len() + about.len();
        let mut y = area.y + area.high - 4.0 - lines as f32 * LINE;
        let about = about.into_iter().map(|line| (line, PLAIN));
        let fits = fits.into_iter().map(|(line, tone)| match tone {
            Tone::Plain => (line, NAME),
            Tone::Better => (line, BETTER),
            Tone::Worse => (line, WORSE),
        });
        for (line, color) in fits.chain(about) {
            write(&line, x, y, color);
            y += LINE;
        }
    }

    fn look_up(&mut self, locker: &Locker, subject: Subject, in_raid: bool) -> anyhow::Result<()> {
        let things = locker.stash.things().map(|(_, packed)| packed.item.clone());
        let key = (subject, things.collect());
        if self.seen.as_ref().is_some_and(|seen| seen.key == key) {
            return Ok(());
        }
        self.seen = None;
        let (details, other) = match subject {
            Subject::Thing(id) => {
                let Some(details) = Details::of(locker, id)? else {
                    return Ok(());
                };
                let other = details.beside(locker, Details::rival(locker, id))?;
                (details, other)
            }
            Subject::New(kind) => {
                let Some(details) = Details::of_new(locker, kind)? else {
                    return Ok(());
                };
                (details, None)
            }
            Subject::Place(gun, at) => {
                let Some((name, fits)) = fits::for_place(locker, gun, at, in_raid) else {
                    return Ok(());
                };
                (Details::of_place(name, fits), None)
            }
        };
        self.seen = Some(Seen {
            key,
            details,
            other,
        });
        Ok(())
    }
}

pub fn covers(area: Area, words: &Words) -> bool {
    let ((x, y), wide) = (words.at, words.words.len() as f32 * LETTER);
    x < area.x + area.wide && x + wide > area.x && y < area.y + area.high && y + LINE > area.y
}

/// Lines that belong together, in the colour that they have.
fn broken(fits: &[Line], wide: f32) -> Vec<Line> {
    let each = fits.iter().flat_map(|(words, tone)| {
        let lines = lines(words, wide).into_iter();
        lines.map(|line| (line, *tone))
    });
    each.collect()
}

/// Where the panel goes, and the lines about what it fits and those of its description. It is
/// beside the thing if there is room, and always whole on the screen.
fn place(
    details: &Details,
    compared: bool,
    beside: Area,
    width: f32,
) -> (Area, Vec<Line>, Vec<String>) {
    let diagram = details.shape.is_some();
    let wide = LIST + 2.0 * EDGES + if diagram { DIAGRAM.0 } else { 0.0 };
    let mut about = lines(&details.about, wide - 2.0 * EDGES);
    let fits = broken(&details.fits, wide - 2.0 * EDGES);
    let list = details.numbers.len() as f32 * LINE;
    let shape = match (diagram, compared) {
        (false, _) => 0.0,
        (true, false) => DIAGRAM.1,
        (true, true) => DIAGRAM.1 + 4.0 + LINE,
    };
    let high = |lines: usize| {
        4.0 + LINE + 3.0 + list.max(shape) + 5.0 + (fits.len() + lines) as f32 * LINE + 4.0
    };
    // If there is no room for everything, what it is matters least.
    if high(about.len()) > PICTURE_HEIGHT as f32 - 3.0 - TOP {
        about.clear();
    }
    let high = high(about.len());
    let (right, left) = (beside.x + beside.wide + 4.0, beside.x - wide - 4.0);
    let x = if right + wide + 2.0 <= width {
        right
    } else if left >= 2.0 {
        left
    } else {
        (width - wide - 2.0).max(2.0)
    };
    let lowest = PICTURE_HEIGHT as f32 - high - 3.0;
    let y = beside.y.min(lowest).max(TOP.min(lowest));
    let (x, y) = (x.round(), y.round());
    (Area { x, y, wide, high }, fits, about)
}

/// Words in lines that are at most about so wide.
pub fn lines(words: &str, wide: f32) -> Vec<String> {
    let most = (wide / USUAL_LETTER) as usize;
    let mut lines: Vec<String> = Vec::new();
    for word in words.split_whitespace() {
        match lines.last_mut() {
            Some(line) if line.len() + 1 + word.len() <= most => {
                line.push(' ');
                line.push_str(word);
            }
            _ => lines.push(word.into()),
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::menus::stash::details::tests::one_of_each;

    #[test]
    fn it_is_whole_on_the_narrowest_screen_wherever_the_thing_lies() {
        let locker = one_of_each();
        let tile = |x, y| Area {
            x,
            y,
            wide: 13.0,
            high: 13.0,
        };
        for (id, packed) in locker.stash.things() {
            let details = Details::of(&locker, id).unwrap().unwrap();
            for (beside, width) in [
                (tile(14.0, 48.0), 320.0),
                (tile(170.0, 160.0), 320.0),
                (tile(300.0, 200.0), 427.0),
            ] {
                let (area, _, about) = place(&details, true, beside, width);
                let kind = &packed.item.kind;
                assert!(area.x >= 1.0 && area.x + area.wide < width, "{kind}");
                assert!(area.y >= TOP, "{kind} is {} high", area.high);
                assert!(area.y + area.high < PICTURE_HEIGHT as f32, "{kind}");
                assert!(about.len() <= 4, "{kind}: {about:?}");
            }
        }
    }

    #[test]
    fn lines_are_broken_between_words() {
        assert_eq!(
            lines("one two three", 7.0 * USUAL_LETTER + 1.0),
            ["one two", "three"]
        );
        assert!(lines("", 50.0).is_empty());
    }

    #[test]
    fn words_beside_it_stay() {
        let area = Area {
            x: 50.0,
            y: 50.0,
            wide: 40.0,
            high: 40.0,
        };
        let at = |x, y| covers(area, &Words::plain("Head", (x, y)));
        assert!(at(60.0, 60.0) && at(30.0, 45.0));
        assert!(!at(92.0, 60.0) && !at(10.0, 60.0) && !at(60.0, 95.0));
    }
}
