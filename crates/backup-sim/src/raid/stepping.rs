//! One step of a raid: first the players, by their numbers, then what they have fired, then the
//! enemies, and at the end whoever comes next.

use super::past::Seen;
use super::{Raid, launching, shooting, striking, throwing};
use crate::enemies::{Around, Foe, Friends, Night, Whom};
use crate::explosives::{self, Danger};
use crate::party::{MOST_PLAYERS, Party};
use crate::player::InTheWay;
use crate::protocol::{Command, Commands, Event, Events, Snapshot, Told};

/// The players as enemies know them.
fn seen(party: &Party) -> [Option<Whom>; MOST_PLAYERS] {
    std::array::from_fn(|i| {
        let who = i as u8;
        party.get(who).map(|member| Whom::player(who, member))
    })
}

impl Raid {
    /// Let one step pass in a raid with one player, and return what happened in it, which is all theirs.
    /// For the dead only time passes.
    pub fn step(&mut self, command: &Command) -> Vec<Event> {
        let told = self.step_all(&[Some(*command), None, None, None]);
        told.into_iter().map(|told| told.event).collect()
    }

    /// Let one step pass for everybody, with a command for each player, and return what happened to
    /// whom. [`Commands`] says what becomes of somebody without one. It does not stop with the death
    /// of the last player, only with the last one who leaves.
    pub fn step_all(&mut self, commands: &Commands) -> Vec<Told> {
        let mut events = Events::default();
        self.state.step += 1;
        if let Some(clouds) = &mut self.level.clouds {
            clouds.go_to(self.state.step);
        }
        if self.is_over() && self.state.players.iter().any(|(_, one)| one.out.is_some()) {
            return events.all;
        }
        for (who, command) in (0..).zip(commands) {
            self.act(who, command.as_ref(), &mut events);
        }
        let Snapshot {
            step,
            players,
            enemies,
            flying,
            ..
        } = &mut *self.state;
        if self.roamers.hunt() {
            for who in 0..MOST_PLAYERS as u8 {
                if let Some(one) = players.get_mut(who).filter(|one| one.out.is_none()) {
                    one.trail.lay(&self.level, &one.player, *step);
                }
            }
        }
        // What has been fired flies on, whatever becomes of whoever fired it.
        let past = self.past.as_ref().map(|past| (past, *step - 1));
        shooting::fly(&self.level, past, flying, enemies, players, &mut events);
        self.let_live_fly(&mut events);
        self.let_enemies_act(&mut events);
        self.drop_grenades();
        self.go_on(&mut events);
        if let Some(past) = &mut self.past {
            past.keep(self.state.step, &self.state.enemies);
        }
        events.all
    }

    /// One step of one player.
    fn act(&mut self, who: u8, command: Option<&Command>, events: &mut Events) {
        let Snapshot {
            step,
            players,
            enemies,
            flying,
            live,
            ..
        } = &mut *self.state;
        let others = players.beside(who);
        let member = players.get_mut(who);
        let Some(member) = member.filter(|member| member.is_there()) else {
            return;
        };
        let command = member.hear(command);
        let mut own = Vec::new();
        let player = &mut member.player;
        let others = InTheWay::enemies(enemies).chain(others);
        let acts = player.act(&self.level, &command, others, &mut own);
        own.into_iter().for_each(|event| events.tell(who, event));
        let eye = player.eye();
        if let Some(strike) = acts.strike {
            let past = self.past.as_ref();
            let seen = past.map_or(Seen::Now, |past| past.seen_by(who, *step - 1));
            striking::land(
                &self.level,
                who,
                (enemies, seen),
                eye,
                &command,
                strike,
                events,
            );
        }
        if let Some(hand) = acts.throws {
            let one = throwing::thrown(&self.level, self.seed, who, player, &command, hand);
            explosives::put(live, one);
        }
        if let Some((shot, pointed)) = acts.shot {
            let (fired, volley) = shooting::fire(self.seed, who, shot, eye, &pointed);
            events.tell(who, fired);
            if let Some(one) = launching::launched(&self.level, who, &shot.round, &volley) {
                explosives::put(live, one);
                return;
            }
            let place = shooting::launch(flying, who, volley);
            if let (Some(past), Some(place)) = (&mut self.past, place) {
                past.fired(place, who);
            }
        }
    }

    fn let_enemies_act(&mut self, events: &mut Events) {
        let Snapshot {
            step,
            players: party,
            enemies,
            live,
            ..
        } = &mut *self.state;
        let dangers: Vec<Danger> = live.iter().flatten().filter_map(Danger::of).collect();
        let mut players = seen(party);
        let night = Night::at(self.begins.later(*step), &self.level, &self.lamps);
        for i in 0..enemies.len() {
            // Out of the way while it acts, as it may hit any of the others.
            let Some(mut enemy) = enemies[i].take() else {
                continue;
            };
            let mut ways = self.paths.iter_mut();
            let ways = ways.find(|(body, _)| *body == enemy.kind().body);
            let (mut blow, mut struck, mut burnt) = (None, Vec::new(), Vec::new());
            let mut calls = Vec::new();
            if let Some((_, paths)) = ways {
                let mut around = Around {
                    level: &self.level,
                    night,
                    paths,
                    friends: Friends {
                        all: &enemies[..],
                        party,
                        struck,
                        burnt,
                        calls,
                        thrown: Vec::new(),
                    },
                    players: &players,
                    dangers: &dangers,
                    seed: self.seed,
                    step: *step,
                };
                blow = enemy.step(&mut around, events);
                (struck, burnt) = (around.friends.struck, around.friends.burnt);
                calls = around.friends.calls;
                for one in around.friends.thrown {
                    explosives::put(live, one);
                }
            }
            for call in &calls {
                for other in enemies.iter_mut().flatten() {
                    other.answer(call, events);
                }
            }
            let is_harmless = struck.is_empty() && burnt.is_empty() && blow.is_none();
            for one in struck {
                one.land(&enemy, enemies, party, events);
            }
            if let Some((Foe::Enemy { who, .. }, blow)) = blow {
                if let Some(other) = &mut enemies[usize::from(who)] {
                    blow.land(&enemy, other, events);
                }
            }
            for (foe, blow) in blow.into_iter().chain(burnt) {
                if let Foe::Player(who) = foe {
                    blow.land_on_player(&enemy, who, party, events);
                }
            }
            enemies[i] = Some(enemy);
            if !is_harmless {
                players = seen(party);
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
    }

    /// Whether everybody is dead or gone.
    pub fn is_over(&self) -> bool {
        self.state.players.living().next().is_none()
    }
}
