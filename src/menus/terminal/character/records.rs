//! What the player has done.

use backup_sim::character::Record;

use crate::menus::screens::character::STATS as LEFT;
use crate::menus::terminal::layout::TOP;
use crate::menus::terminal::pen::{FAINT, GREEN, Pen};

const PITCH: f32 = 14.0;
/// Where the numbers end.
const END: f32 = 230.0;

pub fn show(pen: &mut Pen, record: &Record) {
    for (i, (what, number)) in (0u8..).zip(lines(record)) {
        let y = TOP + f32::from(i) * PITCH;
        pen.type_out(what, LEFT, y, FAINT);
        pen.write_to(&number, END, y, GREEN);
    }
}

/// What the player has done, by name.
fn lines(record: &Record) -> [(&'static str, String); 6] {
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
        far if far >= 1_000_000.0 => format!("{:.0} km", far / 1000.0),
        far if far >= 1000.0 => format!("{:.1} km", far / 1000.0),
        near => format!("{near:.0} m"),
    };
    let minutes = (seconds / 60.0) as u64;
    [
        ("Got out", format!("{escapes} of {raids}")),
        ("Deaths", deaths.to_string()),
        ("Kills", kills.to_string()),
        ("Walked", distance),
        ("Looted", looted.to_string()),
        ("Time", format!("{} h {:02}", minutes / 60, minutes % 60)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::menus::letters::width;

    #[test]
    fn what_was_done_has_room() {
        let much = Record {
            raids: 1234,
            escapes: 1000,
            deaths: 1234,
            kills: 12_345,
            looted: 12_345,
            metres: 1_234_567.0,
            seconds: 3_900_000.0,
        };
        let some = Record {
            metres: 12_340.0,
            seconds: 3_900.0,
            ..Record::default()
        };
        let said = lines(&some);
        assert_eq!([&said[3].1, &said[5].1], ["12.3 km", "1 h 05"]);
        for (what, number) in lines(&much) {
            let wide = width(what) + 4.0 + width(&number);
            assert!(wide <= END - LEFT, "{what} {number}: {wide}");
        }
    }
}
