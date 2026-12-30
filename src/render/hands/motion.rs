//! Which moment of which clip a gun shows, worked out from the rules: they own the timing,
//! and clips are stretched to fit.

use anyhow::Result;
use backup_sim::STEP;
use backup_sim::player::{Hands, Loaded, Magazine, Mode, Stage};

use super::carry::eased;
use crate::content::models::{Clip, Piece, Placed, Shape};

/// Steps of the rules for which the poses of a shot are held: about 12 in a second.
const HELD: u16 = 5;

const MAGAZINE_OUT: &str = "magazine_out";
const MAGAZINE_IN: &str = "magazine_in";
const SLIDE_FORWARD: &str = "slide_forward";
/// The clip and the piece of a pump that is worked by hand. A gun without them has none.
const PUMP: &str = "pump";
/// The clip of a bolt that is worked by hand after each shot, and its marker where that is back.
const WORK_BOLT: &str = "work_bolt";
const BACK: &str = "back";
/// The part of the time until then after which such a bolt shows what is in the chamber.
const PEEKS_IN: f32 = 0.8;

/// Voxels that a magazine goes further down than in its clip, and the seconds of the clip
/// before and after that. It has to be out of sight where one takes the place of another,
/// also when the gun is up at the eye.
const SINKS: f32 = 72.0;
const SINKS_FOR: f32 = 0.3;

/// Parts of looking into a chamber: when the hand begins to pull, when it holds, when it lets it
/// go forward and when it is shut. It has to get there first.
const PEEKS: [f32; 4] = [0.28, 0.42, 0.66, 0.78];
/// The same with a bolt that is worked by hand, which has to be turned as well.
const TURNS_AND_PEEKS: [f32; 4] = [0.22, 0.46, 0.58, 0.82];
/// The part of the way back that shows enough.
const AJAR: f32 = 0.5;

/// What moves on a gun at a moment.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Motion {
    /// The slide is locked back.
    open: bool,
    /// How it fires.
    mode: Option<Mode>,
    /// It has a bolt that is worked by hand after each shot.
    by_bolt: bool,
    clip: Option<Moment>,
    /// The one that can be seen, if there is any.
    pub magazine: Option<Magazine>,
    /// The number of the position that the selector is in.
    pub position: usize,
    /// Its stock is set the other way than it comes.
    pub flipped: bool,
}

/// A moment in a clip.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Moment {
    clip: &'static str,
    kind: Kind,
    when: When,
}

/// Movements that follow each other within a kind belong together.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Fire,
    Reload,
    Load,
    Pump,
    Check,
    Count,
    Chamber,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum When {
    /// So many steps after a shot.
    Fired(u16),
    /// Part of the way from one marker to another, or from the start or to the end.
    Between(Option<&'static str>, Option<&'static str>, f32),
    /// What closes the gun is this part of the way back, however the clip goes.
    Ajar(f32),
}

impl Motion {
    /// `fired` is the number of steps since the last shot from this gun, and whether that
    /// left the slide back. `doing` is what hands do with it, and how much of that is done.
    pub fn of(hands: &Hands, fired: Option<(u64, bool)>, doing: Option<(Stage, f32)>) -> Self {
        // An empty shell stays in the barrel until the pump is worked.
        let is_open = |loaded: Loaded| !loaded.chambered && !loaded.spent;
        let open = hands.loaded(hands.out()).is_some_and(is_open);
        let mode = hands.mode();
        let by_bolt = hands.has_bolt();
        // That stays shut until it is worked, whatever is behind it.
        let open = open && !by_bolt;
        Self {
            open,
            mode,
            by_bolt,
            clip: doing
                .and_then(|(stage, part)| match stage {
                    Stage::Pump if by_bolt => Some(Moment {
                        clip: WORK_BOLT,
                        kind: Kind::Pump,
                        when: When::Between(None, None, part),
                    }),
                    // A drum turns, or a barrel swings out.
                    Stage::Shell if hands.has_drum() => Some(Moment {
                        clip: LOAD,
                        kind: Kind::Load,
                        when: When::Between(None, None, part),
                    }),
                    // One looks at what is in there all at once.
                    Stage::Chamber if hands.has_drum() => handling(Stage::Check, part, open, mode),
                    Stage::Chamber if by_bolt => Some(peeks(TURNS_AND_PEEKS, part)),
                    _ => handling(stage, part, open, mode),
                })
                .or_else(|| firing(fired?, mode)),
            magazine: hands.magazine(),
            position: hands.position(),
            flipped: hands.is_flipped(),
        }
    }

    pub fn fires(&self) -> bool {
        self.kind() == Some(Kind::Fire)
    }

    pub fn reloads(&self) -> bool {
        self.kind() == Some(Kind::Reload)
    }

    /// A shell goes into the barrel, and the pump stays still: the bolt is let go by its handle.
    pub fn closes_bolt(&self) -> bool {
        self.kind() == Some(Kind::Pump) && self.mode == Some(Mode::Semi)
    }

    /// The bolt is worked by the hand at the grip, or opened by it to look inside.
    pub fn works_bolt(&self) -> bool {
        self.by_bolt && matches!(self.kind(), Some(Kind::Pump | Kind::Chamber))
    }

    /// Whether it has a bolt that is worked by hand after each shot.
    pub fn has_bolt(&self) -> bool {
        self.by_bolt
    }

    pub fn is_semi(&self) -> bool {
        self.mode == Some(Mode::Semi)
    }

    /// Whether it is the same movement as before, only later.
    pub fn goes_on_from(&self, before: &Self) -> bool {
        // At rest, a bolt that is back goes home when the pump is to be worked from then on.
        let rests = || (self.open, self.mode) == (before.open, before.mode);
        self.kind() == before.kind() && (self.kind().is_some() || rests())
    }

    fn kind(&self) -> Option<Kind> {
        self.clip.map(|moment| moment.kind)
    }

    /// How each piece of a gun is moved.
    pub fn place(&self, gun: &Shape) -> Vec<Placed> {
        // Clips are checked when a gun is loaded, and some guns have none.
        let now = self.clip.and_then(|moment| {
            let clip = gun.clip(moment.clip).ok()?;
            Some((clip, seconds(gun, moment).ok()?))
        });
        // A pump and its bolt move together, so that is only back where the pump is not used.
        let open = self.open && (self.mode == Some(Mode::Semi) || gun.clip(PUMP).is_err());
        let fired = gun.clip("fire_last").ok().filter(|_| open);
        let sunk = now.map_or(0.0, |(clip, at)| sunk(clip, at));
        let place = |piece: &Piece| {
            let moved = match self.clip.map(|moment| moment.when) {
                // If it is open already, it only has to be looked at.
                Some(When::Ajar(part)) if !open => ajar(gun, &piece.name, part, self.mode),
                _ => now.and_then(|(clip, at)| clip.moved(&piece.name, at)),
            };
            let open = || fired.and_then(|clip| clip.moved(&piece.name, clip.seconds()));
            let mut placed = moved.or_else(open).unwrap_or(Placed::AT_REST);
            if Belongs::of(piece) == Belongs::ToMagazine {
                placed.by.y -= sunk;
            }
            placed
        };
        gun.pieces.iter().map(place).collect()
    }

    /// Move a magazine that is let go of to where it is out of sight.
    pub fn drop_magazine(&self, gun: &Shape, moved: &mut [Placed]) {
        let Ok(clip) = gun.clip("reload") else { return };
        let Ok(out) = clip.marker(MAGAZINE_OUT) else {
            return;
        };
        for (piece, moved) in gun.pieces.iter().zip(moved) {
            if Belongs::of(piece) == Belongs::ToMagazine {
                *moved = clip.moved(&piece.name, out).unwrap_or(*moved);
                moved.by.y -= SINKS;
            }
        }
    }
}

/// The clip runs at its own pace. It is so short that it would hardly be seen otherwise, so
/// it begins in its middle: the slide is back at once.
fn firing((steps, last): (u64, bool), mode: Option<Mode>) -> Option<Moment> {
    let steps = u16::try_from(steps)
        .ok()
        .filter(|steps| *steps < HELD * 2)?;
    Some(Moment {
        clip: match (mode, last) {
            (Some(Mode::Pump), _) => "fire_pump",
            (_, true) => "fire_last",
            (_, false) => "fire",
        },
        kind: Kind::Fire,
        when: When::Fired(steps),
    })
}

/// How much further down a magazine is at a moment of a clip, in voxels.
fn sunk(clip: &Clip, at: f32) -> f32 {
    let Ok(out) = clip.marker(MAGAZINE_OUT) else {
        return 0.0;
    };
    let near = (1.0 - (at - out).abs() / SINKS_FOR).max(0.0);
    SINKS * near * near * (3.0 - 2.0 * near)
}

fn handling(stage: Stage, part: f32, open: bool, mode: Option<Mode>) -> Option<Moment> {
    let reload = if open { "reload_empty" } else { "reload" };
    let (clip, from, to) = match stage {
        Stage::MagazineOut => (reload, None, Some(MAGAZINE_OUT)),
        Stage::MagazineIn => (reload, Some(MAGAZINE_OUT), Some(MAGAZINE_IN)),
        Stage::SlideForward => ("reload_empty", Some(MAGAZINE_IN), Some(SLIDE_FORWARD)),
        Stage::Check | Stage::Count => ("check_magazine", None, None),
        Stage::Chamber => return Some(peeks(PEEKS, part)),
        Stage::Pump if mode == Some(Mode::Semi) => ("close", None, None),
        Stage::Pump => (PUMP, None, None),
        // The whole gun moves.
        Stage::Shell
        | Stage::LookOver
        | Stage::Adjust
        | Stage::Cant
        | Stage::Swing
        | Stage::Fold
        | Stage::Strike => {
            return None;
        }
    };
    Some(Moment {
        clip,
        kind: match stage {
            Stage::Check => Kind::Check,
            Stage::Count => Kind::Count,
            Stage::Pump => Kind::Pump,
            _ => Kind::Reload,
        },
        when: When::Between(from, to, part),
    })
}

/// A gun at a part of looking into its chamber: how far it is open, from 0 to 1.
fn peeks([from, open, closes, shut]: [f32; 4], part: f32) -> Moment {
    let opened = eased((part - from) / (open - from));
    let closed = eased((part - closes) / (shut - closes));
    Moment {
        clip: "reload_empty",
        kind: Kind::Chamber,
        when: When::Ajar(opened * (1.0 - closed)),
    }
}

/// Where a piece is that closes a gun, when that is held open a little.
fn ajar(gun: &Shape, piece: &str, part: f32, mode: Option<Mode>) -> Option<Placed> {
    const LOOKS: u8 = 16;
    if !["slide", "bolt", "charging_handle", PUMP].contains(&piece) {
        return None;
    }
    if let Ok(clip) = gun.clip(WORK_BOLT) {
        // It has to be turned before it goes back. The hand comes first in the clip.
        let to = clip.marker(BACK).ok()? * PEEKS_IN;
        let at = |n| to * f32::from(n) / f32::from(LOOKS);
        let rests = |n: &u8| clip.moved("bolt", at(*n)) == Some(Placed::AT_REST);
        let from = at((0..LOOKS).take_while(rests).last().unwrap_or(0));
        return clip.moved(piece, from + (to - from) * part);
    }
    let (clip, from, to) = if gun.clip(PUMP).is_err() {
        let clip = gun.clip("reload_empty").ok()?;
        let to = clip.marker(SLIDE_FORWARD).ok()?;
        (clip, clip.marker(MAGAZINE_IN).ok()?, to)
    } else {
        let by_bolt = mode == Some(Mode::Semi);
        let clip = gun.clip(if by_bolt { "close" } else { PUMP }).ok()?;
        (clip, 0.0, clip.seconds())
    };
    let at = |n| from + (to - from) * f32::from(n) / f32::from(LOOKS);
    let all = (0..=LOOKS).filter_map(|n| clip.moved(piece, at(n)));
    let back = all.max_by(|a, b| a.by.length().total_cmp(&b.by.length()))?;
    Some(Placed {
        by: back.by * (part * AJAR),
        ..Placed::AT_REST
    })
}

fn seconds(gun: &Shape, Moment { clip, when, .. }: Moment) -> Result<f32> {
    let clip = gun.clip(clip)?;
    Ok(match when {
        When::Fired(steps) => {
            // Shots may follow faster than poses are held, and the bolt has to be seen moving.
            let short = clip.seconds() < f32::from(HELD) * STEP;
            let back = if short { HELD / 2 } else { HELD };
            let end = if steps < back { 0.5 } else { 1.0 };
            clip.seconds() * end
        }
        When::Between(from, to, part) => {
            let from = from.map_or(Ok(0.0), |name| clip.marker(name))?;
            let to = to.map_or(Ok(clip.seconds()), |name| clip.marker(name))?;
            from + (to - from) * part
        }
        When::Ajar(_) => 0.0,
    })
}

/// The part of a gun that turns on by one round, and how far, in degrees. Every chamber looks the same.
pub const DRUM: &str = "drum";
pub const CHAMBERS_APART: f32 = 60.0;

/// The clip of a drum that turns on by one, or of a barrel that swings out.
const LOAD: &str = "load";

/// Whether a gun that has clips has every one, with every marker, that it takes.
pub fn check(gun: &Shape) -> Result<()> {
    let fires = [("fire", &[][..]), ("fire_last", &[])];
    let by_hand = [("fire_pump", &[][..]), (PUMP, &[]), ("close", &[])];
    let by_magazine = [
        ("check_magazine", &[][..]),
        ("reload", &[MAGAZINE_OUT, MAGAZINE_IN]),
        ("reload_empty", &[MAGAZINE_OUT, MAGAZINE_IN, SLIDE_FORWARD]),
    ];
    let has_pump = gun.pieces.iter().any(|piece| piece.name == PUMP);
    let by_bolt = [
        ("check_magazine", &[][..]),
        ("reload", &[MAGAZINE_OUT, MAGAZINE_IN]),
        (WORK_BOLT, &[BACK]),
    ];
    let by_round = [("check_magazine", &[][..]), (LOAD, &[]), ("fire", &[])];
    let has = |name| gun.clip(name).is_ok();
    let loads = match (has_pump, has(WORK_BOLT), has(LOAD)) {
        (true, ..) => by_hand,
        (_, true, _) => by_bolt,
        (_, _, true) => by_round,
        _ => by_magazine,
    };
    for (clip, markers) in fires.into_iter().chain(loads) {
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
    use backup_sim::player::Mixed;

    use super::*;

    #[test]
    fn a_magazine_shows_roughly_what_is_in_it() {
        let shown = |rounds| {
            let magazine = Some(Magazine {
                mixed: Mixed::NONE,
                id: None,
                kind: 0,
                holds: 15,
                rounds,
                round: 0,
                change: 100,
                raise: 100,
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

    /// A piece of a gun is this far back, in voxels.
    fn back(gun: &str, piece: &str, motion: Motion) -> f32 {
        let gun = Shape::load(gun).unwrap();
        check(&gun).unwrap();
        let number = gun.pieces.iter().position(|p| p.name == piece);
        motion.place(&gun)[number.unwrap()].by.z
    }

    fn slide(motion: Motion) -> f32 {
        back("weapons/g9", "slide", motion)
    }

    #[test]
    fn the_slide_is_back_right_after_a_shot() {
        let after = |steps, last| {
            slide(Motion {
                open: last,
                clip: firing((steps, last), None),
                mode: None,
                by_bolt: false,
                magazine: None,
                position: 0,
                flipped: false,
            })
        };
        let near = |a: f32, b: f32| assert!((a - b).abs() < 0.01, "{a} {b}");
        for (steps, back) in [(0, 16.0), (4, 16.0), (5, 0.0), (60, 0.0)] {
            near(after(steps, false), back);
            near(after(steps, true), 16.0);
        }
        // The next shot of the SMG9 comes after four steps.
        let bolt = |steps| {
            let motion = Motion {
                clip: firing((steps, false), None),
                ..Motion::default()
            };
            back("weapons/smg9", "bolt", motion)
        };
        near(bolt(0), 20.0);
        near(bolt(1), 20.0);
        near(bolt(2), 0.0);
        near(bolt(3), 0.0);
    }

    #[test]
    fn a_gun_is_opened_a_little_to_look_into_it() {
        let at = |gun, piece, part, open, mode| {
            let motion = Motion {
                open,
                clip: handling(Stage::Chamber, part, open, mode),
                mode,
                ..Motion::default()
            };
            back(gun, piece, motion)
        };
        let (semi, pump) = (Some(Mode::Semi), Some(Mode::Pump));
        for (gun, piece, mode, far) in [
            ("weapons/g9", "slide", semi, 16.0),
            ("weapons/smg9", "bolt", semi, 20.0),
            ("weapons/smg9", "charging_handle", semi, 34.0),
            ("weapons/mk4", "bolt", semi, 34.0),
            ("weapons/saba", "bolt", semi, 34.0),
            ("weapons/bernard", "pump", pump, 28.0),
            ("weapons/bernard", "pump", semi, 0.0),
            ("weapons/add", "pump", pump, 24.0),
        ] {
            assert_eq!(at(gun, piece, 0.0, false, mode), 0.0);
            let open = at(gun, piece, 0.5, false, mode);
            assert!((open - far * AJAR).abs() < 1.0, "{gun} {piece}: {open}");
            assert_eq!(at(gun, piece, 1.0, false, mode), 0.0);
        }
        // It is open already.
        assert_eq!(at("weapons/g9", "slide", 0.5, true, semi), 16.0);
    }

    #[test]
    fn an_empty_gun_stays_open_until_the_slide_is_let_go() {
        let at = |to, part| {
            slide(Motion {
                open: true,
                mode: None,
                by_bolt: false,
                clip: Some(Moment {
                    clip: "reload_empty",
                    kind: Kind::Reload,
                    when: When::Between(None, Some(to), part),
                }),
                magazine: None,
                position: 0,
                flipped: false,
            })
        };
        assert_eq!((at(MAGAZINE_OUT, 1.0), at(MAGAZINE_IN, 1.0)), (16.0, 16.0));
        assert_eq!(at(SLIDE_FORWARD, 1.0), 0.0);
    }

    /// Worked by hand, all goes back and home again together. As semi-automatic, the pump stays
    /// where it is, and the bolt stays back once nothing is left.
    #[test]
    fn a_pump_only_moves_when_it_is_worked() {
        for (gun, far) in [("weapons/bernard", 28.0), ("weapons/add", 24.0)] {
            let furthest = |piece: &str, mode, clip: &dyn Fn(f32) -> Option<Moment>| {
                let at = |part: u8| {
                    let clip = clip(f32::from(part) / 100.0);
                    let motion = Motion {
                        clip,
                        mode: Some(mode),
                        ..Motion::default()
                    };
                    back(gun, piece, motion)
                };
                assert!(at(0).abs() < 0.01 || mode == Mode::Semi, "{gun}");
                assert!(at(100).abs() < 0.01, "{gun}");
                (0..=100).map(at).fold(f32::MIN, f32::max)
            };
            let worked = |mode| move |part| handling(Stage::Pump, part, false, Some(mode));
            let pumped = |piece| furthest(piece, Mode::Pump, &worked(Mode::Pump));
            assert_eq!(pumped("pump"), far);
            assert!(pumped("bolt") > 10.0);
            let closed = |piece| furthest(piece, Mode::Semi, &worked(Mode::Semi));
            assert_eq!(closed("pump"), 0.0);
            assert!(closed("bolt") > 10.0);
            let after = |piece, mode, last| {
                let motion = Motion {
                    open: last && mode == Mode::Semi,
                    clip: firing((0, last), Some(mode)),
                    mode: Some(mode),
                    ..Motion::default()
                };
                back(gun, piece, motion)
            };
            for last in [false, true] {
                assert!(after("bolt", Mode::Semi, last) > 10.0);
                assert_eq!(after("bolt", Mode::Pump, last), 0.0);
                assert_eq!(after("pump", Mode::Semi, last), 0.0);
            }
            let rests = |mode| {
                let motion = Motion {
                    open: true,
                    mode: Some(mode),
                    ..Motion::default()
                };
                back(gun, "bolt", motion)
            };
            assert!(rests(Mode::Semi) > 10.0);
            assert_eq!(rests(Mode::Pump), 0.0);
        }
    }
}
