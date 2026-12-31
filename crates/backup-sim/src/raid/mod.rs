//! A raid: a level, who is in it, and time passing one step after another.

mod bodies;
mod bosses;
mod changing;
mod elites;
mod launching;
mod past;
mod portal;
mod roamers;
mod shooting;
mod shots;
mod stepping;
mod striking;
mod throwing;
mod view;
mod waves;

use std::thread;

use bodies::Bodies;
use past::Past;

use crate::enemies::{Enemy, Kind};
use crate::explosives::MOST_LIVE;
use crate::health::{Health, Limb};
use crate::level::collision::Body;
use crate::level::{Block, Level, Paths};
use crate::party::{MOST_PLAYERS, Out, Party};
use crate::player::{BODY, Loadout, Player};
use crate::protocol::{Event, Events, MOST_ENEMIES, Snapshot};
use crate::time::Time;
use crate::utils::angle::Turn;
use crate::utils::rng::Rng;
use crate::utils::vec3::Vec3;
pub use bosses::{Boss, MOST_GUARDS, Place, Returns};
pub use elites::Elites;
pub use past::MOST_LATE;
pub use portal::{
    HIGH as PORTAL_HIGH, MOST_PORTALS, Portal, WARNS as PORTAL_WARNS, WIDE as PORTAL_WIDE, WaysOut,
};
pub use roamers::{Roamer, Roamers};
pub(crate) use shooting::fire;
pub use shooting::{FLYING, Flight, Volley, ZERO, ahead};
pub(crate) use shots::Leaves;
pub use shots::Shots;
pub use waves::{Flood, Hunt, MOST_OF_FLOOD, Wave};

#[derive(Clone, Debug)]
pub struct Raid {
    level: Level,
    seed: u64,
    /// The time of the day at its first step.
    begins: Time,
    /// Where lamps shine, if it is ever night there.
    lamps: Vec<Vec3>,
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
    /// Those after these come by the time.
    elites: Elites,
    /// Those after these come with some of the waves.
    boss: Boss,
    /// Steps before the first wave.
    quiet: u32,
    /// How many have had each number so far.
    came: [u16; MOST_ENEMIES],
    bodies: Bodies,
    /// How enemies were a moment ago, if somebody plays from far away.
    past: Option<Past>,
}

/// If somebody of another faction is as near to a player as this, in metres, it matters from where
/// an enemy comes. So many places are thought of then.
const SIDED: f32 = 150.0;
const SIDES: u64 = 4;
/// So many of a hundred who come in a wave go for another faction first, if one is there.
const AGAINST: u32 = 60;

impl Raid {
    /// For one player. All chance in it comes from `seed`.
    pub fn new(level: Level, seed: u64, loadout: &Loadout) -> Self {
        let player = Player::new(&level, loadout);
        Self {
            level,
            seed,
            begins: Time::default(),
            lamps: Vec::new(),
            state: Box::new(Snapshot {
                step: 0,
                players: Party::new(player),
                enemies: [None; MOST_ENEMIES],
                wave: 0,
                wave_since: 0,
                kills_left: None,
                returns: None,
                portals: [None; MOST_PORTALS],
                flying: [None; FLYING],
                live: [None; MOST_LIVE],
            }),
            paths: Vec::new(),
            waves: Vec::new(),
            flood: Flood::default(),
            ways_out: WaysOut::default(),
            roamers: Roamers::default(),
            elites: Elites::default(),
            boss: Boss::default(),
            quiet: 0,
            came: [0; MOST_ENEMIES],
            bodies: Bodies::default(),
            past: None,
        }
    }

    /// With one more player beside the first, up to [`MOST_PLAYERS`]. They have numbers in the order in
    /// which they are added. Only before there is anybody else in it.
    ///
    /// # Panics
    /// If there are too many.
    pub fn with_player(mut self, loadout: &Loadout) -> Self {
        let player = Player::new(&self.level, loadout);
        let number = self.state.players.join(&self.level, player);
        assert!(number.is_some(), "more than {MOST_PLAYERS} players");
        self
    }

    /// It begins at this time of the day, and not at noon. In the dark, enemies see less far.
    pub fn with_time(mut self, time: Time) -> Self {
        self.begins = time;
        if self.level.has_sky {
            let lamps = self.level.lamps(Block::shines);
            self.lamps = lamps.into_iter().map(|lamp| lamp.at).collect();
        }
        self
    }

    /// What time it is now.
    pub fn time(&self) -> Time {
        self.begins.later(self.state.step)
    }

    /// With one more enemy, of this kind, somewhere in it from the beginning.
    ///
    /// # Panics
    /// If there are too many, or if there are waves.
    pub fn with_enemy(mut self, kind: Kind) -> Self {
        self.know_ways([kind.body]);
        let number = self.in_waves();
        let whom = self.whom_for(number);
        let one = self.somewhere(kind, number, &whom);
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
        let whom = raid.whom_for(last).first().map_or(0, |(who, _)| *who);
        let one = Enemy::new(kind, at, facing).numbered(last as u8);
        raid.state.enemies[last] = Some(one.sent_for(whom));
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
        // The way out is for the players, whoever comes.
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

    /// With players who may be far away, and see everybody else later than they are: see
    /// [`Raid::sees_late`].
    pub fn from_afar(mut self) -> Self {
        let mut past = Past::new();
        past.keep(self.state.step, &self.state.enemies);
        self.past = Some(past);
        self
    }

    /// From the next step on, this player sees everybody else as they were so many steps ago, up to
    /// [`MOST_LATE`]. What they fire and strike at is then hit where they see it. In a raid that is not
    /// [`Raid::from_afar`] nobody is late.
    pub fn sees_late(&mut self, who: u8, steps: f32) {
        if let Some(past) = &mut self.past {
            past.set_late(who, steps);
        }
    }

    /// The first player has only so much left of a limb from the beginning, or as much as there is
    /// of it. To try things out with.
    pub fn with_hurt(mut self, limb: Limb, left: u16) -> Self {
        self.state.players[0].health.left[limb as usize] = left.min(Health::PERSON[limb as usize]);
        self
    }

    /// What the moves of the enemies who are there already run on is broken. To try things out with.
    pub fn with_broken_coils(mut self) -> Self {
        for one in self.state.enemies.iter_mut().flatten() {
            one.break_coils();
        }
        self
    }

    /// Every enemy who is there already has only so much left of a limb, or as much as there is of it.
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

    /// The same with a player.
    pub fn put_player(&mut self, who: u8, at: Vec3) {
        if let Some(member) = self.state.players.get_mut(who) {
            member.player.position = at;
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

    /// For whom one with this number comes: for everybody who is there in turn, so that nobody of a
    /// party has them all. That is the first of them, and then come the others, with where they are.
    fn whom_for(&self, number: usize) -> Vec<(u8, Vec3)> {
        let living = self.state.players.living();
        let mut all: Vec<_> = living
            .map(|(who, one)| (who, one.player.position))
            .collect();
        if !all.is_empty() {
            let turn = (number + usize::from(self.came[number])) % all.len();
            all.rotate_left(turn);
        }
        all
    }

    fn somewhere(&mut self, kind: Kind, number: usize, whom: &[(u8, Vec3)]) -> Option<Enemy> {
        let (who, from) = *whom.first()?;
        let seen_from: Vec<Vec3> = whom.iter().map(|(_, at)| *at).collect();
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
            let one = Enemy::somewhere(kind, &self.level, paths, &seen_from, seed ^ i << 16)?;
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
        one.map(|one| one.numbered(number as u8).sent_for(who))
    }

    /// Whoever comes in a wave looks for a player, or first goes for the nearest one of another
    /// faction. Without that they would hardly meet, as they come from different sides. It is only
    /// for somebody whom the player at this place can come upon as well.
    fn sent(&self, one: Enemy, player: Vec3) -> Enemy {
        let all = self.state.enemies.iter().flatten();
        let others = all.filter(|other| !other.is_dead() && one.is_against(other));
        let far = self.level.arrivals.far;
        let others = others.filter(|other| (other.position - player).length() <= far);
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
        if enemy.is_some() {
            self.bodies.forget(number);
        }
    }

    pub fn level(&self) -> &Level {
        &self.level
    }

    /// Where something that goes straight on from here in this direction, which is one long,
    /// meets a wall or somebody. It begins at the player `by`, whom it does not meet.
    pub fn first_met(&self, by: u8, from: Vec3, direction: Vec3) -> Vec3 {
        let wall = (self.level.first_hit(from, direction).at - from).length();
        let enemies = self.state.enemies.iter().flatten();
        let met = enemies.filter_map(|enemy| enemy.first_hit(from, direction));
        let near = met.fold(wall, |near, (away, _)| near.min(away));
        let others = self.state.players.living().filter(|(who, _)| *who != by);
        let met = others.filter_map(|(_, other)| {
            let yaw = other.wants.yaw;
            other.player.first_hit(yaw, from, direction)
        });
        from + direction * met.fold(near, |near, (away, _)| near.min(away))
    }

    pub fn snapshot(&self) -> Snapshot {
        *self.state
    }

    /// The same, to look at without a copy of it.
    pub fn state(&self) -> &Snapshot {
        &self.state
    }

    /// The way out, and whoever comes next.
    fn go_on(&mut self, events: &mut Events) {
        // For the dead nothing more happens.
        if self.is_over() {
            return;
        }
        self.let_bodies_vanish();
        self.renew_roamers();
        self.send_elites();
        self.send_boss(events);
        // They all open and close at the same time.
        let mut left = None;
        for portal in self.state.portals.iter_mut().flatten() {
            portal.since += 1;
            portal.left = portal.left.saturating_sub(1);
            left = Some(portal.left);
            // Everybody leaves alone, and it stays open for the others.
            for who in 0..MOST_PLAYERS as u8 {
                let member = self.state.players.get_mut(who);
                let Some(member) = member.filter(|member| member.is_there()) else {
                    continue;
                };
                if portal.takes(member.player.position) {
                    portal.is_taken = true;
                    member.out = Some(Out::Escaped);
                    events.tell(who, Event::Escaped);
                }
            }
            if self.state.players.living().next().is_none() {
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
        let mut waits = false;
        for (i, kind) in new {
            if self.state.enemies[i].is_none() && self.came[i] == 0 {
                if self.waits(&kind) {
                    waits = true;
                    continue;
                }
                let whom = self.whom_for(i);
                let one = self.somewhere(kind, i, &whom);
                let from = whom.first().map(|(_, at)| *at);
                self.put(i, one.zip(from).map(|(one, from)| self.sent(one, from)));
            }
        }
        // Also of the waves before it, if somebody is left of them.
        let done = |enemy: &Enemy| enemy.is_dead() && enemy.since >= portal::OPENS;
        // Whoever hunts is not of any wave, and neither is who comes by the time.
        let is_other = |number: usize| {
            self.roamers.has(number) || self.elites.has(number) || self.boss.keeps_to_itself(number)
        };
        let enemies = self.state.enemies.iter().enumerate();
        let enemies = enemies.filter(|(number, _)| !is_other(*number));
        let mut enemies = enemies.filter_map(|(_, one)| one.as_ref());
        let is_over = is_late || (come == all && !waits && enemies.all(done));
        if is_over {
            self.open_ways(events);
        }
    }

    /// The wave is over: the players can leave.
    fn open_ways(&mut self, events: &mut Events) {
        if self.flood.who.is_empty() {
            return;
        }
        let players = self.whom_for(usize::from(self.state.wave));
        let players: Vec<Vec3> = players.into_iter().map(|(_, at)| at).collect();
        let seed = self.seed ^ u64::from(self.state.wave) << 48;
        // Where one body can go that is not small, there is room for another.
        let stands = |(body, _): &&mut (Body, Paths)| body.height >= BODY.height;
        if let Some((_, paths)) = self.paths.iter_mut().find(stands) {
            self.state.portals = Portal::open(&self.level, paths, &players, self.ways_out, seed);
            if self.state.portals[0].is_some() {
                self.state.kills_left = None;
                events.push(Event::PortalOpened);
            }
        }
    }

    /// One more of the flood, if there is room for it.
    fn pour_in(&mut self, since: u32, events: &mut Events) {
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
            let whom = self.whom_for(i);
            let one = self.somewhere(kind, i, &whom);
            self.put(i, one.map(Enemy::of_flood));
        }
    }
}
