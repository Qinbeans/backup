//! A raid: a level, who is in it, and time passing one step after another.

mod portal;
mod shooting;

use crate::enemies::{Around, Enemy, Kind};
use crate::health::Limb;
use crate::level::{Level, Paths};
use crate::player::{BODY, Loadout, Player};
use crate::protocol::{Command, Event, MOST_ENEMIES, Snapshot};
use crate::utils::angle::Turn;
use crate::utils::vec3::Vec3;
pub use portal::{HIGH as PORTAL_HIGH, Portal, WIDE as PORTAL_WIDE};

#[derive(Clone, Debug)]
pub struct Raid {
    level: Level,
    seed: u64,
    state: Snapshot,
    /// For each enemy the ways it can go.
    paths: Vec<Paths>,
    /// Who comes for those that stay, and nobody until everybody else is dead.
    swarm: Vec<Kind>,
    /// How many there were to begin with. Their bodies stay.
    first: usize,
}

impl Raid {
    /// All chance in it comes from `seed`.
    pub fn new(level: Level, seed: u64, loadout: &Loadout) -> Self {
        let player = Player::new(&level, loadout);
        Self {
            level,
            seed,
            state: Snapshot {
                step: 0,
                player,
                enemies: [None; MOST_ENEMIES],
                portal: None,
            },
            paths: Vec::new(),
            swarm: Vec::new(),
            first: 0,
        }
    }

    /// With one more enemy, of this kind, somewhere in it.
    ///
    /// # Panics
    /// If there are too many.
    pub fn with_enemy(mut self, kind: Kind) -> Self {
        let paths = Paths::new(&self.level, kind.body, self.level.spawn.y);
        self.state.enemies[self.first] = self.somewhere(kind, &paths, self.first, self.level.spawn);
        self.paths.push(paths);
        self.first += 1;
        self
    }

    /// The same, but at a certain place, looking a certain way.
    pub fn with_enemy_at(self, kind: Kind, at: Vec3, facing: Turn) -> Self {
        let mut raid = self.with_enemy(kind);
        let last = raid.first - 1;
        raid.state.enemies[last] = Some(Enemy::new(kind, at, facing).numbered(last as u8));
        raid
    }

    /// Of these kinds are the ones that come for whoever stays when a portal is open. One
    /// opens once everybody else is dead.
    pub fn with_swarm(mut self, kinds: Vec<Kind>) -> Self {
        self.swarm = kinds;
        self
    }

    /// The kind that comes at a place among the enemies, once the swarm does.
    pub fn swarm_at(&self, number: usize) -> Option<&Kind> {
        let number = number.checked_sub(self.first)?;
        self.swarm.get(number % self.swarm.len().max(1))
    }

    fn somewhere(&self, kind: Kind, paths: &Paths, number: usize, from: Vec3) -> Option<Enemy> {
        // Not where another is. After a few tries it does not matter.
        let is_free = |at: Vec3| {
            let mut others = self.state.enemies.iter().flatten();
            others.all(|other| other.is_dead() || (other.position - at).length() > 1.5)
        };
        let seed = self.seed ^ (number as u64) << 24 ^ self.state.step << 32;
        let mut tries =
            (0..8).filter_map(|i| Enemy::somewhere(kind, &self.level, paths, from, seed ^ i << 16));
        let first = tries.next()?;
        let found = match is_free(first.position) {
            true => first,
            false => tries.find(|enemy| is_free(enemy.position)).unwrap_or(first),
        };
        Some(found.numbered(number as u8))
    }

    pub fn level(&self) -> &Level {
        &self.level
    }

    pub fn snapshot(&self) -> Snapshot {
        self.state
    }

    /// Let one step pass, and return what happened in it. For the dead only time passes.
    pub fn step(&mut self, command: &Command) -> Vec<Event> {
        let mut events = Vec::new();
        self.state.step += 1;
        if self.is_over() {
            return events;
        }
        let Snapshot {
            step,
            player,
            enemies,
            portal: _,
        } = &mut self.state;
        if !player.health.is_dead() {
            let shot = player.hands.step(command, &mut events);
            player.walk(&self.level, command, &mut events);
            for enemy in enemies.iter().flatten().filter(|enemy| !enemy.is_dead()) {
                let apart = BODY.half_width + enemy.kind().body.half_width;
                player.make_way(&self.level, enemy.position, apart);
            }
            player.lean(&self.level, command);
            if let Some(shot) = shot {
                let eye = player.eye();
                let fired = shooting::fire(&self.level, self.seed, shot, eye, command, enemies);
                events.extend(fired);
            }
        }
        for (i, enemy) in enemies.iter_mut().enumerate() {
            // The swarm goes the ways of the others.
            let paths = self.paths.get(i).or(self.paths.first());
            let (Some(enemy), Some(paths)) = (enemy, paths) else {
                continue;
            };
            let around = Around {
                level: &self.level,
                paths,
                seed: self.seed,
                step: *step,
            };
            if let Some(blow) = enemy.step(&around, player, &mut events) {
                let wound = player.health.hurt(blow.limb, blow.damage);
                let from = enemy.position;
                events.push(Event::Hurt { from, wound });
            }
        }
        for i in 1..enemies.len() {
            let (others, rest) = enemies.split_at_mut(i);
            if let Some(enemy) = &mut rest[0] {
                for other in others.iter().flatten() {
                    enemy.keep_apart(&self.level, other);
                }
            }
        }
        self.way_out(&mut events);
        events
    }

    /// The player has found this beside what they brought, and has it from now on. Weapons
    /// stay as they are.
    pub fn find(&mut self, found: &Loadout) {
        let player = &mut self.state.player;
        player.hands.find(found);
        for (limb, armour) in Limb::ALL.into_iter().zip(found.armour) {
            if armour.holds > 0 {
                player.health.wear(limb, armour);
            }
        }
    }

    /// Whether the player is gone, and nothing happens any more.
    pub fn is_over(&self) -> bool {
        self.state.portal.is_some_and(|portal| portal.is_taken)
    }

    /// The portal, and the swarm.
    fn way_out(&mut self, events: &mut Vec<Event>) {
        let player = self.state.player.position;
        let is_dead = self.state.player.health.is_dead();
        let Some(portal) = &mut self.state.portal else {
            let first = &self.state.enemies[..self.first];
            let done = |enemy: &Enemy| enemy.is_dead() && enemy.since >= portal::OPENS;
            if self.swarm.is_empty() || is_dead || !first.iter().flatten().all(done) {
                return;
            }
            if let Some(paths) = self.paths.first() {
                self.state.portal = Portal::open(&self.level, paths, player, self.seed);
                events.extend(self.state.portal.map(|_| Event::PortalOpened));
            }
            return;
        };
        portal.since += 1;
        if !is_dead && portal.takes(player) {
            portal.is_taken = true;
            events.push(Event::Escaped);
            return;
        }
        let Some(late) = portal.since.checked_sub(portal::PATIENCE) else {
            return;
        };
        if late == 0 {
            events.push(Event::SwarmComes);
        }
        if late % portal::NEXT_COMES == 0 && !is_dead {
            let lies = |enemy: &Enemy| enemy.is_dead() && enemy.since >= portal::OPENS;
            let mut places = self.first..MOST_ENEMIES;
            let free = places.find(|i| self.state.enemies[*i].as_ref().is_none_or(lies));
            if let (Some(i), Some(paths)) = (free, self.paths.first())
                && let Some(kind) = self.swarm_at(i)
            {
                let one = self.somewhere(*kind, paths, i, player);
                self.state.enemies[i] = one.map(Enemy::of_swarm);
            }
        }
    }
}
