//! What there is to know about a thing: its numbers as they are in the pack, with what is
//! fitted to it counted in, and the shape that they make on a radar diagram.

use anyhow::{Context, Result};
use backup_sim::STEP_RATE;
use backup_sim::player::{Loading, Mode};
use backup_sim::raid::ZERO;
use backup_sim::stash::{Grid, Id, Layers, Place, Size, Stash};
use backup_sim::utils::angle::Turn;

use super::{contents, goggles};
use crate::content::pack::{
    Again, Ammo, Changes, Dot, Handled, Item, Level, MASK, Magazine, POINT, Region, SIDES, Shows,
    Swing, Weapon, calibre_name, first_dot,
};
use crate::content::placeholders::{self, Loads};
use crate::content::words;
use crate::menus::fits::{Fits, Line};
use crate::storage::stash::Locker;

/// The axes for each kind of thing. Further out is always better.
const GUN: &[&str] = &["DMG", "RNG", "RATE", "HND", "CTL", "CAP"];
const ROUND: &[&str] = &["DMG", "PEN", "SPD", "CTL"];
const ARMOUR: &[&str] = &["LVL", "LAST", "MOB", "ROOM"];

/// What is at the end of an axis. These stay as they are, so that a shape always means the
/// same, and hardly anything goes past them.
const DAMAGE: f32 = 180.0;
/// Metres. Only rifles for far shots go on beyond it, and stop at the end of the axis.
const RANGE: f32 = 150.0;
const RATE: f32 = 1000.0;
/// Seconds until it is out and at the eye: at the middle, and at the end.
const HANDLING: (f32, f32) = (1.6, 0.4);
/// Degrees that a shot throws it up, at the middle.
const KICK: f32 = 7.0;
const CAPACITY: f32 = 40.0;
const PENETRATION: f32 = 55.0;
const SPEED: f32 = 1000.0;
/// Of what the gun kicks, at the middle and at the end.
const ROUND_KICK: (f32, f32) = (1.3, 0.7);
/// Of armour, on one side.
const LASTS: f32 = 500.0;
/// Tiles.
const POCKETS: f32 = 6.0;
/// Grams, at the middle, for the head and for the body.
const HEAVIEST: (f32, f32) = (4_500.0, 18_000.0);

/// Half as wide as somebody's body, in metres. Range is how far off every shot still lands
/// on that.
const BODY: f32 = 0.25;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Plain,
    Better,
    Worse,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Shape {
    pub axes: &'static [&'static str],
    /// From 0 to 1 along each.
    pub shares: Vec<f32>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Number {
    pub what: &'static str,
    pub value: String,
    pub tone: Tone,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Details {
    pub name: String,
    pub shape: Option<Shape>,
    pub numbers: Vec<Number>,
    pub about: String,
    /// What it goes on, and whether the player has any of that.
    pub fits: Vec<Line>,
}

/// What something is compared with: its name, and how far along each axis it is.
pub type Other = (String, Vec<f32>);

pub(super) fn number(what: &'static str, value: impl Into<String>) -> Number {
    Number {
        what,
        value: value.into(),
        tone: Tone::Plain,
    }
}

fn weight(grams: u32) -> Number {
    let kilograms = grams as f32 / 1000.0;
    let value = if grams < 1000 {
        format!("{grams} g")
    } else {
        format!("{kilograms:.1} kg")
    };
    number("Weight", value)
}

/// How far along from one end to the other, which may be the smaller one.
fn along((from, to): (f32, f32), at: f32) -> f32 {
    ((at - from) / (to - from)).clamp(0.0, 1.0)
}

pub(super) fn damage(pellets: u8, each: u16) -> String {
    if pellets > 1 {
        format!("{pellets} x {each}")
    } else {
        each.to_string()
    }
}

/// What a thing weighs with what is on it, in grams.
fn heavy(locker: &Locker, id: Id) -> u32 {
    let on = locker.stash.fitted(id).map(|(_, _, on)| on);
    let all = locker.stash.get(id).into_iter().chain(on);
    all.map(|packed| locker.catalogue.grams(&packed.item)).sum()
}

impl Details {
    pub fn of(locker: &Locker, id: Id) -> Result<Option<Self>> {
        let Some(packed) = locker.stash.get(id) else {
            return Ok(None);
        };
        let kind = packed.item.kind.as_str();
        let grams = heavy(locker, id);
        let mut details = if placeholders::weapons().any(|gun| gun == kind) {
            gun(locker, id)?
        } else if let Some(swing) = placeholders::swing(kind) {
            swung(kind, &swing)?
        } else {
            match placeholders::loads(kind) {
                Some(Loads::Magazine(magazine, round)) => {
                    let count = packed.item.count;
                    let layers = locker.catalogue.layers(&packed.item);
                    // The one that comes next is what it does.
                    let next =
                        layers
                            .last()
                            .and_then(|(kind, _)| match placeholders::loads(kind) {
                                Some(Loads::Rounds(next)) => Some(next),
                                _ => None,
                            });
                    in_magazine(
                        &Magazine::load(magazine)?,
                        next.unwrap_or(round),
                        &layers,
                        count,
                    )?
                }
                Some(Loads::Rounds(round)) => {
                    let ammo = Ammo::load(round)?;
                    let mut numbers = vec![number("Rounds", packed.item.count.to_string())];
                    numbers.extend(of_round(&ammo));
                    Self {
                        shape: Some(shape_of_round(&ammo)),
                        numbers,
                        name: ammo.name,
                        about: ammo.description,
                        fits: Vec::new(),
                    }
                }
                None => {
                    let name = kind.strip_prefix("placeholder:").unwrap_or(kind);
                    let item = Item::load(&format!("items/{name}"))?;
                    let holds = locker.catalogue.kind(&packed.item).and_then(|k| k.holds);
                    let armour = protects(locker, id, &item, grams, holds);
                    let mut details = plain(item)?;
                    if let Some((shape, numbers)) = armour {
                        details.shape = Some(shape);
                        details.numbers = numbers;
                    }
                    if let Some(room) = holds {
                        let room = format!("{} x {} tiles", room.wide, room.high);
                        details.numbers.push(number("Room", room));
                    }
                    details
                }
            }
        };
        details.numbers.push(weight(grams));
        let held: Vec<Id> = locker.stash.held_in(id).map(|(held, _)| held).collect();
        if locker.stash.is_closed(id) {
            // Nor how heavy it is, as that would tell.
            details.numbers.push(number("Inside", "?"));
        } else if !held.is_empty() {
            let things = if held.len() == 1 { "thing" } else { "things" };
            details
                .numbers
                .push(number("Inside", format!("{} {things}", held.len())));
            let all = held.iter().map(|id| heavy(locker, *id)).sum::<u32>();
            let Number { value, .. } = weight(grams + all);
            details.numbers.push(number("With them", value));
        }
        details.fits = fits(locker, &packed.item);
        Ok(Some(details))
    }

    /// Of a place on a gun, and what there is for it.
    pub fn of_place(name: String, fits: Vec<Line>) -> Self {
        Self {
            name,
            fits,
            shape: None,
            numbers: Vec::new(),
            about: String::new(),
        }
    }

    /// What the player wears in the place where this one would go, to compare it with.
    pub fn rival(locker: &Locker, id: Id) -> Option<Id> {
        let packed = locker.stash.get(id)?;
        if matches!(packed.place, Place::Worn(_)) {
            return None;
        }
        Self::worn_like(locker, &packed.item.kind)
    }

    /// The first thing that is worn where something of this kind would be.
    pub fn worn_like(locker: &Locker, kind: &str) -> Option<Id> {
        let item = locker.catalogue.new_item(kind);
        let worn = locker.catalogue.kind(&item)?.worn?;
        let mut others = locker
            .stash
            .things()
            .filter(|(_, other)| matches!(other.place, Place::Worn(slot) if slot.takes() == worn));
        others.next().map(|(id, _)| id)
    }

    /// Of something new, as a trader sells it.
    pub fn of_new(locker: &Locker, kind: &str) -> Result<Option<Self>> {
        // Laid down among the worn things, and nothing else.
        let mut with = locker.clone();
        let mut worn = Stash::new(placeholders::STASH_SIZE);
        std::mem::swap(&mut with.stash, &mut worn);
        let item = with.catalogue.new_item(kind);
        let id = with
            .stash
            .add_anywhere(&item, Grid::Stash, &with.catalogue)
            .map_err(|why| anyhow::anyhow!("there is no room for {kind}: {why:?}"))?;
        placeholders::fit_usual(&mut with.stash, id, &with.catalogue)?;
        let Some(mut details) = Self::of(&with, id)? else {
            return Ok(None);
        };
        // Among what the player has, and not where it was laid down.
        details.fits = fits(locker, &item);
        Ok(Some(details))
    }

    /// The name and the shape of another thing, if the two can be compared.
    pub fn beside(&self, locker: &Locker, rival: Option<Id>) -> Result<Option<Other>> {
        let Some(other) = rival.map(|id| Self::of(locker, id)).transpose()? else {
            return Ok(None);
        };
        let axes = self.shape.as_ref().map(|shape| shape.axes);
        Ok(other.and_then(|other| {
            let shape = other.shape.filter(|shape| Some(shape.axes) == axes)?;
            Some((other.name, shape.shares))
        }))
    }
}

fn fits(locker: &Locker, item: &backup_sim::stash::Item) -> Vec<Line> {
    Fits::of(locker, item).map_or_else(Vec::new, |fits| fits.lines())
}

/// The positions of a selector that fire.
fn fires(positions: impl Iterator<Item = Mode>) -> String {
    let words = positions
        .filter(|mode| *mode != Mode::Safe)
        .map(words::mode);
    words.collect::<Vec<_>>().join(", ").to_lowercase()
}

fn gun(locker: &Locker, id: Id) -> Result<Details> {
    let Some(gun) = locker.gun(id) else {
        anyhow::bail!("it has no model");
    };
    let weapon = Weapon::load(gun.folder)?;
    let fitted = gun.items()?;
    let rules = weapon.rules(&fitted)?;
    let magazine = match rules.loading {
        Loading::Shells { .. } => Some(locker.tube_in(id, &rules)?.unwrap_or(rules.magazine)),
        Loading::Magazines { .. } => locker.magazine_in(id)?,
    };
    // A large one is in the way.
    let rules = rules.holding(magazine);
    let seconds = |steps: u16| f32::from(steps) / STEP_RATE as f32;
    let degrees = |steps: u16| Turn::degrees(steps.into());

    // What is in it now, or else what it usually fires.
    let next = magazine.and_then(|magazine| magazine.top());
    let next = locker.chamber_of(id)?.or(next);
    let loaded = next.or(magazine.map(|magazine| magazine.round));
    let loaded = loaded.unwrap_or(rules.magazine.round);
    let round = rules.round(loaded);
    let [aside, up] = round.pattern;
    let off = degrees(rules.spread[1]) + degrees(aside.max(up));
    let range = BODY / off.max(0.01).to_radians().tan();
    let positions = rules.selector.iter().flatten();
    let by_itself = positions
        .clone()
        .any(|mode| !matches!(mode, Mode::Safe | Mode::Pump | Mode::Bolt));
    let (each, reload) = match rules.loading {
        // With only a pump, firing again waits for that as well.
        Loading::Shells { each, pump } => (
            match by_itself {
                true => rules.between_shots,
                false => rules.between_shots.max(pump),
            },
            format!("{:.1} s a shell", seconds(each)),
        ),
        Loading::Magazines { slide_forward, .. } => (
            // And with a bolt, for that.
            match rules.has_bolt() {
                true => rules.between_shots.max(slide_forward),
                false => rules.between_shots,
            },
            {
                // One like it comes out, and one like it goes in.
                let [out, back_in] = rules.by_hand([magazine; 2]);
                format!("{:.1} s", seconds(out + back_in + slide_forward))
            },
        ),
    };
    let rate = 60.0 / seconds(each.max(1));
    let ready = seconds(rules.draw + rules.aim_steps);
    let kick = degrees(rules.recoil.up) * f32::from(round.kick) / 100.0;
    let holds = magazine.map(|magazine| magazine.holds);
    let holding = holds.map_or("nothing".into(), |holds| holds.to_string());
    let calibre = weapon.muzzle(&fitted).calibre()?;
    let calibre = calibre_name(&calibre);

    let shares = vec![
        (f32::from(round.pellets) * f32::from(round.damage) / DAMAGE).min(1.0),
        (range / RANGE).min(1.0),
        rate / RATE,
        along(HANDLING, ready),
        1.0 - kick / KICK,
        (f32::from(holds.unwrap_or(0)) / CAPACITY).min(1.0),
    ];
    let mut numbers = vec![
        number("Damage", damage(round.pellets, round.damage)),
        number("Penetration", round.penetration.to_string()),
        number("Range", format!("{range:.0} m")),
        number("Rate", format!("{rate:.0} a min")),
        number("Fires", fires(positions.clone().copied())),
        number("Ready in", format!("{ready:.2} s")),
        number("Kick", format!("{kick:.1} deg")),
        number("Holds", format!("{holding}, {calibre}")),
        number("Reload", reload),
        number("Base speed", format!("{} m/s", weapon.speed(&fitted))),
    ];
    // By how much is said over the gun, as there is no room for it here.
    match goggles::told(locker, id) {
        Some(told) if told == goggles::FIT => numbers.push(Number {
            tone: Tone::Better,
            ..number("Goggles", told)
        }),
        Some(_) => numbers.push(Number {
            tone: Tone::Worse,
            ..number("Goggles", "Too close")
        }),
        None => {}
    }
    if let Some(item) = locker.stash.get(id).map(|packed| &packed.item) {
        let name = |kind: &String| placeholders::looks(kind).name.to_owned();
        let chamber = item.chamber.as_ref().map_or_else(|| "empty".into(), name);
        numbers.push(number("Chamber", chamber));
        let tube = contents::rows(&item.layers).into_iter();
        numbers.extend(tube.map(|(what, value)| number(what, value)));
    }
    let semi = positions.clone().any(|mode| *mode == Mode::Semi);
    if let Some(again) = rules.again.filter(|_| semi) {
        let rate = 60.0 / seconds(again.between_shots.max(1));
        numbers.push(number("Held on semi", format!("{rate:.0} a min")));
    }
    if let Some(dot) = first_dot(&fitted) {
        let (what, value) = dot.zooms();
        numbers.push(number("Dot", dot.size()));
        numbers.push(number(what, value));
    }
    Ok(Details {
        name: weapon.name,
        shape: Some(Shape { axes: GUN, shares }),
        numbers,
        about: match locker.lacks(id) {
            Some(lacks) => format!("It {lacks}. {}", weapon.description),
            None => weapon.description,
        },
        fits: Vec::new(),
    })
}

/// Of what is only swung. Nothing of it is on the diagram, which is about shots.
fn swung(kind: &str, swing: &Swing) -> Result<Details> {
    let folder = placeholders::looks(kind).model.context("it has no model")?;
    let weapon = Weapon::load(folder)?;
    Ok(Details {
        name: weapon.name,
        shape: None,
        numbers: vec![
            number("Used with", "both hands"),
            number("Damage", swing.damage.to_string()),
            number("Reach", format!("{:.1} m", swing.reach)),
            number(
                "A swing",
                format!("{:.1} s", swing.takes_ms as f32 / 1000.0),
            ),
        ],
        about: weapon.description,
        fits: Vec::new(),
    })
}

/// Metres a second from which on it is worth to say where a round goes far away.
const FAR: u16 = 600;

fn of_round(ammo: &Ammo) -> Vec<Number> {
    let kick = (ammo.recoil - 1.0) * 100.0;
    // From where the sights point, which is where it goes at 50 metres.
    let flight = ammo.flight(ammo.speed);
    let drop = |metres: f32| format!("{:.0} cm", -100.0 * flight.above_line(ZERO, metres));
    let mut numbers = vec![
        number("Damage", damage(ammo.pellets, ammo.damage)),
        number("Penetration", ammo.penetration.to_string()),
        number("Speed", format!("{} m/s", ammo.speed)),
        number("Drop 100 m", drop(100.0)),
        number(
            "Kick",
            if kick.abs() < 0.5 {
                "normal".into()
            } else {
                format!("{kick:+.0}%")
            },
        ),
    ];
    if let Some(tracer) = ammo.tracer {
        let (from, to) = (tracer.lights, tracer.burns_out);
        numbers.push(number("Glows", format!("{from} to {to} m")));
    }
    if ammo.speed >= FAR {
        numbers.insert(4, number("Drop 300 m", drop(300.0)));
        numbers.insert(5, number("Drop 500 m", drop(500.0)));
    }
    numbers
}

fn shape_of_round(ammo: &Ammo) -> Shape {
    let shares = vec![
        (f32::from(ammo.pellets) * f32::from(ammo.damage) / DAMAGE).min(1.0),
        (f32::from(ammo.penetration) / PENETRATION).min(1.0),
        f32::from(ammo.speed) / SPEED,
        along(ROUND_KICK, ammo.recoil),
    ];
    Shape {
        axes: ROUND,
        shares,
    }
}

fn in_magazine(magazine: &Magazine, round: &str, layers: &Layers, count: u16) -> Result<Details> {
    let ammo = Ammo::load(round)?;
    let mut numbers = vec![number("Rounds", format!("{count} of {}", magazine.holds))];
    let Handled {
        magazine_ms,
        raise_ms,
    } = magazine.changes;
    // Only what is different from the gun as it comes.
    let handled = [("Changing", magazine_ms), ("Aiming", raise_ms)];
    for (name, by) in handled.into_iter().filter(|(_, by)| *by != 1.0) {
        numbers.push(number(name, format!("{:+.0}%", (by - 1.0) * 100.0)));
    }
    let is_loaded = count > 0;
    if is_loaded {
        if layers.len() > 1 {
            numbers.extend(
                contents::rows(layers)
                    .into_iter()
                    .map(|(what, value)| number(what, value)),
            );
        }
        // Of the next one only what it does, or there would be no room for all.
        let told = if layers.len() > 1 { 3 } else { usize::MAX };
        numbers.extend(of_round(&ammo).into_iter().take(told));
    }
    let name = if is_loaded {
        match layers.len() > 1 {
            true => format!("{}, mixed", magazine.name),
            false => format!("{}, {}", magazine.name, ammo.name),
        }
    } else {
        format!("{}, empty", magazine.name)
    };
    Ok(Details {
        name,
        shape: is_loaded.then(|| shape_of_round(&ammo)),
        numbers,
        about: magazine.description.clone(),
        fits: Vec::new(),
    })
}

/// Points of armour, of which a hit that would do 60 damage takes 6.
fn points(left: u16) -> String {
    match left % POINT {
        0 => (left / POINT).to_string(),
        tenths => format!("{}.{tenths}", left / POINT),
    }
}

/// How well something protects, with the plates in it, if that is what it is for.
fn protects(
    locker: &Locker,
    id: Id,
    item: &Item,
    grams: u32,
    pockets: Option<Size>,
) -> Option<(Shape, Vec<Number>)> {
    let mut numbers = Vec::new();
    // The best level of each side and what is left there: what covers all of it counts for both.
    let mut sides = [(0, 0u16); 2];
    let left = |id| locker.stash.get(id).map_or(0, |packed| packed.item.count);
    if let Some(armour) = item.armour {
        let left = left(id);
        numbers.extend([
            number(
                "Covers",
                match armour.limb {
                    Some(Region::Head) => "head",
                    Some(Region::Torso) => "body",
                    Some(Region::Arms) => "upper arms",
                    Some(Region::Legs) => "thighs",
                    None if is_mask(item) => "face",
                    None => "one side",
                },
            ),
            number("Level", armour.level.name()),
            number("Stops", armour.level.stops()),
            Number {
                tone: if left < armour.holds() {
                    Tone::Worse
                } else {
                    Tone::Plain
                },
                ..number("Points", format!("{} of {}", points(left), armour.lasts))
            },
        ]);
        sides = [(armour.level.rating(), left); 2];
    }
    let fitted = locker.fitted(id);
    for ((side, name), all) in SIDES.into_iter().zip(["Front", "Back"]).zip(&mut sides) {
        if !item.places.contains_key(side) {
            continue;
        }
        let plate = fitted.get(side).and_then(|kind| placeholders::armour(kind));
        let mut on = locker.stash.fitted(id);
        let on = on.find(|(_, _, on)| Some(&on.item.kind.as_str()) == fitted.get(side));
        let (Some(plate), Some((_, plate_id, _))) = (plate, on) else {
            numbers.push(Number {
                tone: Tone::Worse,
                ..number(name, "no plate")
            });
            continue;
        };
        let left = left(plate_id);
        let value = format!(
            "{}, {} of {}",
            plate.level.name(),
            points(left),
            plate.lasts
        );
        numbers.push(Number {
            tone: if left < plate.holds() {
                Tone::Worse
            } else {
                Tone::Plain
            },
            ..number(name, value)
        });
        *all = (all.0.max(plate.level.rating()), all.1 + left);
    }
    for (place, name) in [("arms", "Sleeves"), ("legs", "Skirt")] {
        if !item.places.contains_key(place) {
            continue;
        }
        let mut on = locker.stash.fitted(id);
        let on = on.find(|(_, _, on)| Some(&on.item.kind.as_str()) == fitted.get(place));
        let on = on.and_then(|(_, id, on)| Some((placeholders::armour(&on.item.kind)?, left(id))));
        numbers.push(match on {
            Some((armour, left)) => Number {
                tone: if left < armour.holds() {
                    Tone::Worse
                } else {
                    Tone::Plain
                },
                ..number(
                    name,
                    format!(
                        "{}, {} of {}",
                        armour.level.name(),
                        points(left),
                        armour.lasts
                    ),
                )
            },
            None => number(name, "none"),
        });
    }
    if numbers.is_empty() {
        return None;
    }
    let is_head = item
        .armour
        .is_some_and(|armour| armour.limb == Some(Region::Head));
    let heaviest = if is_head { HEAVIEST.0 } else { HEAVIEST.1 };
    let middle = |of: fn((u8, u16)) -> f32| sides.into_iter().map(of).sum::<f32>() / 2.0;
    let pockets = pockets.map_or(0.0, |room| f32::from(room.wide) * f32::from(room.high));
    let shares = vec![
        middle(|(level, _)| f32::from(level)) / f32::from(Level::IV.rating()),
        (middle(|(_, left)| f32::from(left)) / LASTS).min(1.0),
        1.0 - grams as f32 / heaviest,
        pockets / POCKETS,
    ];
    let axes = ARMOUR;
    Some((Shape { axes, shares }, numbers))
}

/// Whether it goes before the face.
fn is_mask(item: &Item) -> bool {
    item.tags.iter().any(|tag| tag == MASK)
}

/// What there is to choose a sight by.
fn sees(dot: &Dot) -> Vec<Number> {
    let (what, value) = dot.zooms();
    let what = match dot.switches() {
        Some("brightness") => "Does not zoom, but dims",
        Some("ring") => "Does not zoom, ring on/off",
        _ => what,
    };
    let mut all = vec![number("Dot", dot.size()), number(what, value)];
    if dot.thermal {
        all.push(number("Shows", "what is warm"));
    }
    all
}

/// What a trigger that is pushed forward again does while it is held on semi.
fn held(again: Again) -> impl Iterator<Item = Number> {
    let all = [
        ("Held on semi", again.rate, " rate"),
        ("Kick, held", again.recoil, ""),
        ("Aimed, held", again.aimed, " spread"),
        ("Hip, held", again.hip, " spread"),
    ];
    let shown = all.into_iter().enumerate();
    shown.map(|(i, (what, by, of))| {
        let percent = ((by - 1.0) * 100.0).round();
        let tone = match i {
            // Without it, there would be no more shots at all.
            0 => Tone::Better,
            _ if percent > 0.0 => Tone::Worse,
            _ => Tone::Plain,
        };
        let value = match i {
            0 => format!("{:.0}%{of}", by * 100.0),
            _ => format!("{percent:+.0}%{of}"),
        };
        Number { what, value, tone }
    })
}

/// Medicine, parts of guns, and whatever only has a description.
fn plain(item: Item) -> Result<Details> {
    let mut numbers = Vec::new();
    if item.hands.is_some() {
        numbers.push(number("Worn on", "hands"));
    }
    if let Some(grenade) = &item.grenade {
        numbers.extend(super::blasts::grenade(grenade));
    }
    if let Some(medicine) = item.medicine {
        numbers.extend([
            number("Heals", medicine.heals.to_string()),
            number("Takes", format!("{:.1} s", medicine.ms as f32 / 1000.0)),
        ]);
        if medicine.mends {
            numbers.push(number("Mends", "ruined limbs"));
        }
    }
    if let Some(night) = item.night {
        let [r, ..] = night.phosphor;
        let colour = match night.shows {
            Shows::Warmth => "warmth",
            Shows::Outlines => "outlines",
            Shows::Light if r < 128 => "green",
            Shows::Light => "white",
        };
        numbers.extend([
            number("Worn on", "combat helmet"),
            number("Picture", colour),
            number("Tubes", night.tubes.to_string()),
        ]);
    }
    if let Some(dot) = &item.dot {
        numbers.extend(sees(dot));
    }
    if let Some(magnifier) = item.magnifier {
        numbers.push(number("Magnifies", format!("{}x", magnifier.zoom)));
        // Only while it is not aside.
        numbers.extend(changed(&Changes {
            raise_ms: magnifier.raise_ms * item.changes.raise_ms,
            aimed: magnifier.aimed,
            ..Changes::default()
        }));
    }
    if let Some(again) = item.again {
        numbers.extend(held(again));
    }
    if let Some(shines) = item.shines {
        let seen = format!("{:+.0}% further", (shines.seen - 1.0) * 100.0);
        numbers.push(Number {
            tone: Tone::Worse,
            ..number("Seen when on", seen)
        });
        if shines.infrared {
            numbers.push(number("Seen by", "night vision"));
        }
    }
    if let Some(muzzle) = &item.muzzle {
        let calibre = muzzle.calibre()?;
        numbers.push(number("Calibre", calibre_name(&calibre)));
        numbers.push(number("Base speed", format!("{} m/s", muzzle.speed)));
    }
    if !item.calibres.is_empty() {
        let only: Vec<_> = item.calibres.iter().map(|c| calibre_name(c)).collect();
        numbers.push(number("Only for", only.join(", ")));
    }
    if item.more_shells > 0 {
        numbers.push(Number {
            tone: Tone::Better,
            ..number("Shells", format!("+{}", item.more_shells))
        });
    }
    if item.longer > 0 {
        numbers.push(Number {
            tone: Tone::Worse,
            ..number("Gun is longer", format!("+{} tile", item.longer))
        });
    }
    if item.changes.flat > 1.0 {
        let flat = item.changes.flat;
        numbers.push(number(
            "Shot spreads",
            format!("{flat:.0} x as wide as high"),
        ));
    }
    let aside = item.magnifier.map(|_| "To aim, aside");
    let own = changed(&item.changes).map(|own| Number {
        what: aside.filter(|_| own.what == "To aim").unwrap_or(own.what),
        ..own
    });
    numbers.extend(own);
    Ok(Details {
        name: item.name,
        shape: None,
        numbers,
        about: item.description,
        fits: Vec::new(),
    })
}

/// What a part does to its gun.
fn changed(changes: &Changes) -> impl Iterator<Item = Number> {
    // More of the first is better, and of all others worse.
    let all = [
        ("Base speed", changes.speed),
        ("Kick", changes.recoil),
        ("To aim", changes.raise_ms),
        ("To draw", changes.draw_ms),
        ("Aimed spread", changes.aimed),
        ("Hip spread", changes.hip),
        ("Magazine in", changes.magazine_ms),
        ("Bolt home", changes.slide_ms),
        ("Shell in", changes.shell_ms),
        ("Pellet spread", changes.pattern),
        ("Noise", changes.loud),
        ("Flash", changes.flash),
    ];
    let all = all.into_iter().enumerate();
    all.filter_map(|(i, (what, by))| {
        let percent = ((by - 1.0) * 100.0).round();
        let is_better = (percent > 0.0) == (i == 0);
        let tone = if is_better { Tone::Better } else { Tone::Worse };
        let value = format!("{percent:+.0}%");
        (percent != 0.0).then_some(Number { what, value, tone })
    })
}

#[cfg(test)]
pub mod tests {
    use std::sync::OnceLock;

    use backup_sim::stash::{Catalogue, Grid, Size, Slot, Stash};

    use super::*;

    /// One of each kind that there is, and a helmet, a vest and a gun that are worn.
    pub fn one_of_each() -> Locker {
        static LAID_OUT: OnceLock<Stash> = OnceLock::new();
        let mut locker = Locker::unsaved().unwrap();
        locker.stash = LAID_OUT.get_or_init(|| lay_out(&locker.catalogue)).clone();
        locker
    }

    /// Finding room for everything takes long, so that is done once for all tests.
    fn lay_out(catalogue: &Catalogue) -> Stash {
        let mut stash = Stash::new(Size::new(60, 60));
        for (kind, _) in placeholders::tagged().unwrap() {
            let item = catalogue.new_item(kind);
            let added = stash.add_anywhere(&item, Grid::Stash, catalogue);
            placeholders::fit_usual(&mut stash, added.unwrap(), catalogue).unwrap();
        }
        for (kind, slot) in [
            ("placeholder:helmet", Slot::Helmet),
            ("placeholder:soft_vest", Slot::Vest),
            ("placeholder:bernard", Slot::FirstWeapon),
        ] {
            let mut things = stash.things();
            let (id, _) = things.find(|(_, packed)| packed.item.kind == kind).unwrap();
            drop(things);
            stash.put(id, Place::Worn(slot), catalogue).unwrap();
        }
        stash
    }

    fn find(locker: &Locker, kind: &str) -> Id {
        let mut things = locker.stash.things();
        let found = things.find(|(_, packed)| packed.item.kind == kind);
        found.unwrap_or_else(|| panic!("no {kind}")).0
    }

    fn details(locker: &Locker, kind: &str) -> Details {
        let id = find(locker, kind);
        Details::of(locker, id).unwrap().unwrap()
    }

    fn value(details: &Details, what: &str) -> String {
        let mut numbers = details.numbers.iter();
        let found = numbers.find(|number| number.what == what);
        found.unwrap_or_else(|| panic!("no {what}")).value.clone()
    }

    #[test]
    fn everything_says_what_it_is_and_stays_on_the_diagram() {
        let locker = one_of_each();
        for (id, packed) in locker.stash.things() {
            let details = Details::of(&locker, id).unwrap().unwrap();
            let kind = &packed.item.kind;
            assert!(details.about.len() > 20, "{kind} has no description");
            assert!(details.numbers.iter().any(|n| n.what == "Weight"));
            let Some(shape) = details.shape else {
                assert!(
                    locker
                        .catalogue
                        .kind(&packed.item)
                        .unwrap()
                        .rounds
                        .is_none()
                );
                continue;
            };
            assert_eq!(shape.axes.len(), shape.shares.len());
            for (axis, share) in shape.axes.iter().zip(&shape.shares) {
                assert!((0.0..=1.0).contains(share), "{kind}: {axis} is {share}");
            }
        }
    }

    #[test]
    fn a_gun_shows_its_real_numbers() {
        let locker = one_of_each();
        let g9 = details(&locker, "placeholder:g9");
        assert_eq!(value(&g9, "Damage"), "40");
        assert_eq!(value(&g9, "Rate"), "400 a min");
        assert_eq!(value(&g9, "Fires"), "semi");
        assert_eq!(value(&g9, "Holds"), "15, 9 mm");
        assert_eq!(value(&g9, "Reload"), "1.5 s");
        assert_eq!(value(&g9, "Base speed"), "360 m/s");
        let bernard = details(&locker, "placeholder:bernard");
        assert_eq!(value(&bernard, "Damage"), "9 x 16");
        // The pump is slower than the gun itself.
        assert_eq!(value(&bernard, "Rate"), "120 a min");
        assert_eq!(value(&bernard, "Fires"), "pump, semi");
        let shares = |details: Details| details.shape.unwrap().shares;
        let (g9, bernard) = (shares(g9), shares(bernard));
        assert!(bernard[0] > g9[0] && bernard[1] < g9[1], "strong up close");
    }

    #[test]
    fn what_is_fitted_changes_the_shape() {
        let mut locker = one_of_each();
        let gun = find(&locker, "placeholder:smg9");
        let plain = Details::of(&locker, gun).unwrap().unwrap();
        for part in ["placeholder:long_pipe", "placeholder:slanted_foregrip"] {
            let part = find(&locker, part);
            locker.stash.fit(part, gun, &locker.catalogue).unwrap();
        }
        let better = Details::of(&locker, gun).unwrap().unwrap();
        assert_eq!(value(&plain, "Base speed"), "380 m/s");
        assert_eq!(value(&better, "Base speed"), "403 m/s");
        let (before, now) = (plain.shape.unwrap().shares, better.shape.unwrap().shares);
        assert!(now[1] > before[1], "it reaches further");
        assert!(now[3] < before[3], "it is slower to raise");
        assert!(now[4] > before[4], "it kicks less");

        let (magazine, _) = locker.stash.magazine_in(gun, &locker.catalogue).unwrap();
        locker
            .stash
            .quick_move(magazine, &locker.catalogue)
            .unwrap();
        let empty = Details::of(&locker, gun).unwrap().unwrap();
        assert_eq!(value(&empty, "Holds"), "nothing, 9 mm");
        assert_eq!(empty.shape.unwrap().shares[5], 0.0);
    }

    #[test]
    fn armour_says_what_is_left_of_it() {
        let mut locker = one_of_each();
        let vest = find(&locker, "placeholder:vest");
        let new = Details::of(&locker, vest).unwrap().unwrap();
        assert_eq!(value(&new, "Points"), "12 of 12");
        locker.stash.set_left(vest, 64);
        let used = Details::of(&locker, vest).unwrap().unwrap();
        assert_eq!(value(&used, "Points"), "6.4 of 12");
        assert!(used.shape.unwrap().shares[1] < new.shape.unwrap().shares[1]);

        // A carrier is as good as the plates in it.
        let carrier = find(&locker, "placeholder:plate_carrier");
        let whole = Details::of(&locker, carrier).unwrap().unwrap();
        assert_eq!(value(&whole, "Front"), "III, 20 of 20");
        assert_eq!(value(&whole, "Room"), "2 x 2 tiles");
        let (_, plate, _) = locker.stash.fitted(carrier).last().unwrap();
        locker.stash.throw_away(plate, &locker.catalogue).unwrap();
        let half = Details::of(&locker, carrier).unwrap().unwrap();
        assert_eq!(value(&half, "Front"), "no plate");
        assert_eq!(value(&half, "Back"), "III, 20 of 20");
        assert!(half.shape.unwrap().shares[0] < whole.shape.unwrap().shares[0]);
    }

    #[test]
    fn a_part_says_what_it_does_and_whether_that_is_good() {
        let locker = one_of_each();
        let pipe = details(&locker, "placeholder:long_pipe");
        let tone = |what| pipe.numbers.iter().find(|n| n.what == what).unwrap().tone;
        assert_eq!(value(&pipe, "Base speed"), "+6%");
        assert_eq!(tone("Base speed"), Tone::Better);
        assert_eq!(value(&pipe, "To aim"), "+10%");
        assert_eq!(tone("To aim"), Tone::Worse);
        assert_eq!(tone("Aimed spread"), Tone::Better);
    }

    #[test]
    fn a_trigger_that_is_held_says_what_it_does() {
        let mut locker = one_of_each();
        let dtt = details(&locker, "placeholder:dtt_ar15");
        assert_eq!(value(&dtt, "Held on semi"), "80% rate");
        assert_eq!(value(&dtt, "Kick, held"), "+30%");
        assert!(dtt.about.to_lowercase().contains("double tap trigger"));
        let fits = &dtt.fits[0].0;
        assert!(fits.contains("Mk4") && !fits.contains("G9"), "{fits}");
        assert!(!fits.contains("Canis") && !fits.contains("Saba"), "{fits}");

        let gun = find(&locker, "placeholder:mk4");
        let shows = |locker: &Locker| {
            let details = Details::of(locker, gun).unwrap().unwrap();
            let held = details.numbers.iter().find(|n| n.what == "Held on semi");
            held.map(|number| number.value.clone())
        };
        assert_eq!(shows(&locker), None);
        let dtt = find(&locker, "placeholder:dtt_ar15");
        let name = "trigger";
        let mounts = &locker.catalogue.kind(&locker.stash.get(gun).unwrap().item);
        assert!(
            mounts
                .unwrap()
                .mounts
                .iter()
                .any(|mount| mount.name == name)
        );
        locker.stash.fit(dtt, gun, &locker.catalogue).unwrap();
        assert_eq!(shows(&locker).as_deref(), Some("720 a min"));
    }

    #[test]
    fn something_else_is_compared_with_what_is_worn() {
        let locker = one_of_each();
        for (id, packed) in locker.stash.things() {
            let rival = Details::rival(&locker, id);
            let is_compared = ["placeholder:g9", "placeholder:vest", "placeholder:hard_hat"];
            assert!(rival.is_some() || !is_compared.contains(&packed.item.kind.as_str()));
            let is_worn = matches!(packed.place, Place::Worn(_));
            assert!(!is_worn || rival.is_none());
            if let Some(rival) = rival {
                let kind = |id| locker.catalogue.kind(&locker.stash.get(id).unwrap().item);
                assert_eq!(kind(id).unwrap().worn, kind(rival).unwrap().worn);
            }
        }
    }
}
