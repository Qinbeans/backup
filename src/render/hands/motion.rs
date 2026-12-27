//! Which moment of which clip a gun shows, worked out from the rules: they own the timing,
//! and clips are stretched to fit. They are held at about 12 poses a second, like everything
//! that is animated.

use anyhow::Result;
use backup_sim::STEP;
use backup_sim::player::{Hands, Magazine, Stage};

use crate::content::models::{Piece, Placed, Shape};

/// Steps of the rules for which a pose is held.
const HELD: u16 = 5;

const MAGAZINE_OUT: &str = "magazine_out";
const MAGAZINE_IN: &str = "magazine_in";
const SLIDE_FORWARD: &str = "slide_forward";

/// What moves on a gun at a moment.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Motion {
    /// The slide is locked back.
    open: bool,
    clip: Option<Moment>,
    /// The one that can be seen, if there is any.
    pub magazine: Option<Magazine>,
}

/// A moment in a clip.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Moment {
    clip: &'static str,
    when: When,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum When {
    /// The clip runs at its own pace.
    Seconds(f32),
    /// Part of the way from one marker to another, or from the start or to the end.
    Between(Option<&'static str>, Option<&'static str>, f32),
}

impl Motion {
    /// `fired` is the number of steps since the last shot from this gun, and whether that
    /// left the slide back.
    pub fn of(hands: &Hands, fired: Option<(u64, bool)>) -> Self {
        let open = hands.loaded(hands.out()).is_some_and(|l| !l.chambered);
        Self {
            open,
            clip: doing(hands, open).or_else(|| firing(fired?)),
            magazine: hands.magazine(),
        }
    }

    /// Where the pieces of a gun are.
    pub fn place(&self, gun: &Shape) -> Vec<Placed> {
        // Clips are checked when a gun is loaded, and others have none.
        let now = self.clip.and_then(|moment| {
            let clip = gun.clip(moment.clip).ok()?;
            Some((clip, seconds(gun, moment).ok()?))
        });
        let fired = gun.clip("fire_last").ok().filter(|_| self.open);
        gun.placed(|piece: &Piece| {
            let moved = now.and_then(|(clip, at)| clip.moved(&piece.name, at));
            let open = || fired.and_then(|clip| clip.moved(&piece.name, clip.seconds()));
            moved.or_else(open).unwrap_or(Placed::AT_REST)
        })
    }
}

/// The clip runs from its start, at its own pace. It is so short that it would hardly be
/// seen otherwise, so it is always a pose ahead: the slide is back at once.
fn firing((steps, last): (u64, bool)) -> Option<Moment> {
    let pose = steps / u64::from(HELD) + 1;
    (pose <= 2).then(|| Moment {
        clip: if last { "fire_last" } else { "fire" },
        when: When::Seconds((pose * u64::from(HELD)) as f32 * STEP),
    })
}

fn doing(hands: &Hands, open: bool) -> Option<Moment> {
    let doing = hands.doing()?;
    let part = f32::from(doing.done / HELD * HELD) / f32::from(doing.takes);
    let reload = if open { "reload_empty" } else { "reload" };
    let (clip, from, to) = match doing.stage {
        Stage::MagazineOut => (reload, None, Some(MAGAZINE_OUT)),
        Stage::MagazineIn => (reload, Some(MAGAZINE_OUT), Some(MAGAZINE_IN)),
        Stage::SlideForward => ("reload_empty", Some(MAGAZINE_IN), Some(SLIDE_FORWARD)),
        Stage::Check => ("check_magazine", None, None),
    };
    let when = When::Between(from, to, part);
    Some(Moment { clip, when })
}

fn seconds(gun: &Shape, Moment { clip, when }: Moment) -> Result<f32> {
    let clip = gun.clip(clip)?;
    Ok(match when {
        When::Seconds(seconds) => seconds.min(clip.seconds()),
        When::Between(from, to, part) => {
            let from = from.map_or(Ok(0.0), |name| clip.marker(name))?;
            let to = to.map_or(Ok(clip.seconds()), |name| clip.marker(name))?;
            from + (to - from) * part
        }
    })
}

/// Whether a gun that can be fired has every clip and marker it takes.
pub fn check(gun: &Shape) -> Result<()> {
    for (clip, markers) in [
        ("fire", &[][..]),
        ("fire_last", &[]),
        ("check_magazine", &[]),
        ("reload", &[MAGAZINE_OUT, MAGAZINE_IN]),
        ("reload_empty", &[MAGAZINE_OUT, MAGAZINE_IN, SLIDE_FORWARD]),
    ] {
        let clip = gun.clip(clip)?;
        markers
            .iter()
            .try_for_each(|name| clip.marker(name).map(drop))?;
    }
    Ok(())
}

/// What a piece is, for whether it can be seen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Belongs {
    ToGun,
    ToMagazine,
    /// The round on top of it.
    Round,
    /// Rounds that show through its holes, from 1, the lowest, to [`FILLS`].
    Fill(u8),
}

const FILLS: u8 = 5;

impl Belongs {
    pub fn of(piece: &Piece) -> Self {
        let fill = piece.name.strip_prefix("fill_");
        match (piece.name.as_str(), fill.and_then(|n| n.parse().ok())) {
            (_, Some(number)) => Self::Fill(number),
            ("round", _) => Self::Round,
            ("magazine", _) => Self::ToMagazine,
            _ => Self::ToGun,
        }
    }

    pub fn is_seen(self, magazine: Option<Magazine>) -> bool {
        match (self, magazine) {
            (Self::ToGun, _) => true,
            (_, None) => false,
            (Self::ToMagazine, _) => true,
            (Self::Round, Some(magazine)) => magazine.rounds > 0,
            // They are pushed up, so the lowest are missing first.
            (Self::Fill(number), Some(magazine)) => {
                let below = u16::from(magazine.rounds.saturating_sub(1)) * u16::from(FILLS);
                let shown = below.div_ceil(u16::from(magazine.holds).max(2) - 1);
                u16::from(number) + shown > u16::from(FILLS)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_magazine_shows_roughly_what_is_in_it() {
        let shown = |rounds| {
            let magazine = Some(Magazine {
                kind: 0,
                holds: 15,
                rounds,
            });
            let fills = (1..=FILLS).filter(|&n| Belongs::Fill(n).is_seen(magazine));
            (Belongs::Round.is_seen(magazine), fills.collect::<Vec<_>>())
        };
        assert_eq!(shown(0), (false, vec![]));
        assert_eq!(shown(1), (true, vec![]));
        assert_eq!(shown(2), (true, vec![5]));
        assert_eq!(shown(8), (true, vec![3, 4, 5]));
        assert_eq!(shown(15), (true, vec![1, 2, 3, 4, 5]));
        assert!(!Belongs::ToMagazine.is_seen(None) && Belongs::ToGun.is_seen(None));
    }

    /// The slide of the G9 is this far back, in voxels.
    fn slide(motion: Motion) -> f32 {
        let g9 = Shape::load("weapons/g9").unwrap();
        check(&g9).unwrap();
        let number = g9.piece_with("sight").unwrap();
        motion.place(&g9)[number].by.z
    }

    #[test]
    fn the_slide_is_back_right_after_a_shot() {
        let after = |steps, last| {
            slide(Motion {
                open: last,
                clip: firing((steps, last)),
                magazine: None,
            })
        };
        let near = |a: f32, b: f32| assert!((a - b).abs() < 0.01, "{a} {b}");
        for (steps, back) in [(0, 16.0), (4, 16.0), (5, 0.0), (60, 0.0)] {
            near(after(steps, false), back);
            near(after(steps, true), 16.0);
        }
    }

    #[test]
    fn an_empty_gun_stays_open_until_the_slide_is_let_go() {
        let at = |to, part| {
            slide(Motion {
                open: true,
                clip: Some(Moment {
                    clip: "reload_empty",
                    when: When::Between(None, Some(to), part),
                }),
                magazine: None,
            })
        };
        assert_eq!((at(MAGAZINE_OUT, 1.0), at(MAGAZINE_IN, 1.0)), (16.0, 16.0));
        assert_eq!(at(SLIDE_FORWARD, 1.0), 0.0);
    }
}
