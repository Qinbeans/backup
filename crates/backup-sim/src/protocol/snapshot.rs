use crate::enemies::{Enemy, Trail};
use crate::player::{Player, Treating};
use crate::raid::{FLYING, MOST_PORTALS, Portal, Volley};
use crate::utils::vec3::Vec3;

/// How many enemies there can be in a raid, with the bodies of those who came before.
pub const MOST_ENEMIES: usize = 200;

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
    /// How many the player still has to kill in this wave, if it is over by that.
    pub kills_left: Option<u16>,
    /// The ways out, while they are open: one, or several that open and close together.
    pub portals: [Option<Portal>; MOST_PORTALS],
    /// Shots that have not arrived yet.
    pub flying: [Option<Volley>; FLYING],
    /// Where the player has gone, if there is anybody who follows that.
    pub(crate) trail: Trail,
}

impl Snapshot {
    /// Whether there is a way out at the moment.
    pub fn is_open(&self) -> bool {
        self.portals.iter().any(Option::is_some)
    }

    /// The number of the nearest body that the player can search from where they are, and how far
    /// away it is.
    pub fn body_near(&self, within: f32) -> Option<(u8, f32)> {
        let bodies = (0u8..).zip(&self.enemies);
        let bodies = bodies.filter_map(|(who, one)| Some((who, one.as_ref()?)));
        let bodies = bodies.filter(|(_, one)| one.is_searchable());
        let away = bodies.map(|(who, one)| (who, (one.position - self.player.position).length()));
        let near = away.filter(|(_, away)| *away < within);
        near.min_by(|(_, a), (_, b)| a.total_cmp(b))
    }

    /// The way out that is the nearest to a place, as the crow flies.
    pub fn nearest_portal(&self, to: Vec3) -> Option<&Portal> {
        let away = |portal: &Portal| (portal.position - to).length();
        let all = self.portals.iter().flatten();
        all.min_by(|a, b| away(a).total_cmp(&away(b)))
    }

    /// A number that differs when anything does, down to the last bit, to compare two
    /// runs of the same raid by. It is FNV-1a.
    pub fn checksum(&self) -> u64 {
        let Self {
            step,
            player,
            enemies,
            wave,
            wave_since,
            kills_left,
            portals,
            flying,
            trail,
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
        let portals = portals.iter().flatten().flat_map(Portal::numbers);
        let flying = flying.iter().flatten().flat_map(Volley::numbers);
        step.to_le_bytes()
            .into_iter()
            .chain(floats.flat_map(|f| f.to_bits().to_le_bytes()))
            .chain([u8::from(*touching), u8::from(*stands), *wave])
            .chain(wave_since.to_le_bytes())
            .chain(kills_left.iter().flat_map(|left| left.to_le_bytes()))
            .chain(stats.all())
            .chain(grams.to_le_bytes())
            .chain(running.numbers().into_iter().flat_map(u32::to_le_bytes))
            .chain(hands.numbers().flat_map(u32::to_le_bytes))
            .chain(health.numbers().flat_map(u32::to_le_bytes))
            .chain(injuries.numbers().into_iter().flat_map(u32::to_le_bytes))
            .chain(treating.flat_map(u32::to_le_bytes))
            .chain(
                enemies
                    .chain(portals)
                    .chain(flying)
                    .chain(trail.numbers())
                    .flat_map(u32::to_le_bytes),
            )
            .fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
                (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
            })
    }
}
