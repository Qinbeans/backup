use crate::enemies::Enemy;
use crate::player::{Player, Treating};
use crate::raid::{FLYING, Portal, Volley};

/// How many enemies there can be in a raid, with the bodies of those who came before.
pub const MOST_ENEMIES: usize = 120;

/// Everything about a moment in the raid that can be seen from outside.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Snapshot {
    pub step: u64,
    pub player: Player,
    /// Each keeps its place, by which events call it.
    pub enemies: [Option<Enemy>; MOST_ENEMIES],
    /// How many waves are over, and how many steps ago this one began.
    pub wave: u8,
    pub wave_since: u32,
    /// The way out, while it is open.
    pub portal: Option<Portal>,
    /// Shots that have not arrived yet.
    pub flying: [Option<Volley>; FLYING],
}

impl Snapshot {
    /// A number that differs when anything does, down to the last bit, to compare two
    /// runs of the same raid by. It is FNV-1a.
    pub fn checksum(&self) -> u64 {
        let Self {
            step,
            player,
            enemies,
            wave,
            wave_since,
            portal,
            flying,
        } = self;
        let Player {
            position,
            velocity,
            rising,
            stands,
            walked,
            touching,
            eyes,
            lifted,
            leaning,
            running,
            hands,
            health,
            injuries,
            treating,
            stats,
            grams,
        } = player;
        let floats = [
            position.x, position.y, position.z, velocity.x, velocity.y, velocity.z, *walked,
            *rising, *eyes, *lifted,
        ];
        let floats = floats.into_iter().chain(leaning.numbers());
        let enemies = enemies.iter().flatten().flat_map(Enemy::numbers);
        let treating = treating.iter().flat_map(Treating::numbers);
        let portal = portal.iter().flat_map(Portal::numbers);
        let flying = flying.iter().flatten().flat_map(Volley::numbers);
        step.to_le_bytes()
            .into_iter()
            .chain(floats.flat_map(|f| f.to_bits().to_le_bytes()))
            .chain([u8::from(*touching), u8::from(*stands), *wave])
            .chain(wave_since.to_le_bytes())
            .chain(stats.all())
            .chain(grams.to_le_bytes())
            .chain(running.numbers().into_iter().flat_map(u32::to_le_bytes))
            .chain(hands.numbers().flat_map(u32::to_le_bytes))
            .chain(health.numbers().flat_map(u32::to_le_bytes))
            .chain(injuries.numbers().into_iter().flat_map(u32::to_le_bytes))
            .chain(treating.flat_map(u32::to_le_bytes))
            .chain(
                enemies
                    .chain(portal)
                    .chain(flying)
                    .flat_map(u32::to_le_bytes),
            )
            .fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
                (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
            })
    }
}
