use super::{Charge, Faction, Flees, HitBoxes, Spray, Stalks};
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
    /// Metres a second, while it knows of nobody and while it is after somebody.
    pub roams: f32,
    pub hunts: f32,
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
    /// If there are tracers among its rounds.
    pub tracers: Option<Tracers>,
    /// If it sprays fire instead. The damage is that of each time it burns somebody.
    pub spray: Option<Spray>,
    /// If it runs people down as well.
    pub charge: Option<Charge>,
}

/// The tracers that somebody has in their magazine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tracers {
    /// The kind of round.
    pub round: u8,
    /// One of so many is one.
    pub every: u8,
}

impl Kind {
    /// Of somebody who walks like a person.
    pub const STRIDES: [f32; 2] = [0.55, 0.85];
    pub const STAGGERS: u16 = 40;
}

impl Attack {
    /// Blows from somebody as tall as a person.
    pub const LIMBS: [u8; 4] = [1, 3, 0, 0];

    /// The kind of tracer that this shot of its is, if it is one.
    pub(super) fn traces(&self, shot: u8) -> Option<u8> {
        let tracers = self.tracers?;
        (shot % tracers.every.max(1) == 0).then_some(tracers.round)
    }
}

wire!(struct Attack { reach, wind_up, recover, damage, limbs, penetration, hits, shots, between, noise, is_muffled, tracers, spray, charge });
wire!(struct Tracers { round, every });

wire!(parts of Kind { faction, body, eyes, boxes, health, roams, hunts, turns, strides, weaves, flinches, staggers, sees, hears, tracks, startled, attack, flees, stalks });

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
