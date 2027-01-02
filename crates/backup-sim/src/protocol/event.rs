use crate::explosives::Explosive;
use crate::health::Wound;
use crate::level::{Hit, Surface};
use crate::player::{Fullness, Magazine, Mode, Stage};
use crate::utils::vec3::Vec3;
use crate::wire::wire;

/// Something that happened during a step, for the game to show, play or log. Which player it is about
/// is in [`Told`](super::Told).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    /// A foot came down.
    Footstep {
        surface: Surface,
        pace: Pace,
    },
    /// The player left the ground, and came down again, this fast.
    Jumped,
    Landed {
        surface: Surface,
        speed: f32,
    },
    /// The player ran into something. Once per collision, not while leaning on it.
    Bumped {
        speed: f32,
    },
    Fired {
        weapon: u8,
        /// The game has to turn the view by this. It stays there until the player pulls it
        /// down again.
        kick: Kick,
        /// Whether it was the last round, and a slide stays back.
        last: bool,
        /// How far off it is heard, in metres, and whether it is hard to say from where.
        noise: u8,
        muffled: bool,
    },
    /// A bullet or a pellet ended up here.
    Struck {
        hit: Hit,
    },
    /// An empty case or shell flew out of the weapon.
    Ejected,
    /// The gun comes down in a strike.
    Swung,
    /// It met something here that is not alive.
    Knocked {
        hit: Hit,
    },
    /// The trigger was pulled with nothing to fire.
    DryFired,
    /// Something that hands do with a weapon is finished.
    Handled {
        stage: Stage,
    },
    /// How much is loaded, as far as one can see, or none if there is no magazine in it.
    Checked {
        magazine: Option<Fullness>,
    },
    /// The magazine, or the tube, after a close look, or none if there is none in it.
    Counted {
        magazine: Option<Magazine>,
    },
    /// The kind of round that is ready to be fired, if there is one, and whether there is an
    /// empty case instead.
    ChamberSeen {
        round: Option<u8>,
        spent: bool,
    },
    /// The weapon fires in this way now.
    ModeChanged {
        mode: Mode,
    },
    /// Nothing was done, and why. Whoever pressed the key has to be told.
    Refused {
        why: Why,
    },
    /// An enemy, by its number, did something that can be seen or heard, at this place.
    Enemy {
        who: u8,
        at: Vec3,
        did: Did,
    },
    /// An enemy let a shell fly in a high arc, from here to there, and it takes so many steps.
    Lobbed {
        who: u8,
        from: Vec3,
        to: Vec3,
        flies: u16,
    },
    /// It has come down here.
    Burst {
        who: u8,
        at: Vec3,
    },
    /// The player hit an enemy here. If that has killed it, it is their kill.
    Wounded {
        who: u8,
        at: Vec3,
        wound: Wound,
        /// It was somewhere that hurts it more than anywhere else.
        weak: bool,
        /// With a shot, or with a blow.
        how: Harm,
    },
    /// An enemy hit another one, who was in the way or is of another faction. Whoever dies of what
    /// others have done to their legs is both.
    Crossfire {
        who: u8,
        by: u8,
        at: Vec3,
        wound: Wound,
    },
    /// The sight of the weapon that is out is set in this way now, from 0.
    SightSet {
        setting: u8,
    },
    /// The scope of the weapon that is out is set for so many metres now.
    Ranged {
        metres: u16,
    },
    /// The player was hit by somebody at this place.
    Hurt {
        by: By,
        from: Vec3,
        how: Harm,
        wound: Wound,
    },
    /// The player walked on two broken legs, and this is what it did.
    Hobbled {
        wound: Wound,
    },
    /// The player came down hard, and this is what it did to one limb.
    Fell {
        wound: Wound,
    },
    /// The player has looked after themselves, and it helped.
    Treated,
    /// The next enemies come. The first wave has the number 1.
    WaveComes {
        number: u8,
    },
    /// A boss has come, or has come again.
    BossComes {
        who: u8,
        again: bool,
    },
    /// The way out has opened.
    PortalOpened,
    /// It is about to close.
    PortalCloses,
    /// It has closed, and somebody is still there.
    PortalClosed,
    /// That was the last one. From now on there are always more enemies.
    FloodComes,
    /// The player has taken it. The others can still do so until it closes.
    Escaped,
    /// The pin of a grenade is out, and it went back in.
    Pinned {
        kind: u8,
    },
    Unpinned {
        kind: u8,
    },
    /// Its lever is gone while it is still in the hand.
    Cooks {
        kind: u8,
    },
    /// It has left the hand, as far as they can throw it or gently.
    Thrown {
        kind: u8,
        is_far: bool,
    },
    /// The launcher under the gun is what is fired now, or the gun itself again.
    Beneath {
        is_under: bool,
    },
    /// This kind is thrown next, and so many of it are left.
    GrenadeChosen {
        kind: u8,
        left: u8,
    },
    /// Something that will go off has hit the ground or a wall here, so fast.
    Bounced {
        what: Explosive,
        at: Vec3,
        speed: f32,
        surface: Surface,
    },
    /// It has rolled on once around, so fast.
    Rolled {
        what: Explosive,
        at: Vec3,
        speed: f32,
        surface: Surface,
    },
    /// And here it went off. What that did to whom comes after it.
    Exploded {
        by: By,
        what: Explosive,
        at: Vec3,
    },
    /// An enemy has fired a tracer, a round of this kind, and this is where it flies. Those of players
    /// are among what [`flies`](super::Snapshot::flying).
    Traced {
        round: u8,
        from: Vec3,
        to: Vec3,
    },
}

/// Who has hit a player.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum By {
    /// The enemy with this number.
    Enemy(u8),
    /// Another player, whose shot it was.
    Player(u8),
}

/// What an enemy does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Did {
    Noticed,
    Stepped {
        surface: Surface,
    },
    /// It raises its arm: the warning.
    WoundUp,
    Swung,
    Fired,
    /// It begins to spray fire.
    Sprayed,
    /// It is about to charge, it runs, and a wall was in the way.
    Braced,
    Charged,
    Crashed,
    Died,
    /// It is about to call others to a player whom it sees, and it has.
    Signalled,
    Called,
    /// It slams something into the ground, and the shock begins.
    Quaked,
    /// It lifts a foot, and stamps.
    Reared,
    Stamped,
    /// The coils on its back broke.
    Leaked,
    /// It pulls the pin of a grenade, the warning, and throws it.
    Pinned,
    Threw,
    /// It raises a launcher at somebody, the warning, and fires it.
    Levelled,
    Launched,
    /// It has seen one lie near it, and runs.
    Scared,
    /// It has got out of sight, and treats a wound.
    Knelt,
    /// It ran into somebody, who is dazed by it.
    Rammed,
    /// Something went wrong with what is in its hands, or under its feet.
    Fumbled,
}

/// How somebody is hurt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Harm {
    Blow,
    Shot,
    Fire,
    /// By something that burst near them.
    Blast,
    /// By a splinter of that.
    Splinter,
    /// By its own steps, on two broken legs.
    Walking,
    /// By a shock that ran along the ground.
    Quake,
}

/// Why a weapon does not fire or is not reloaded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    NoWeapon,
    /// A part is missing that it needs.
    Incomplete,
    /// Its selector is on safe.
    OnSafe,
    /// Its muzzle is up, as something is right in front of it.
    NoRoom,
    /// Nothing is left in it.
    Empty,
    /// There is no magazine in it.
    NoMagazine,
    /// There is one, but the slide is still back.
    SlideBack,
    /// It is being loaded, and that is needed first.
    Reloading,
    /// No more fits in.
    Full,
    /// There is no other magazine that is not empty.
    NoSpare,
    NoShells,
    /// There is no grenade.
    NoGrenades,
    /// There is no launcher under it.
    NoLauncher,
    /// There is nothing about its sight that can be changed.
    NothingToSet,
    /// Its stock does not fold, or there is none.
    NothingToFold,
    /// There is no room to swing it, lying on the floor.
    Lying,
}

/// How far a shot throws the view, in the steps of a [`Turn`](crate::utils::angle::Turn).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Kick {
    pub up: i32,
    pub right: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pace {
    /// Crouched or lying down.
    Sneaks,
    Walks,
    Runs,
}

wire!(enum Event { Footstep { surface, pace }, Jumped, Landed { surface, speed }, Bumped { speed }, Fired { weapon, kick, last, noise, muffled }, Struck { hit }, Ejected, Swung, Knocked { hit }, DryFired, Handled { stage }, Checked { magazine }, Counted { magazine }, ChamberSeen { round, spent }, ModeChanged { mode }, Refused { why }, Enemy { who, at, did }, Lobbed { who, from, to, flies }, Burst { who, at }, Wounded { who, at, wound, weak, how }, Crossfire { who, by, at, wound }, SightSet { setting }, Ranged { metres }, Hurt { by, from, how, wound }, Hobbled { wound }, Fell { wound }, Treated, WaveComes { number }, BossComes { who, again }, PortalOpened, PortalCloses, PortalClosed, FloodComes, Escaped, Pinned { kind }, Unpinned { kind }, Cooks { kind }, Thrown { kind, is_far }, GrenadeChosen { kind, left }, Beneath { is_under }, Bounced { what, at, speed, surface }, Rolled { what, at, speed, surface }, Exploded { by, what, at }, Traced { round, from, to } });
wire!(
    enum By {
        Enemy(who),
        Player(who),
    }
);
wire!(enum Did { Noticed, Stepped { surface }, WoundUp, Swung, Fired, Sprayed, Braced, Charged, Crashed, Died, Signalled, Called, Quaked, Reared, Stamped, Leaked, Pinned, Threw, Levelled, Launched, Scared, Knelt, Rammed, Fumbled });
wire!(
    enum Harm {
        Blow,
        Shot,
        Fire,
        Blast,
        Splinter,
        Walking,
        Quake,
    }
);
wire!(
    enum Why {
        NoWeapon,
        Incomplete,
        OnSafe,
        NoRoom,
        Empty,
        NoMagazine,
        SlideBack,
        Reloading,
        Full,
        NoSpare,
        NoShells,
        NoGrenades,
        NoLauncher,
        NothingToSet,
        NothingToFold,
        Lying,
    }
);
wire!(struct Kick { up, right });
wire!(
    enum Pace {
        Sneaks,
        Walks,
        Runs,
    }
);
