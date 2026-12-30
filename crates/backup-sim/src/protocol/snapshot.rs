use crate::enemies::Enemy;
use crate::explosives::{Live, MOST_LIVE};
use crate::party::Party;
use crate::raid::{FLYING, MOST_PORTALS, Portal, Returns, Volley};
use crate::utils::vec3::Vec3;

/// How many enemies there can be in a raid, with the bodies of those who came before.
pub const MOST_ENEMIES: usize = 240;

/// Everything about a moment in the raid that can be seen from outside.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Snapshot {
    pub step: u64,
    /// Everybody who is in it together. In a raid alone that is `players[0]`.
    pub players: Party,
    /// Each keeps its place, by which events call it.
    pub enemies: [Option<Enemy>; MOST_ENEMIES],
    /// How many waves are over, and how many steps ago this one began.
    pub wave: u8,
    pub wave_since: u32,
    /// How many the players still have to kill in this wave together, if it is over by that.
    pub kills_left: Option<u16>,
    /// How often the boss has come, if there is one.
    pub returns: Option<Returns>,
    /// The ways out, while they are open: one, or several that open and close together.
    pub portals: [Option<Portal>; MOST_PORTALS],
    /// Shots that have not arrived yet.
    /// Each player has places of their own for them, [`Volley::by`] says which.
    pub flying: [Option<Volley>; FLYING],
    /// Grenades and rounds that will go off, wherever they fly or lie.
    pub live: [Option<Live>; MOST_LIVE],
}

impl Snapshot {
    /// Whether there is a way out at the moment.
    pub fn is_open(&self) -> bool {
        self.portals.iter().any(Option::is_some)
    }

    /// The number of the nearest body that this player can search from where they are, and how far
    /// away it is.
    pub fn body_near(&self, who: u8, within: f32) -> Option<(u8, f32)> {
        let from = self.players.get(who)?.player.position;
        let bodies = (0u8..).zip(&self.enemies);
        let bodies = bodies.filter_map(|(who, one)| Some((who, one.as_ref()?)));
        let bodies = bodies.filter(|(_, one)| one.is_searchable());
        let away = bodies.map(|(who, one)| (who, (one.position - from).length()));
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
            players,
            enemies,
            wave,
            wave_since,
            kills_left,
            returns,
            portals,
            flying,
            live,
        } = self;
        let little = |numbers: u32| numbers.to_le_bytes();
        let first = &players[0];
        let others = || players.iter().skip(1);
        let bodies = others().map(|(_, member)| &member.player);
        let enemies = enemies.iter().flatten().flat_map(Enemy::numbers);
        let portals = portals.iter().flatten().flat_map(Portal::numbers);
        let flying = flying.iter().flatten().flat_map(Volley::numbers);
        let live = live.iter().flatten().flat_map(Live::numbers);
        let trails = players
            .iter()
            .flat_map(|(_, member)| member.trail.numbers());
        let rest = enemies
            .chain(portals)
            .chain(flying)
            .chain(live)
            .chain(trails);
        step.to_le_bytes()
            .into_iter()
            .chain(first.where_it_is())
            .chain([*wave])
            .chain(wave_since.to_le_bytes())
            .chain(kills_left.iter().flat_map(|left| left.to_le_bytes()))
            .chain(returns.iter().flat_map(|returns| returns.bytes()))
            .chain(first.how_it_is())
            .chain(rest.flat_map(little))
            .chain(bodies.flat_map(|body| body.where_it_is().chain(body.how_it_is())))
            .chain(players.more_numbers().flat_map(little))
            .fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
                (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
            })
    }
}
