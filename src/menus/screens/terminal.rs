//! What the booth's old computer shows. Its places are for a picture 320 pixels wide, and
//! move along with the middle of a wider one.

use backup_sim::character::{Character, Record, Stat, Stats};

use super::{Act, Page, Row, Screen};
use crate::content::traders::{self, Trader};

/// Longer lines would run off the glass.
#[cfg(test)]
pub const LONGEST: usize = 32;
/// Rows of things to buy or sell that are on the glass at once.
pub const WINDOW: usize = 5;
/// More traders than this scroll, so that there is room below them.
const TRADERS_AT_ONCE: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Traders,
    Market,
    Character,
}

impl Tab {
    pub const ALL: [Self; 3] = [Self::Traders, Self::Market, Self::Character];

    pub fn name(self) -> &'static str {
        match self {
            Self::Traders => "TRADERS",
            Self::Market => "MARKET",
            Self::Character => "CHARACTER",
        }
    }

    /// The one beside it, if there is one on that side.
    pub fn beside(self, right: bool) -> Option<Self> {
        let at = self as usize;
        let next = if right {
            Some(at + 1)
        } else {
            at.checked_sub(1)
        };
        Self::ALL.get(next?).copied()
    }
}

fn on_the_glass(lines: Vec<String>, rows: Vec<Row>) -> Page {
    Page {
        lines,
        rows,
        body: (62.0, 58.0),
        ..Page::default()
    }
}

pub fn page(tab: Tab) -> Page {
    let back = Row::Choice("Back", Act::Back);
    match tab {
        Tab::Traders => {
            let open = |(i, trader): (usize, &Trader)| {
                Row::Choice(trader.call_sign, Act::Open(Screen::Trader(i)))
            };
            let mut rows: Vec<Row> = traders::all().iter().enumerate().map(open).collect();
            rows.push(back);
            let page = on_the_glass(Vec::new(), rows);
            if page.rows.len() <= TRADERS_AT_ONCE + 1 {
                return page;
            }
            Page {
                window: TRADERS_AT_ONCE,
                // Below the rule, with room to say that there is more above.
                body: (page.body.0, 62.0),
                ..page
            }
        }
        Tab::Market => {
            let lines = [
                "ATDT 0451",
                "NO CARRIER",
                "",
                "Nobody else is on the line yet.",
            ];
            on_the_glass(lines.map(String::from).into(), vec![back])
        }
        Tab::Character => {
            let spend = |stat| Row::Choice(stat_name(stat), Act::Spend(stat));
            let mut rows: Vec<Row> = Stat::ALL.into_iter().map(spend).collect();
            rows.push(Row::Choice("RECORDS", Act::Open(Screen::Records)));
            rows.push(back);
            Page {
                // Beside the diagram.
                reach: 96.0,
                ..on_the_glass(level(&Character::default(), None), rows)
            }
        }
    }
}

/// What the player has done so far. Its lines are those of [`record`].
pub fn records() -> Page {
    let lines = record(&Record::default()).map(|(name, _)| name.into());
    on_the_glass(lines.into(), vec![Row::Choice("Back", Act::Back)])
}

pub fn stat_name(stat: Stat) -> &'static str {
    match stat {
        Stat::Strength => "STRENGTH",
        Stat::Dexterity => "DEXTERITY",
        Stat::Agility => "AGILITY",
        Stat::Stamina => "STAMINA",
        Stat::Intelligence => "INTELLIGENCE",
    }
}

/// The lines above the stats: how far the player has come, and `said` in place of how many points
/// there are.
pub fn level(character: &Character, said: Option<&str>) -> Vec<String> {
    let level = character.level();
    let towards = match character.towards_next() {
        Some((done, all)) => format!("LEVEL {level}   {done}/{all} XP"),
        None => format!("LEVEL {level}   THE LAST"),
    };
    let points = match (said, character.points()) {
        (Some(said), _) => said.into(),
        (None, 0) => "NO POINTS LEFT".into(),
        (None, 1) => "1 POINT TO SPEND".into(),
        (None, points) => format!("{points} POINTS TO SPEND"),
    };
    vec![towards, points]
}

/// What a stat is good for, how much of that there is now, and with one more point.
pub fn effect(character: &Character, stat: Stat) -> [String; 3] {
    let stats = character.stats();
    let (what, measure): (_, fn(_) -> String) = match stat {
        Stat::Strength => ("CARRY WITH EASE", |stats| {
            format!("{} KG", Stats::carries(stats) / 1000)
        }),
        Stat::Dexterity => ("GUN DELAY, KICK", |stats| {
            format!("{}%", Stats::handling(stats))
        }),
        Stat::Agility => ("SPEED", |stats| format!("{}%", Stats::speed(stats, 0))),
        Stat::Stamina => ("SPRINTS FOR", |stats| {
            format!("{} S", Stats::sprints(stats))
        }),
        Stat::Intelligence => ("WORKBENCH", |stats| {
            format!("LEVEL {}", Stats::crafts(stats))
        }),
    };
    let next = stats.with_more(stat).map(measure);
    [
        what.into(),
        format!("NOW  {}", measure(stats)),
        next.map_or("NO MORE TO LEARN".into(), |next| format!("NEXT {next}")),
    ]
}

/// What the player has done, by name.
pub fn record(record: &Record) -> [(&'static str, String); 7] {
    let Record {
        raids,
        escapes,
        deaths,
        kills,
        looted,
        metres,
        seconds,
    } = record;
    let distance = match *metres {
        far if far >= 1000.0 => format!("{:.1} KM", far / 1000.0),
        near => format!("{near:.0} M"),
    };
    let minutes = (seconds / 60.0) as u64;
    [
        ("RAIDS", raids.to_string()),
        ("GOT OUT", escapes.to_string()),
        ("DEATHS", deaths.to_string()),
        ("KILLS", kills.to_string()),
        ("THINGS LOOTED", looted.to_string()),
        ("DISTANCE", distance),
        (
            "TIME IN RAIDS",
            format!("{} H {:02} MIN", minutes / 60, minutes % 60),
        ),
    ]
}

/// One of the traders, by its place in the list. How much money there is goes below the
/// first line.
pub fn trader(index: usize) -> Page {
    let back = Row::Choice("Back", Act::Back);
    let Some(trader) = traders::all().get(index) else {
        return on_the_glass(Vec::new(), vec![back]);
    };
    let mut lines = vec![
        format!("{}: {}", trader.call_sign, trader.deals_in),
        String::new(),
    ];
    let mut rows = Vec::new();
    if !trader.sells.is_empty() {
        rows.push(Row::Choice("Buy", Act::Open(Screen::Buy(index))));
    }
    if !trader.takes.is_empty() {
        rows.push(Row::Choice("Sell", Act::Open(Screen::Sell(index))));
    }
    if rows.is_empty() {
        lines.push("WIP: NOTHING FOR SALE YET".into());
    }
    rows.push(back);
    Page {
        reach: 100.0,
        ..on_the_glass(lines, rows)
    }
}

/// The list of what can be bought or sold. Its rows are given to it when it is open.
pub fn deals() -> Page {
    Page {
        rows: vec![Row::Choice("Back", Act::Back)],
        // Beside the small pictures, and as far as the large one.
        body: (78.0, 91.0),
        reach: 120.0,
        window: WINDOW,
        ..Page::default()
    }
}

/// Whether a line is written in amber.
pub fn warns(line: &str) -> bool {
    let refused = ["NOT ", "NO ROOM", "AGAIN", "NOTHING"];
    line == "NO CARRIER"
        || line.starts_with("WIP")
        || line.ends_with("TO SPEND")
        || refused.iter().any(|start| line.starts_with(start))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tabs_are_beside_each_other() {
        assert_eq!(Tab::Traders.beside(false), None);
        assert_eq!(Tab::Traders.beside(true), Some(Tab::Market));
        assert_eq!(Tab::Character.beside(false), Some(Tab::Market));
        assert_eq!(Tab::Character.beside(true), None);
    }

    #[test]
    fn says_what_a_point_is_good_for() {
        let mut character = Character::default();
        let lines = level(&character, None);
        assert_eq!(lines, ["LEVEL 1   0/100 XP", "NO POINTS LEFT"]);
        character.earn(120);
        assert!(warns(&level(&character, None)[1]));
        let asked = level(&character, Some("AGAIN TO SPEND IT"));
        assert_eq!(asked[1], "AGAIN TO SPEND IT");
        assert!(warns(&asked[1]));
        let effect = |stat| effect(&character, stat);
        assert_eq!(effect(Stat::Strength)[1..], ["NOW  13 KG", "NEXT 15 KG"]);
        assert_eq!(effect(Stat::Dexterity)[1..], ["NOW  100%", "NEXT 96%"]);
        assert_eq!(effect(Stat::Agility)[1..], ["NOW  100%", "NEXT 103%"]);
        assert_eq!(effect(Stat::Stamina)[1..], ["NOW  9 S", "NEXT 10 S"]);
        let done = record(&Record {
            metres: 12_340.0,
            seconds: 3_900.0,
            ..Record::default()
        });
        assert_eq!([&done[5].1, &done[6].1], ["12.3 KM", "1 H 05 MIN"]);
    }

    #[test]
    fn every_line_fits_on_the_glass() {
        let traders = (0..traders::all().len()).map(trader);
        for page in Tab::ALL.map(page).into_iter().chain(traders) {
            for line in page.lines {
                assert!(line.len() <= LONGEST, "{line}");
            }
        }
    }
}
