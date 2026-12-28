//! One player of a party: their body, and what has become of them.

use crate::enemies::Trail;
use crate::player::Player;
use crate::protocol::Command;
use crate::wire::wire;

/// If no command of somebody arrives, they go on with the last one for so many steps, a quarter of a
/// second. After that they let go of every key.
pub const HOLDS_ON: u16 = 15;

/// How somebody has left a raid alive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Out {
    /// Through a way out.
    Escaped,
    /// They gave up, or never came back.
    GaveUp,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Member {
    pub player: Player,
    /// What they want: where they look, and what they hold.
    pub wants: Command,
    /// For how many steps nothing has been heard of them.
    pub missed: u16,
    /// They have left.
    pub out: Option<Out>,
    /// Where they have gone, if there is anybody who follows that.
    pub(crate) trail: Trail,
}

impl Member {
    pub(crate) fn new(player: Player) -> Self {
        Self {
            player,
            wants: Command::default(),
            missed: 0,
            out: None,
            trail: Trail::default(),
        }
    }

    /// Whether they are neither dead nor gone.
    pub fn is_there(&self) -> bool {
        self.out.is_none() && !self.player.health.is_dead()
    }

    /// Whether nothing has been heard of them for so long that they only stand there.
    pub fn is_away(&self) -> bool {
        self.missed > HOLDS_ON
    }

    pub(crate) fn is_late(&self) -> bool {
        self.missed > 0
    }

    /// What they do in this step, with the command for it if there is one.
    pub(crate) fn hear(&mut self, command: Option<&Command>) -> Command {
        if let Some(command) = command {
            (self.wants, self.missed) = (*command, 0);
            return self.wants;
        }
        self.missed = self.missed.saturating_add(1);
        // Those are done once for each command, and not held.
        (self.wants.turn, self.wants.elevate) = (0, 0);
        if self.is_away() {
            let Command {
                yaw,
                pitch,
                posture,
                light,
                weapon,
                ..
            } = self.wants;
            self.wants = Command {
                yaw,
                pitch,
                posture,
                light,
                weapon,
                ..Command::default()
            };
        }
        self.wants
    }

    /// The same without where they have gone, which nobody is told.
    pub(crate) fn as_known(&self) -> Self {
        Self {
            trail: Trail::default(),
            ..*self
        }
    }

    /// The same as others get to know them, who only see them.
    pub(crate) fn as_seen(&self) -> Self {
        Self {
            player: self.player.as_seen(),
            ..self.as_known()
        }
    }

    /// Everything about them as numbers but for the body and its trail.
    pub(crate) fn numbers(&self) -> impl Iterator<Item = u32> + use<> {
        let Self {
            player: _,
            wants,
            missed,
            out,
            trail: _,
        } = *self;
        let out = match out {
            None => 0,
            Some(Out::Escaped) => 1,
            Some(Out::GaveUp) => 2,
        };
        let more = [u32::from(missed), out].into_iter();
        wants.numbers().into_iter().chain(more)
    }
}

wire!(
    enum Out {
        Escaped,
        GaveUp,
    }
);
wire!(struct Member { player, wants, missed, out } but { trail });
