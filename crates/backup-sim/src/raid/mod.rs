//! A raid: a level, who is in it, and time passing one step after another.

mod portal;
mod roamers;
mod shooting;
mod striking;
mod waves;

use std::thread;

use crate::enemies::{Around, Blow, Enemy, Foe, Friends, Kind, Trail};
use crate::health::{Armour, Health, Limb, Medicine, Side};
use crate::level::collision::Body;
use crate::level::{Level, Paths};
use crate::player::{BODY, KINDS, Loaded, Loadout, Magazine, Player, Treating, Weapon};
use crate::protocol::{Command, Event, MOST_ENEMIES, Snapshot};
use crate::utils::angle::Turn;
use crate::utils::rng::Rng;
use crate::utils::vec3::Vec3;
pub use portal::{
    HIGH as PORTAL_HIGH, MOST_PORTALS, Portal, WARNS as PORTAL_WARNS, WIDE as PORTAL_WIDE, WaysOut,
};
pub use roamers::{Roamer, Roamers};
pub use shooting::{FLYING, Flight, Volley, ZERO, ahead};
pub use waves::{Flood, Hunt, MOST_OF_FLOOD, Wave};

/// How much further a shot can be off for whoever fires it in a jump: 3 degrees.
const IN_THE_AIR: u16 = 546;

#[derive(Clone, Debug)]
pub struct Raid {
    level: Level,
    seed: u64,
    /// On the heap: it is large, and a raid is handed on often before it begins.
    state: Box<Snapshot>,
    /// The ways that each size of body can go.
    paths: Vec<(Body, Paths)>,
    /// Their enemies have the first numbers, one wave after another. The bodies stay.
    waves: Vec<Wave>,
    /// Those after them are for the flood. If nobody is in it, no way out opens either.
    flood: Flood,
    /// How many ways out open at a time, and for how long.
    ways_out: WaysOut,
    /// Those after the flood, who hunt all the time.
    roamers: Roamers,
    /// Steps before the first wave.
    quiet: u32,
    /// How many have had each number so far.
    came: [u16; MOST_ENEMIES],
}

/// If somebody of another faction is as near to the player as this, in metres, it matters from where
/// an enemy comes. So many places are thought of then.
const SIDED: f32 = 150.0;
const SIDES: u64 = 4;
/// So many of a hundred who come in a wave go for another faction first, if one is there.
const AGAINST: u32 = 60;

impl Raid {
    /// All chance in it comes from `seed`.
    pub fn new(level: Level, seed: u64, loadout: &Loadout) -> Self {
        let player = Player::new(&level, loadout);
        Self {
            level,
            seed,
            state: Box::new(Snapshot {
                step: 0,
                player,
                enemies: [None; MOST_ENEMIES],
                wave: 0,
                wave_since: 0,
                kills_left: None,
                portals: [None; MOST_PORTALS],
                flying: [None; FLYING],
                trail: Trail::default(),
            }),
            paths: Vec::new(),
            waves: Vec::new(),
            flood: Flood::default(),
            ways_out: WaysOut::default(),
            roamers: Roamers::default(),
            quiet: 0,
            came: [0; MOST_ENEMIES],
        }
    }

    /// With one more enemy, of this kind, somewhere in it from the beginning.
    ///
    /// # Panics
    /// If there are too many, or if there are waves.
    pub fn with_enemy(mut self, kind: Kind) -> Self {
        self.know_ways([kind.body]);
        let number = self.in_waves();
        let one = self.somewhere(kind, number, self.level.spawn);
        self.put(number, one);
        match &mut self.waves[..] {
            [] => self.waves.push(Wave::at_once(vec![kind])),
            [first] => {
                first.who.push(kind);
                first.together += 1;
            }
            _ => panic!("there are waves already"),
        }
        self
    }

    /// The same, but at a certain place, looking a certain way.
    pub fn with_enemy_at(self, kind: Kind, at: Vec3, facing: Turn) -> Self {
        let mut raid = self.with_enemy(kind);
        let last = raid.in_waves() - 1;
        raid.state.enemies[last] = Some(Enemy::new(kind, at, facing).numbered(last as u8));
        raid
    }

    /// With enemies who come in waves.
    ///
    /// # Panics
    /// If there are too many.
    pub fn with_waves(mut self, waves: Vec<Wave>) -> Self {
        self.know_ways(
            waves
                .iter()
                .flat_map(|wave| &wave.who)
                .map(|kind| kind.body),
        );
        self.waves.extend(waves);
        assert!(self.in_waves() <= MOST_ENEMIES, "too many enemies");
        self
    }

    /// After each wave a way out opens for so many steps, and after the last one the flood
    /// comes.
    pub fn with_flood(mut self, flood: Flood, stays: u32) -> Self {
        self.know_ways(flood.who.iter().map(|kind| kind.body));
        // The way out is for the player, whoever comes.
        if self.paths.iter().all(|(body, _)| body.height < BODY.height) {
            self.know_ways([BODY]);
        }
        self.flood = flood;
        self.ways_out.stays = stays;
        self
    }

    /// Not one way out opens at a time but from `least` to `most`, at least so many metres from
    /// each other if there is room for that.
    ///
    /// # Panics
    /// If there are none, or too many.
    pub fn with_ways_out(mut self, [least, most]: [usize; 2], apart: f32) -> Self {
        let is_right = 1 <= least && least <= most && most <= MOST_PORTALS;
        assert!(is_right, "{least} to {most} ways out");
        self.ways_out = WaysOut {
            least,
            most,
            apart,
            ..self.ways_out
        };
        self
    }

    /// The player has only so much left of a limb from the beginning, or as much as there is
    /// of it. To try things out with.
    pub fn with_hurt(mut self, limb: Limb, left: u16) -> Self {
        self.state.player.health.left[limb as usize] = left.min(Health::PERSON[limb as usize]);
        self
    }

    /// The same for every enemy who is there already.
    pub fn with_hurt_enemies(mut self, limb: Limb, left: u16) -> Self {
        for enemy in self.state.enemies.iter_mut().flatten() {
            let whole = enemy.kind().health.left(limb);
            enemy.health.left[limb as usize] = left.min(whole);
        }
        self
    }

    /// Put an enemy somewhere else. To try things out with.
    pub fn put_enemy(&mut self, number: usize, at: Vec3) {
        if let Some(enemy) = &mut self.state.enemies[number] {
            enemy.position = at;
        }
    }

    /// How many enemies there are in all waves. Whoever has a number after theirs is of the
    /// flood.
    pub fn in_waves(&self) -> usize {
        self.waves.iter().map(|wave| wave.who.len()).sum()
    }

    /// Learn the ways for bodies like these, for all of them at the same time, as it takes a while
    /// in a large level.
    fn know_ways(&mut self, bodies: impl IntoIterator<Item = Body>) {
        let mut new = Vec::new();
        for body in bodies {
            let is_known = self.paths.iter().any(|(known, _)| *known == body);
            if !is_known && !new.contains(&body) {
                new.push(body);
            }
        }
        let level = &self.level;
        let learned = thread::scope(|scope| {
            let learn = |body| scope.spawn(move || (body, Paths::new(level, body)));
            let working: Vec<_> = new.into_iter().map(learn).collect();
            let done = working.into_iter().map(|one| one.join());
            // A panic there is one here too.
            done.map(|one| one.unwrap_or_else(|why| std::panic::resume_unwind(why)))
                .collect::<Vec<_>>()
        });
        self.paths.extend(learned);
    }

    fn somewhere(&mut self, kind: Kind, number: usize, from: Vec3) -> Option<Enemy> {
        let mut all = self.paths.iter_mut();
        let (_, paths) = all.find(|(body, _)| *body == kind.body)?;
        // Not where another is. After a few tries it does not matter.
        let is_free = |at: Vec3| {
            let mut others = self.state.enemies.iter().flatten();
            others.all(|other| other.is_dead() || (other.position - at).length() > 1.5)
        };
        let seed = self.seed ^ (number as u64) << 24 ^ self.state.step << 32;
        // Each faction comes from somewhere of its own: near its people, and away from the others.
        let off = |at: Vec3, is_own: bool| {
            let all = self.state.enemies.iter().flatten();
            let some = all.filter(|other| {
                let faction = other.kind().faction;
                !other.is_dead() && faction.is_some() && (faction == kind.faction) == is_own
            });
            some.map(|other| (other.position - at).length())
                .min_by(f32::total_cmp)
        };
        let is_sided = kind.faction.is_some() && off(from, false).is_some_and(|off| off < SIDED);
        let (mut first, mut best) = (None, None);
        for i in 0..8 {
            let one = Enemy::somewhere(kind, &self.level, paths, from, seed ^ i << 16)?;
            let at = one.position;
            if is_free(at) {
                let fits = off(at, true).unwrap_or(0.0) - off(at, false).unwrap_or(0.0);
                if best.is_none_or(|(least, _)| fits < least) {
                    best = Some((fits, one));
                }
                if !is_sided || i + 1 >= SIDES {
                    break;
                }
            }
            first = first.or(Some(one));
        }
        let one = best.map(|(_, one)| one).or(first);
        one.map(|one| one.numbered(number as u8))
    }

    /// Whoever comes in a wave looks for the player, or first goes for the nearest one of another
    /// faction. Without that they would hardly meet, as they come from different sides.
    fn sent(&self, one: Enemy) -> Enemy {
        let all = self.state.enemies.iter().flatten();
        let others = all.filter(|other| !other.is_dead() && one.is_against(other));
        let away = |other: &&Enemy| (other.position - one.position).length();
        let nearest = others.min_by(|a, b| away(a).total_cmp(&away(b)));
        let own = u64::from(one.number()) << 40;
        let mut rng =
            Rng::new(Rng::new(self.seed ^ 0x5349_4445).next_u64() ^ self.state.step ^ own);
        match nearest {
            Some(other) if rng.below(100) < AGAINST => one.sent_against(other),
            _ => one,
        }
    }

    /// Somebody new has this number from now on.
    fn put(&mut self, number: usize, enemy: Option<Enemy>) {
        let came = &mut self.came[number];
        self.state.enemies[number] = enemy.map(|one| one.after(*came));
        *came = came.saturating_add(u16::from(enemy.is_some()));
    }

    pub fn level(&self) -> &Level {
        &self.level
    }

    /// Where something that goes straight on from here in this direction, which is one long,
    /// meets a wall or somebody.
    pub fn first_met(&self, from: Vec3, direction: Vec3) -> Vec3 {
        let wall = (self.level.first_hit(from, direction).at - from).length();
        let enemies = self.state.enemies.iter().flatten();
        let met = enemies.filter_map(|enemy| enemy.first_hit(from, direction));
        from + direction * met.fold(wall, |near, (away, _)| near.min(away))
    }

    pub fn snapshot(&self) -> Snapshot {
        *self.state
    }

    /// The same, to look at without a copy of it.
    pub fn state(&self) -> &Snapshot {
        &self.state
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
            flying,
            trail,
            ..
        } = &mut *self.state;
        if !player.health.is_dead() {
            let mut command = *command;
            if let Some(treating) = &mut player.treating {
                treating.done += 1;
                // There is no hand left for anything else.
                command = Command {
                    sprint: false,
                    jump: false,
                    aiming: false,
                    fire: false,
                    mode: false,
                    reload: false,
                    look_over: false,
                    count: false,
                    chamber: false,
                    adjust: false,
                    turn: 0,
                    fold: false,
                    strike: false,
                    weapon: player.hands.out(),
                    ..command
                };
                if treating.done >= treating.medicine.takes {
                    player.health.heal(&treating.medicine);
                    player.treating = None;
                    events.push(Event::Treated);
                }
            }
            let command = &command;
            player.suffer();
            player.take_posture(&self.level, command.posture);
            let jumps = player.run(command);
            let ahead = shooting::ahead(command.yaw, command.pitch);
            let wall = self.level.first_hit(player.eye(), ahead).at;
            player.hands.fit_into((wall - player.eye()).length());
            player.gather_strength();
            let shot = player.hands.step(command, &mut events);
            if let Some(breath) = player.hands.strained() {
                player.running.uses(breath);
            }
            player.walk(&self.level, command, jumps, &mut events);
            for enemy in enemies.iter().flatten().filter(|enemy| !enemy.is_dead()) {
                let apart = BODY.half_width + enemy.kind().body.half_width;
                player.make_way(&self.level, enemy.position, apart);
            }
            let leans = !player.running.sprints;
            let lean = if leans { command.lean } else { 0 };
            player.lean(&self.level, &Command { lean, ..*command });
            if let Some(strike) = player.hands.strike() {
                let eye = player.eye();
                striking::land(&self.level, enemies, eye, command, strike, &mut events);
            }
            if let Some(mut shot) = shot {
                shot.steady(player.steadies());
                if !player.stands {
                    shot.spread += IN_THE_AIR;
                }
                let command = player.points(command);
                let (fired, volley) = shooting::fire(self.seed, shot, player.eye(), &command);
                events.push(fired);
                shooting::launch(flying, volley);
            }
        }
        if !self.roamers.who.is_empty() {
            trail.lay(&self.level, player, *step);
        }
        // What has been fired flies on, whatever becomes of whoever fired it.
        shooting::fly(&self.level, flying, enemies, &mut events);
        for i in 0..enemies.len() {
            // Out of the way while it acts, as it may hit any of the others.
            let Some(mut enemy) = enemies[i].take() else {
                continue;
            };
            let mut ways = self.paths.iter_mut();
            let ways = ways.find(|(body, _)| *body == enemy.kind().body);
            let (mut blow, mut struck) = (None, Vec::new());
            if let Some((_, paths)) = ways {
                let mut around = Around {
                    level: &self.level,
                    paths,
                    friends: Friends {
                        all: &enemies[..],
                        struck,
                    },
                    trail,
                    seed: self.seed,
                    step: *step,
                };
                blow = enemy.step(&mut around, player, &mut events);
                struck = around.friends.struck;
            }
            for one in struck {
                one.land(&enemy, enemies, &mut events);
            }
            if let Some((Foe::Enemy { who, .. }, blow)) = blow {
                if let Some(other) = &mut enemies[usize::from(who)] {
                    blow.land(&enemy, other, &mut events);
                }
            }
            enemies[i] = Some(enemy);
            if let Some((Foe::Player, blow)) = blow {
                let Blow {
                    region,
                    chance,
                    damage,
                    penetration,
                    how,
                } = blow;
                let (who, from) = (enemy.number(), enemy.position);
                let direction = player.position - from;
                let side = Side::hit(direction, command.yaw);
                let limb = region.hit(direction, command.yaw, chance);
                let wound = player.health.hurt(limb, side, damage, penetration);
                events.push(Event::Hurt {
                    who,
                    from,
                    how,
                    wound,
                });
            }
        }
        for i in 1..enemies.len() {
            let (others, rest) = enemies.split_at_mut(i);
            if let Some(enemy) = rest[0].as_mut().filter(|enemy| !enemy.is_dead()) {
                for other in others.iter().flatten() {
                    enemy.keep_apart(&self.level, other);
                }
            }
        }
        self.go_on(&mut events);
        events
    }

    /// The player wears this armour from now on, by limb, and these plates in front and behind.
    pub fn wear(&mut self, armour: [Armour; 4], plates: [Armour; 2]) {
        let health = &mut self.state.player.health;
        (health.armour, health.plates) = (armour, plates);
    }

    /// The player has these magazines and loose rounds in the backpack from now on, and these
    /// in the weapons that take any.
    pub fn restock(
        &mut self,
        magazines: impl IntoIterator<Item = Magazine>,
        shells: [u16; KINDS],
        inside: [Option<Magazine>; 2],
    ) {
        let hands = &mut self.state.player.hands;
        hands.restock(magazines, shells, inside);
    }

    /// The player has this weapon in one of the two places from now on, or none there.
    pub fn carry(&mut self, place: u8, carried: Option<(Weapon, Loaded)>) {
        let player = &mut self.state.player;
        let carried = carried.map(|(weapon, loaded)| (player.stats.handle(weapon), loaded));
        player.hands.carry(place, carried);
    }

    /// What everything the player has with them weighs from now on.
    pub fn burden(&mut self, grams: u32) {
        self.state.player.grams = grams;
    }

    /// The player begins to use this, which is used up from now on. Returns whether they do:
    /// not if it would not help, or while they are at it already.
    pub fn treat(&mut self, medicine: Medicine) -> bool {
        let is_over = self.is_over();
        let player = &mut self.state.player;
        let begins = !is_over && player.treating.is_none() && player.health.is_helped(&medicine);
        if begins {
            player.treating = Some(Treating { medicine, done: 0 });
        }
        begins
    }

    /// Whether the player is gone, and nothing happens any more.
    pub fn is_over(&self) -> bool {
        let mut open = self.state.portals.iter().flatten();
        open.any(|portal| portal.is_taken)
    }

    /// The way out, and whoever comes next.
    fn go_on(&mut self, events: &mut Vec<Event>) {
        // For the dead nothing more happens.
        if self.state.player.health.is_dead() {
            return;
        }
        self.renew_roamers();
        let player = self.state.player.position;
        // They all open and close at the same time.
        let mut left = None;
        for portal in self.state.portals.iter_mut().flatten() {
            portal.since += 1;
            portal.left = portal.left.saturating_sub(1);
            left = Some(portal.left);
            if portal.takes(player) {
                portal.is_taken = true;
                events.push(Event::Escaped);
                return;
            }
        }
        if let Some(left) = left {
            if left == portal::WARNS {
                events.push(Event::PortalCloses);
            } else if left == 0 {
                self.state.portals = [None; MOST_PORTALS];
                self.state.wave += 1;
                self.state.wave_since = 0;
                events.push(Event::PortalClosed);
            }
            return;
        }
        if self.state.step <= u64::from(self.quiet) {
            return;
        }
        let number = usize::from(self.state.wave);
        let since = self.state.wave_since;
        self.state.wave_since += 1;
        let Some(wave) = self.waves.get(number) else {
            return self.pour_in(since, events);
        };
        if since == 0 {
            let number = self.state.wave + 1;
            events.push(Event::WaveComes { number });
        }
        if wave.hunt.is_some() {
            if self.hunt_on(number, since, events) {
                self.open_ways(events);
            }
            return;
        }
        let first: usize = self.waves[..number].iter().map(|w| w.who.len()).sum();
        let (all, come) = (wave.who.len(), wave.come(since));
        let is_late = since >= wave.lasts;
        let new: Vec<_> = (first..).zip(wave.who[..come].iter().copied()).collect();
        for (i, kind) in new {
            if self.state.enemies[i].is_none() {
                let one = self.somewhere(kind, i, player);
                let one = one.map(|one| self.sent(one));
                self.put(i, one);
            }
        }
        // Also of the waves before it, if somebody is left of them.
        let done = |enemy: &Enemy| enemy.is_dead() && enemy.since >= portal::OPENS;
        // Whoever hunts is not of any wave.
        let enemies = self.state.enemies.iter().enumerate();
        let enemies = enemies.filter(|(number, _)| !self.roamers.has(*number));
        let mut enemies = enemies.filter_map(|(_, one)| one.as_ref());
        let is_over = is_late || (come == all && enemies.all(done));
        if is_over {
            self.open_ways(events);
        }
    }

    /// The wave is over: the player can leave.
    fn open_ways(&mut self, events: &mut Vec<Event>) {
        if self.flood.who.is_empty() {
            return;
        }
        let player = self.state.player.position;
        let seed = self.seed ^ u64::from(self.state.wave) << 48;
        // Where one body can go that is not small, there is room for another.
        let stands = |(body, _): &&mut (Body, Paths)| body.height >= BODY.height;
        if let Some((_, paths)) = self.paths.iter_mut().find(stands) {
            self.state.portals = Portal::open(&self.level, paths, player, self.ways_out, seed);
            if self.state.portals[0].is_some() {
                self.state.kills_left = None;
                events.push(Event::PortalOpened);
            }
        }
    }

    /// One more of the flood, if there is room for it.
    fn pour_in(&mut self, since: u32, events: &mut Vec<Event>) {
        if self.flood.who.is_empty() {
            return;
        }
        if since == 0 {
            events.push(Event::FloodComes);
        }
        if since % self.flood.every.max(1) != 0 {
            return;
        }
        let first = self.in_waves();
        let last = MOST_ENEMIES.min(first + MOST_OF_FLOOD);
        let lies = |enemy: &Enemy| enemy.is_dead() && enemy.since >= portal::OPENS;
        let free = (first..last).find(|i| self.state.enemies[*i].as_ref().is_none_or(lies));
        if let Some(i) = free {
            let kind = self.flood.who[(i - first) % self.flood.who.len()];
            let one = self.somewhere(kind, i, self.state.player.position);
            self.put(i, one.map(Enemy::of_flood));
        }
    }
}
