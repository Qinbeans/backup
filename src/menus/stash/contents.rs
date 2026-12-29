//! What is in a magazine, a tube or a chamber, in words: the round that comes next is the first.

use backup_sim::stash::Layers;

use crate::content::placeholders;

/// No more of them are told one by one.
const ROWS: usize = 4;

/// So many of these come after one another, for the details of what they are in.
pub fn rows(layers: &Layers) -> Vec<(&'static str, String)> {
    let mut rows: Vec<_> = layers
        .iter()
        .rev()
        .take(ROWS)
        .zip(["Next", "Then", "Then", "Then"])
        .map(|((kind, many), when)| (when, format!("{many} {}", placeholders::looks(kind).name)))
        .collect();
    if layers.len() > ROWS {
        let more = layers.iter().rev().skip(ROWS).map(|(_, many)| many);
        let more = match goes_on(layers) {
            true => "the same again".into(),
            false => format!("{} more", more.sum::<u16>()),
        };
        rows.push(("Then", more));
    }
    rows
}

/// Whether it is the same few again and again. The first and the last of them may be cut short.
fn goes_on(layers: &Layers) -> bool {
    let whole = layers.get(1..layers.len().saturating_sub(1));
    let whole = whole.unwrap_or_default();
    (2..ROWS).any(|each| {
        whole.len() > each
            && whole
                .iter()
                .zip(&whole[each..])
                .all(|(one, next)| one == next)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layers(many: &[(usize, u16)]) -> Layers {
        let kinds = ["placeholder:5_56", "placeholder:5_56_tracer"];
        many.iter()
            .map(|(kind, many)| (kinds[*kind].to_owned(), *many))
            .collect()
    }

    #[test]
    fn the_next_one_is_the_first() {
        let few = rows(&layers(&[(0, 5), (1, 2)]));
        assert_eq!(few.len(), 2);
        assert_eq!(few[0].0, "Next");
        assert!(few[0].1.starts_with("2 "));
        assert!(few[1].1.starts_with("5 "));
    }

    #[test]
    fn a_mix_is_not_told_to_the_end() {
        let mix = rows(&layers(&[(0, 2), (1, 1)].repeat(10)));
        assert_eq!(mix.len(), ROWS + 1);
        assert_eq!(mix[ROWS].1, "the same again");
        let other = [(0, 2), (1, 1), (0, 7), (1, 3), (0, 1), (1, 4)];
        assert_eq!(rows(&layers(&other))[ROWS].1, "3 more");
    }
}
