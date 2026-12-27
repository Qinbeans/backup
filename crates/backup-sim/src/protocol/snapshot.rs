use crate::player::Player;

/// Everything about a moment in the raid that can be seen from outside.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Snapshot {
    pub step: u64,
    pub player: Player,
}

impl Snapshot {
    /// A number that differs when anything does, down to the last bit, to compare two
    /// runs of the same raid by. It is FNV-1a.
    pub fn checksum(&self) -> u64 {
        let Self { step, player } = self;
        let Player {
            position,
            velocity,
            walked,
            touching,
            hands,
        } = player;
        let floats = [
            position.x, position.y, position.z, velocity.x, velocity.y, velocity.z, *walked,
        ];
        step.to_le_bytes()
            .into_iter()
            .chain(floats.into_iter().flat_map(|f| f.to_bits().to_le_bytes()))
            .chain([u8::from(*touching), hands.out])
            .chain(hands.raised.to_le_bytes())
            .chain(hands.aimed.to_le_bytes())
            .fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
                (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
            })
    }
}
