use std::ops::Deref;

use backup_sim::STEP_RATE;
use backup_sim::explosives::GRENADES;
use backup_sim::health::{Armour, Medicine, PLATES};
use backup_sim::party::Out;
use backup_sim::player::{KINDS, Loaded, Magazine, Weapon};
use backup_sim::protocol::{Change, Command, Commands, Event, Told};
use backup_sim::raid::Raid;

use crate::begin::{Begin, Gun};
use crate::play::{self, Call};
use crate::{Ending, MOST_BYTES, MOST_STEPS, Outcome};

/// How far a raid has come, which is the same when it is played and when it is played again.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Progress {
    pub steps: u32,
    pub kills: u16,
    pub trail: u64,
}

impl Progress {
    pub fn new(raid: &Raid) -> Self {
        Self {
            steps: 0,
            kills: 0,
            trail: raid.snapshot().checksum(),
        }
    }

    /// One more step is over.
    pub fn follow<'a>(&mut self, raid: &Raid, events: impl IntoIterator<Item = &'a Event>) {
        self.steps += 1;
        let killed = |event: &&Event| matches!(event, Event::Wounded { wound, .. } if wound.killed);
        let kills = events.into_iter().filter(killed).count();
        self.kills = self.kills.saturating_add(kills as u16);
        if self.steps % STEP_RATE == 0 {
            self.look(raid);
        }
    }

    fn look(&mut self, raid: &Raid) {
        let numbers = [self.trail, raid.snapshot().checksum()];
        self.trail = crate::hash(numbers.into_iter().flat_map(u64::to_le_bytes));
    }

    pub fn end(mut self, raid: &Raid) -> Ending {
        self.look(raid);
        let players = &raid.state().players;
        let health = players[0].health;
        let out = players.get(0).and_then(|member| member.out);
        let outcome = match (out, health.is_dead()) {
            (Some(Out::Escaped), _) => Outcome::Escaped,
            (_, true) => Outcome::Died,
            _ => Outcome::Left,
        };
        Ending {
            outcome,
            steps: self.steps,
            kills: self.kills,
            health: health.left,
            trail: self.trail,
        }
    }
}

struct Notes {
    bytes: Vec<u8>,
    last: Command,
    /// Steps with the last command that have not been written down.
    same: u32,
    progress: Progress,
}

impl Notes {
    fn keep_up(&mut self) {
        if self.same > 0 {
            play::write_same(&mut self.bytes, self.same);
            self.same = 0;
        }
    }
}

/// A raid that writes down whatever is done to it.
///
/// It can only be changed through this, so that nothing is forgotten: what the rules can do
/// and this cannot has to be added here first.
pub struct Recorded {
    raid: Raid,
    notes: Option<Notes>,
    ending: Option<Ending>,
}

impl Deref for Recorded {
    type Target = Raid;

    fn deref(&self) -> &Raid {
        &self.raid
    }
}

impl Recorded {
    /// Without a beginning, nothing is written down. Nor are raids with several players yet: a
    /// recording has the commands of one.
    pub fn new(raid: Raid, begin: Option<&Begin>) -> Self {
        let begin = begin.filter(|_| raid.state().players.count() == 1);
        let notes = begin.map(|begin| {
            let mut bytes = Vec::new();
            begin.write(&mut bytes);
            Notes {
                bytes,
                last: Command::default(),
                same: 0,
                progress: Progress::new(&raid),
            }
        });
        Self {
            raid,
            notes,
            ending: None,
        }
    }

    /// How it ended. Once the player is dead or gone, nothing more belongs to it.
    pub fn ending(&self) -> Option<Ending> {
        self.ending
    }

    /// Let one step pass for the only player.
    pub fn step(&mut self, command: &Command) -> Vec<Event> {
        let told = self.step_all(&[Some(*command), None, None, None]);
        told.into_iter().map(|told| told.event).collect()
    }

    /// The same for all of them, by their numbers.
    pub fn step_all(&mut self, commands: &Commands) -> Vec<Told> {
        let commands = commands.map(|command| command.as_ref().map(play::plain));
        let told = self.raid.step_all(&commands);
        let Some(notes) = self.notes.as_mut().filter(|_| self.ending.is_none()) else {
            return told;
        };
        let command = commands[0].unwrap_or(notes.last);
        if command == notes.last {
            notes.same += 1;
        } else {
            notes.keep_up();
            play::write_step(&mut notes.bytes, &notes.last, &command);
            notes.last = command;
        }
        notes
            .progress
            .follow(&self.raid, told.iter().map(|told| &told.event));
        if self.raid.is_over() {
            self.end();
        } else if notes.progress.steps >= MOST_STEPS || notes.bytes.len() > MOST_BYTES / 2 {
            // Nobody plays for this long.
            self.notes = None;
        }
        told
    }

    fn end(&mut self) {
        if let Some(notes) = self.notes.as_mut().filter(|_| self.ending.is_none()) {
            notes.keep_up();
            let ending = notes.progress.end(&self.raid);
            play::write_end(&mut notes.bytes, &ending);
            self.ending = Some(ending);
        }
    }

    /// The recording, once. If the raid was still going on, the player has given up.
    pub fn finish(&mut self) -> Option<(Vec<u8>, Ending)> {
        self.end();
        let notes = self.notes.take()?;
        Some((notes.bytes, self.ending?))
    }

    fn note(&mut self, call: &Call) {
        if let Some(notes) = self.notes.as_mut().filter(|_| self.ending.is_none()) {
            notes.keep_up();
            play::write_call(&mut notes.bytes, call);
        }
    }

    /// Something is different for another player than the first. A raid with more of them cannot be
    /// played again from what is written down here, so that ends.
    pub fn change_other(&mut self, who: u8, change: &Change) -> bool {
        self.notes = None;
        self.raid.change(who, change)
    }

    pub fn restock(
        &mut self,
        magazines: Vec<Magazine>,
        shells: [u16; KINDS],
        inside: [Option<Magazine>; 2],
        chambers: [Option<u8>; 2],
    ) {
        let carried = magazines.iter().copied();
        self.raid.restock(carried, shells, inside, chambers);
        self.note(&Call::Restock {
            magazines,
            shells,
            inside,
            chambers,
        });
    }

    /// The weapon with the name that it is known by, and the launcher under it.
    pub fn carry(
        &mut self,
        place: u8,
        carried: Option<(Gun, Weapon, Loaded)>,
        under: Option<Weapon>,
    ) {
        let armed = carried
            .as_ref()
            .map(|(_, weapon, loaded)| (*weapon, *loaded));
        self.raid.carry(place, armed, under);
        let carried = carried.map(|(gun, _, loaded)| (gun, loaded));
        self.note(&Call::Carry { place, carried });
    }

    pub fn wear(&mut self, armour: [Armour; 4], plates: [Armour; PLATES]) {
        self.raid.wear(armour, plates);
        self.note(&Call::Wear { armour, plates });
    }

    pub fn burden(&mut self, grams: u32) {
        self.raid.burden(grams);
        self.note(&Call::Burden(grams));
    }

    /// The player has so many grenades of each kind from now on.
    pub fn grenades(&mut self, left: [u8; GRENADES]) {
        self.raid.grenades(left);
        self.note(&Call::Grenades(left));
    }

    pub fn treat(&mut self, medicine: Medicine) -> bool {
        let begins = self.raid.treat(medicine);
        if begins {
            self.note(&Call::Treat(medicine));
        }
        begins
    }

    /// The player begins to go through the things of an enemy, or through their own. All that comes
    /// of it in the rules is that a body does not lie there for as long.
    pub fn search(&mut self, who: Option<u8>) {
        if let Some(who) = who {
            self.raid.searched(who);
        }
        self.note(&Call::Search(who));
    }

    /// The same with the container of this number in the level.
    pub fn open(&mut self, number: u16) {
        self.note(&Call::Open(number));
    }

    /// They are done with it.
    pub fn close(&mut self) {
        self.note(&Call::Close);
    }
}
