//! What is told of a hit, in the corner of the picture, and what is said about each gun.

use backup_sim::health::Limb;
use beam::Color;

use super::notes::{GUNS, Left, Note, Notes, Tally};
use crate::content::pack::POINT;
use crate::menus::Boxes;
use crate::menus::stash::Words;
use crate::menus::stash::layout::Area;

pub const BOXES: usize = 1;
/// Where it is, and from one line to the next, in pixels of the small picture. It ends well before
/// the middle of the narrowest one.
const AT: (f32, f32) = (6.0, 6.0);
const WIDE: f32 = 146.0;
const LINE: f32 = 11.0;

const BACK: Color = Color::new(8, 9, 10, 150);
const LIGHT: Color = Color::rgb(226, 222, 206);
const DIM: Color = Color::rgb(140, 140, 132);
const GOOD: Color = Color::rgb(236, 170, 70);

/// Where the columns about the guns begin.
const COLUMNS: [f32; 5] = [24.0, 164.0, 200.0, 236.0, 272.0];
const TOP: f32 = 84.0;

fn limb(limb: Limb) -> &'static str {
    match limb {
        Limb::Head => "Head",
        Limb::Torso => "Torso",
        Limb::LeftArm => "Left arm",
        Limb::RightArm => "Right arm",
        Limb::LeftLeg => "Left leg",
        Limb::RightLeg => "Right leg",
    }
}

/// The points that armour has, as they are told everywhere else.
fn points(holds: u16) -> u16 {
    holds.div_ceil(POINT)
}

/// Whether the armour held, and what is left of it.
fn armour(damage: u32, stopped: u32, broke: bool, left: Left) -> String {
    let Left { is, was } = left;
    if was == 0 {
        return "No armour there".into();
    }
    if broke || is == 0 {
        return if stopped > 0 {
            "The armour is used up now".into()
        } else {
            "The armour was used up".into()
        };
    }
    let how = if damage == 0 { "Held" } else { "Through" };
    format!("{how}: {} of {} left", points(is), points(was))
}

/// To the right or the left, and above or below, in whole centimetres.
fn off([right, up]: [f32; 2]) -> String {
    let [right, up] = [right, up].map(|metres| (metres * 100.0).round() as i32);
    let aside = if right < 0 { "left" } else { "right" };
    let above = if up < 0 { "low" } else { "high" };
    format!("{} cm {aside}, {} cm {above}", right.abs(), up.abs())
}

/// All that is said of the last hit.
fn lines(note: &Note) -> Vec<(String, Color)> {
    match note {
        Note::Board { away, off: from } => {
            vec![(format!("Board  {away:.0} m"), LIGHT), (off(*from), LIGHT)]
        }
        Note::Target {
            name,
            away,
            limb: at,
            damage,
            stopped,
            broke,
            left,
            down,
            ..
        } => {
            let mut lines = vec![
                (format!("{name}  {away:.0} m  {}", limb(*at)), LIGHT),
                (format!("{damage} damage, {stopped} stopped"), LIGHT),
                (armour(*damage, *stopped, *broke, *left), LIGHT),
            ];
            if let Some(down) = down {
                let told = format!("Down: {}/{} hit", down.hits, down.shots);
                lines.push((format!("{told}, {:.2} s", down.seconds()), GOOD));
            }
            lines
        }
    }
}

/// The same of one before it, in a line.
fn line(note: &Note) -> String {
    match note {
        Note::Board { away, off: from } => format!("{away:.0} m  {}", off(*from)),
        Note::Target {
            name,
            limb: at,
            damage,
            down,
            ..
        } => {
            let down = if down.is_some() { ", down" } else { "" };
            format!("{name}  {}  {damage}{down}", limb(*at))
        }
    }
}

/// The last hits.
pub fn show(notes: &Notes, boxes: &mut Boxes) -> Vec<Words> {
    let mut hits = notes.hits();
    let Some(last) = hits.next() else {
        return Vec::new();
    };
    let mut lines = lines(last);
    lines.extend(hits.map(|hit| (line(hit), DIM)));
    let area = Area {
        x: AT.0 - 3.0,
        y: AT.1 - 3.0,
        wide: WIDE,
        high: lines.len() as f32 * LINE + 5.0,
    };
    boxes.fill(area, BACK);
    let rows = (0u8..).zip(lines);
    rows.map(|(row, (words, color))| Words {
        words,
        at: (AT.0, AT.1 + f32::from(row) * LINE),
        color,
    })
    .collect()
}

fn row(gun: &Tally) -> [String; 5] {
    let (shots, seconds) = match gun.on_average() {
        Some((shots, seconds)) => (format!("{shots:.1}"), format!("{seconds:.2} s")),
        None => ("-".into(), "-".into()),
    };
    let hits = format!("{}/{}", gun.hits, gun.shots);
    [gun.gun.clone(), hits, gun.downs.to_string(), shots, seconds]
}

/// What each gun has done, in columns.
pub fn guns(notes: &Notes, boxes: &mut Boxes) -> Vec<Words> {
    let area = Area {
        x: COLUMNS[0] - 6.0,
        y: TOP - 4.0,
        wide: 320.0 - 2.0 * (COLUMNS[0] - 6.0),
        high: (GUNS + 2) as f32 * LINE + 10.0,
    };
    boxes.fill(area, BACK);
    let head = ["", "Hits", "Down", "Shots", "Time"].map(String::from);
    let rows = notes.guns().take(GUNS).map(|gun| (row(gun), LIGHT));
    let all = std::iter::once((head, DIM)).chain(rows);
    let all = (0u8..).zip(all).flat_map(|(line, (row, color))| {
        let y = TOP + f32::from(line) * LINE;
        let cells = row.into_iter().zip(COLUMNS);
        cells.map(move |(words, x)| Words {
            words,
            at: (x, y),
            color,
        })
    });
    let mut all: Vec<_> = all.filter(|words| !words.words.is_empty()).collect();
    let foot = TOP + (GUNS + 1) as f32 * LINE + 4.0;
    let says = match notes.guns().next() {
        Some(_) => "Shots and Time: from the first hit until down",
        None => "Nothing has been fired yet",
    };
    all.push(Words {
        words: says.into(),
        at: (COLUMNS[0], foot),
        color: DIM,
    });
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The letters are at most so wide.
    const LETTER: f32 = 5.6;

    #[test]
    fn a_hit_says_what_became_of_the_armour() {
        let left = |is| Left { is, was: 300 };
        assert_eq!(armour(0, 40, false, left(260)), "Held: 26 of 30 left");
        assert_eq!(armour(20, 20, false, left(255)), "Through: 26 of 30 left");
        assert_eq!(armour(20, 20, true, left(0)), "The armour is used up now");
        assert_eq!(armour(40, 0, false, left(0)), "The armour was used up");
        assert_eq!(armour(40, 0, false, Left::default()), "No armour there");
        assert_eq!(off([-0.04, 0.123]), "4 cm left, 12 cm high");
    }

    #[test]
    fn it_stays_out_of_the_middle_of_the_picture() {
        let note = Note::Target {
            who: 0,
            name: "Bare".into(),
            away: 300.0,
            limb: Limb::RightArm,
            damage: 120,
            stopped: 120,
            broke: false,
            left: Left { is: 550, was: 600 },
            down: Some(super::super::notes::Down {
                hits: 12,
                shots: 14,
                steps: 700,
            }),
        };
        for (words, _) in lines(&note) {
            assert!(words.len() as f32 * LETTER < WIDE - 3.0, "{words}");
        }
        assert!(AT.0 + WIDE < 320.0 / 2.0 - 4.0);
    }
}
