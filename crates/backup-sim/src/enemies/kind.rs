use super::{Calls, Charge, Current, Faction, Flees, HitBoxes, Mends, Quake, Spray, Stalks, Wits};
use crate::health::Health;
use crate::level::collision::Body;
use crate::protocol::MOST_ENEMIES;
use crate::wire::{Reader, Wire, Writer, wire};

/// What the rules have to know about one kind of enemy. Times are in steps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Kind {
    /// If it stands together with others, and against those of the other factions.
    pub faction: Option<Faction>,
    pub body: Body,
    /// Height of its eyes above its feet.
    pub eyes: f32,
    pub boxes: HitBoxes,
    /// With what it wears.
    pub health: Health,
    /// How much damage the coils take that its current comes out of. 0 if it has none.
    pub air: u16,
    /// Metres a second, while it knows of nobody and while it is after somebody.
    pub roams: f32,
    pub hunts: f32,
    /// How far it goes from its own place, in metres, if it has one. 0 is anywhere.
    pub keeps: u8,
    /// How far it can turn in a step.
    pub turns: u16,
    /// Metres from one footstep to the next, when it roams and when it hunts. The clips are made
    /// for these, so that no foot slides on the floor.
    pub strides: [f32; 2],
    /// How far to either side it swerves on its way to somebody. 0 goes straight.
    pub weaves: u16,
    /// As much damage in one step stops it for a moment, and as much makes it stagger, whatever
    /// it was about to do.
    pub flinches: u16,
    pub staggers: u16,
    /// How far it sees, and how far off it hears somebody walk, in metres. Shots are heard
    /// everywhere.
    pub sees: f32,
    /// Nobody can hide from it in the dark: it has night vision.
    pub sees_in_dark: bool,
    pub hears: f32,
    /// It always knows where to go.
    pub tracks: bool,
    /// How long it is taken aback when it notices somebody.
    pub startled: u16,
    pub attack: Attack,
    /// If it is an animal that harms nobody and runs away.
    pub flees: Option<Flees>,
    /// If it hunts the player over a large level.
    pub stalks: Option<Stalks>,
    /// If it calls others to a player whom it sees.
    pub calls: Option<Calls>,
    /// What it does about grenades.
    pub wits: Wits,
    /// If it treats its wounds.
    pub mends: Option<Mends>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Attack {
    /// From the middle of one body to that of the other, in metres.
    pub reach: f32,
    /// The warning, until the blow falls, and the time after it.
    pub wind_up: u16,
    pub recover: u16,
    pub damage: u16,
    /// Where its blows or its fire land: how often in each [`Region`](crate::health::Region),
    /// beside the others.
    pub limbs: [u8; 4],
    /// What it gets through armour with.
    pub penetration: u8,
    /// If it shoots instead: how many of a hundred shots hit somebody close by who stands
    /// still.
    pub hits: Option<u8>,
    /// How many shots it fires one after another, and the time from one to the next.
    pub shots: u8,
    pub between: u16,
    /// How far off others hear that, in metres, and whether it is hard to say from where.
    pub noise: u8,
    pub is_muffled: bool,
    /// How many rounds go into its gun, if it has one.
    pub holds: u8,
    /// How long it stands there with an empty one until it has the next in it. 0 if it needs no time for that.
    pub reload: u16,
    /// What those are, from the bottom of the magazine up and over again. Without any, all of them do
    /// the damage above.
    pub pattern: [Option<Load>; PATTERN],
    /// If it sprays fire instead. The damage is that of each time it burns somebody.
    pub spray: Option<Spray>,
    /// If it runs people down as well.
    pub charge: Option<Charge>,
    /// If it sends a shock along the ground as well.
    pub quake: Option<Quake>,
    /// And if it stamps when somebody gets round it.
    pub stamp: Option<Quake>,
    /// If it sends current through the floor as well.
    pub current: Option<Current>,
}

/// No more rounds than this come before the same ones again in the magazine of an enemy.
pub const PATTERN: usize = 6;

/// One round in the magazine of an enemy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Load {
    /// The kind of round.
    pub round: u8,
    pub damage: u16,
    pub penetration: u8,
    /// Metres a second.
    pub speed: u16,
    /// Whether one sees it fly.
    pub glows: bool,
}

impl Kind {
    /// Of somebody who walks like a person.
    pub const STRIDES: [f32; 2] = [0.55, 0.85];
    pub const STAGGERS: u16 = 40;
}

impl Attack {
    /// Blows from somebody as tall as a person.
    pub const LIMBS: [u8; 4] = [1, 3, 0, 0];

    /// The round with so many under it in the magazine, if it is said which that is.
    pub(super) fn load(&self, under: u8) -> Option<Load> {
        let many = self.pattern.iter().flatten().count();
        let place = usize::from(under).checked_rem(many)?;
        self.pattern.iter().flatten().nth(place).copied()
    }
}

wire!(struct Attack { reach, wind_up, recover, damage, limbs, penetration, hits, shots, between, noise, is_muffled, holds, reload, pattern, spray, charge, quake, stamp, current });
wire!(struct Load { round, damage, penetration, speed, glows });

wire!(parts of Kind { faction, body, eyes, boxes, health, air, roams, hunts, keeps, turns, strides, weaves, flinches, staggers, sees, sees_in_dark, hears, tracks, startled, attack, flees, stalks, calls, wits, mends });

/// By its place among those that the other side knows, or in full the first time.
impl Wire for Kind {
    fn write(&self, _: Option<&Self>, to: &mut Writer) {
        let known = to.kinds.iter().position(|known| known == self);
        to.number(known.unwrap_or(to.kinds.len()) as u64);
        if known.is_none() {
            self.write_parts(to);
            remember(&mut to.kinds, *self);
        }
    }

    fn read(_: Option<&Self>, from: &mut Reader) -> Option<Self> {
        let place = usize::try_from(from.number()?).ok()?;
        if place != from.kinds.len() {
            return from.kinds.get(place).copied();
        }
        let kind = Self::read_parts(from)?;
        remember(&mut from.kinds, kind);
        Some(kind)
    }
}

/// There are never more of them than enemies.
fn remember(kinds: &mut Vec<Kind>, kind: Kind) {
    if kinds.len() < MOST_ENEMIES {
        kinds.push(kind);
    }
}
