use crate::player::Posture;
use crate::utils::angle::Turn;
use crate::wire::wire;

/// What one player wants during one step.
///
/// Whole numbers only, so that it can be recorded, sent and repeated exactly.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Command {
    /// 1 forward, -1 back.
    pub forward: i8,
    /// 1 to the right, -1 to the left.
    pub right: i8,
    /// Where the player looks: 0 is towards -z, and more is to the right.
    pub yaw: Turn,
    /// How far up they look, from the horizon.
    pub pitch: Turn,
    /// Lean over: 1 to the right, -1 to the left.
    pub lean: i8,
    /// How low to be.
    pub posture: Posture,
    /// Go ahead as fast as one can.
    pub sprint: bool,
    /// The key to jump is held. Each jump takes a new press.
    pub jump: bool,
    /// Bring the eye to the sights.
    pub aiming: bool,
    /// The trigger is held. Each shot takes a new pull, unless the weapon is automatic.
    pub fire: bool,
    /// The key for the next way to fire is held.
    pub mode: bool,
    /// The key to reload is held. A short press reloads, a long one checks what is loaded.
    pub reload: bool,
    /// The key to look the weapon over is held.
    pub look_over: bool,
    /// The key to count what is in the magazine is held.
    pub count: bool,
    /// The key to look into the chamber is held.
    pub chamber: bool,
    /// The key to set the sight in the next way is held.
    pub adjust: bool,
    /// The key to aim with the other sight, the first one or the one at the side, is held.
    pub canted: bool,
    /// The key to swing the magnifier aside, or back, is held.
    pub magnifier: bool,
    /// Set the sight that the eye is at one way further, or one back with -1, and not round
    /// from the last to the first.
    pub turn: i8,
    /// Set the scope that the eye is at for one step further, or for one nearer with -1.
    pub elevate: i8,
    /// The key to fold the stock, or to open it, is held.
    pub fold: bool,
    /// The key to strike with the gun is held. Each strike takes a new press.
    pub strike: bool,
    /// The key to throw a grenade is held: one is taken out and its pin pulled, and it is thrown when the
    /// key is let go.
    pub throw: bool,
    /// The key for the next kind of grenade is held.
    pub choose: bool,
    /// The key to take the launcher under the gun, or the gun itself again, is held.
    pub under: bool,
    /// Whatever shines on the gun is switched on.
    pub light: bool,
    /// Whatever is worn before the eyes to see in the dark is down.
    pub goggles: bool,
    /// The weapon to have out: 0 or 1.
    pub weapon: u8,
}

impl Command {
    /// What it means to somebody who has a hammer in their hands and no gun: the trigger swings it, and
    /// all else that one does with a gun is nothing.
    pub(crate) fn with_a_swing(self) -> Self {
        Self {
            strike: self.strike || self.fire,
            aiming: false,
            fire: false,
            mode: false,
            reload: false,
            look_over: false,
            count: false,
            chamber: false,
            adjust: false,
            canted: false,
            magnifier: false,
            turn: 0,
            elevate: 0,
            fold: false,
            under: false,
            light: false,
            ..self
        }
    }

    /// Everything in it as numbers, to compare it by.
    pub(crate) fn numbers(&self) -> [u32; 3] {
        let Self {
            forward,
            right,
            yaw,
            pitch,
            lean,
            posture,
            sprint,
            jump,
            aiming,
            fire,
            mode,
            reload,
            look_over,
            count,
            chamber,
            adjust,
            canted,
            magnifier,
            turn,
            elevate,
            fold,
            strike,
            throw,
            choose,
            under,
            light,
            goggles,
            weapon,
        } = *self;
        let keys = [
            sprint, jump, aiming, fire, mode, reload, look_over, count, chamber, adjust, fold,
            strike, light, canted, magnifier, goggles, throw, choose, under,
        ];
        let keys = (0..).zip(keys).map(|(bit, held)| u32::from(held) << bit);
        let ways = [forward, right, lean, turn, elevate].map(|way| (way.signum() + 1) as u32);
        let ways = ways.into_iter().fold(0, |all, way| all << 2 | way);
        [
            u32::from(yaw.0) << 16 | u32::from(pitch.0),
            keys.sum(),
            ways << 16 | u32::from(posture as u8) << 8 | u32::from(weapon),
        ]
    }
}

wire!(struct Command { forward, right, yaw, pitch, lean, posture, sprint, jump, aiming, fire, mode, reload, look_over, count, chamber, adjust, canted, magnifier, turn, elevate, fold, strike, throw, choose, under, light, goggles, weapon });
