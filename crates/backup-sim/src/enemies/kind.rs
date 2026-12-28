use super::{Charge, Faction, Flees, HitBoxes, Spray, Stalks};
use crate::health::Health;
use crate::level::collision::Body;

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
    /// If it sprays fire instead. The damage is that of each time it burns somebody.
    pub spray: Option<Spray>,
    /// If it runs people down as well.
    pub charge: Option<Charge>,
}

impl Kind {
    /// Of somebody who walks like a person.
    pub const STRIDES: [f32; 2] = [0.55, 0.85];
    pub const STAGGERS: u16 = 40;
}

impl Attack {
    /// Blows from somebody as tall as a person.
    pub const LIMBS: [u8; 4] = [1, 3, 0, 0];
}
