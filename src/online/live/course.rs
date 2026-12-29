//! The game's end of a raid that goes on at the server.
//!
//! The player themselves do at once what the raid will let them do, and are put right when it says
//! how it really went. Everybody else is shown a little late, between two views. So what is seen here
//! is never quite how the raid is, but nobody has to wait for anything.

use std::collections::VecDeque;
use std::ops::Deref;
use std::sync::Arc;
use std::time::Instant;

use backup_sim::STEP_RATE;
use backup_sim::health::Wound;
use backup_sim::party::{Ahead, Out};
use backup_sim::protocol::{Command, Event, Snapshot, Told};
use backup_sim::raid::Raid;
use backup_sim::utils::vec3::Vec3;
use backup_sim::wire::{self, Hears};

use super::messages::{Does, FromGame, FromServer, LATE_PARTS, MOST_ASKS, News, Tick};
use super::pace::{Pace, Shown};
use super::{Begins, SAID_EVERY};
use crate::loot::{Answer, Ask};
use crate::online::connection::Connection;

/// Without a word for so many steps the connection is cut, whatever else is known of it. The player
/// stands still from then on, as they do in the raid.
const CUT: u32 = STEP_RATE;
/// Steps until it is tried again to connect. In a raid nobody can wait as long as in the menus.
const TRIES: u32 = 60;
/// After so many it is given up, and another one is opened.
const RENEWS: u32 = STEP_RATE * 5;
/// What was asked for is said again after so many steps, if the server had no time for it.
const ASKS_AGAIN: u64 = 60;
/// So much of being wrong is left after each step. It goes away in a quarter of a second.
const LEFT: f32 = 0.85;
/// Whoever was further off than this, in metres, is seen where they are at once.
const FAR: f32 = 1.5;
/// So many views wait to be shown at most.
const MOST_VIEWS: usize = 60;
/// So many numbers are kept of what was measured.
const MOST_MEASURED: usize = 50_000;
/// What was seen to be hit here is the same as what the raid says was hit, if it is not further away
/// from it than this, in steps and in metres.
const SAME_STEPS: i64 = 8;
const SAME_PLACE: f32 = 1.0;
/// So many hits wait to be heard of at most.
const MOST_GUESSED: usize = 256;

/// How well it goes, for whoever tries it.
#[derive(Clone, Debug, Default)]
pub struct Measured {
    /// How far the player was put right with each view, in metres.
    pub corrected: Vec<f32>,
    /// Milliseconds from when a shot of theirs should have hit something here until it was known.
    pub confirmed: Vec<f32>,
    /// Milliseconds there and back, without the time that the other side took.
    pub trips: Vec<f32>,
    /// Hits on enemies that were seen at once, those of them that really were some, and those that
    /// were only known when the raid said so.
    pub guessed: u32,
    pub right: u32,
    pub unseen: u32,
    /// Steps for which the server had no command.
    pub missed: u32,
    /// How often others stood still as there was nothing new of them, in steps.
    pub stood: u32,
    /// Bytes that were said, and that came.
    pub said: u64,
    pub came: u64,
    pub views: u32,
    /// How often there was a new connection.
    pub connections: u32,
}

fn keep(all: &mut Vec<f32>, one: f32) {
    if all.len() < MOST_MEASURED {
        all.push(one);
    }
}

/// What is only known once the raid goes on.
struct Course {
    ahead: Ahead,
    pace: Pace,
    shown: Shown,
    /// Those that are still to be shown, the oldest first, and the newest of all.
    views: VecDeque<Box<Snapshot>>,
    newest: Box<Snapshot>,
    /// How far the player is seen from where they are, after they were put right.
    off: Vec3,
    /// How many steps late everybody else was seen when the last command was given.
    late: f64,
    /// What the shots of this player were seen to hit, and at which step.
    guessed: VecDeque<(u32, Event)>,
}

impl Course {
    /// Whether this was seen already when it happened.
    fn has_seen(&mut self, at: u64, event: &Event) -> bool {
        let is_same = |(step, one): &(u32, Event)| {
            let is_then = (i64::from(*step) - at as i64).abs() <= SAME_STEPS;
            let near = |a: Vec3, b: Vec3| (a - b).length() < SAME_PLACE;
            is_then
                && match (one, event) {
                    (Event::Struck { hit }, Event::Struck { hit: real })
                    | (Event::Knocked { hit }, Event::Knocked { hit: real }) => {
                        near(hit.at, real.at)
                    }
                    (
                        Event::Wounded { who, how, .. },
                        Event::Wounded {
                            who: real,
                            how: really,
                            ..
                        },
                    ) => who == real && how == really,
                    _ => false,
                }
        };
        let place = self.guessed.iter().position(is_same);
        place.is_some_and(|place| self.guessed.remove(place).is_some())
    }
}

/// A raid with others. It can be looked at like any other.
pub struct Live {
    connection: Connection,
    begins: Arc<Begins>,
    /// As it is seen here.
    raid: Raid,
    course: Option<Course>,
    /// How often the connection was opened when this last spoke over it.
    times: u32,
    hears: Hears,
    /// Steps done here since the beginning.
    now: u64,
    /// Steps since something was last heard.
    silent: u32,
    /// Steps since there is no connection, or since it was tried again.
    down: u32,
    began: Instant,
    /// What was not said yet, and the number of the last of it.
    commands: Vec<Command>,
    /// What was asked for and the server has not heard of, and how many of those were said.
    asks: Vec<(u32, Ask)>,
    said: usize,
    /// What became of things, for whoever shows them.
    answers: Vec<Answer>,
    /// The number of the last message of what happened, and what of it is yet to be told here: to
    /// this player at once, and of others when they are seen to do it.
    heard: u32,
    own: Vec<Told>,
    others: VecDeque<(u64, Told)>,
    /// Who has loaded, as bits, until it begins.
    loaded: u8,
    is_elsewhere: bool,
    has_ended: bool,
    measured: Measured,
}

impl Drop for Live {
    fn drop(&mut self) {
        if !self.is_elsewhere {
            self.connection.send(FromGame::Away.write());
        }
    }
}

impl Deref for Live {
    type Target = Raid;

    fn deref(&self) -> &Raid {
        &self.raid
    }
}

/// Whether the player hears of this from [`Ahead`], before the raid says so.
fn is_known_ahead(event: &Event) -> bool {
    matches!(
        event,
        Event::Footstep { .. }
            | Event::Jumped
            | Event::Landed { .. }
            | Event::Bumped { .. }
            | Event::Fired { .. }
            | Event::Ejected
            | Event::Swung
            | Event::DryFired
            | Event::Handled { .. }
            | Event::Checked { .. }
            | Event::Counted { .. }
            | Event::ChamberSeen { .. }
            | Event::ModeChanged { .. }
            | Event::Refused { .. }
            | Event::SightSet { .. }
            | Event::Ranged { .. }
            | Event::Treated
    )
}

/// The same that the server will read.
fn plain(command: &Command) -> Command {
    let bytes = wire::write_commands(0, &[*command]);
    let read = wire::read_commands(&bytes).and_then(|(_, all)| all.first().copied());
    read.unwrap_or_default()
}

impl Live {
    /// `raid` has the level of the one that goes on at the server, and nobody but this player.
    pub fn new(connection: Connection, begins: Arc<Begins>, raid: Raid) -> Self {
        Self {
            connection,
            begins,
            raid,
            course: None,
            times: 0,
            hears: Hears::new(),
            now: 0,
            silent: 0,
            down: 0,
            began: Instant::now(),
            commands: Vec::new(),
            asks: Vec::new(),
            said: 0,
            answers: Vec::new(),
            heard: 0,
            own: Vec::new(),
            others: VecDeque::new(),
            loaded: 0,
            is_elsewhere: false,
            has_ended: false,
            measured: Measured::default(),
        }
    }

    /// The number of whoever plays here, among the players of the raid.
    pub fn me(&self) -> u8 {
        self.begins.me
    }

    pub fn begins(&self) -> &Begins {
        &self.begins
    }

    /// Say that everything is loaded, and hear whether it goes on. To be asked again and again. From
    /// then on everybody is in it, where they are now.
    pub fn has_begun(&mut self) -> bool {
        self.hear();
        self.show();
        self.course.is_some()
    }

    /// The names of those who are still loading.
    pub fn waits_for(&self) -> impl Iterator<Item = &str> {
        let all = self.begins.players.iter().enumerate();
        let late = all.filter(|(who, _)| self.loaded >> who & 1 == 0);
        late.map(|(_, mate)| mate.name.as_str())
    }

    /// Whether nothing is heard any more, and the player stands still.
    pub fn is_cut(&self) -> bool {
        self.silent > CUT
    }

    /// Whether the same player is in it with another game now.
    pub fn is_elsewhere(&self) -> bool {
        self.is_elsewhere
    }

    /// How fast time goes here, where 1 is as it always does.
    pub fn rate(&self) -> f32 {
        match &self.course {
            Some(course) if !self.is_cut() => course.pace.rate(),
            _ => 1.0,
        }
    }

    pub fn measured(&self) -> &Measured {
        &self.measured
    }

    /// Ask for these. They have the numbers after those that were asked for before.
    pub fn ask(&mut self, asks: Vec<(u32, Ask)>) {
        self.asks.extend(asks);
    }

    /// What has become of things since this was last asked.
    pub fn answers(&mut self) -> Vec<Answer> {
        std::mem::take(&mut self.answers)
    }

    /// Let one step pass. Returns what is seen to happen in it.
    pub fn step(&mut self, command: &Command) -> Vec<Told> {
        self.now += 1;
        self.silent = self.silent.saturating_add(1);
        self.hear();
        if self.silent > RENEWS && self.connection.is_up() && !self.is_elsewhere {
            self.connection.renew();
            self.silent = CUT + 1;
        }
        self.down = match self.connection.is_up() {
            true => 0,
            false => self.down + 1,
        };
        if self.down == TRIES {
            self.connection.renew();
            self.down = 0;
        }
        let is_cut = self.is_cut();
        let Some(course) = &mut self.course else {
            return Vec::new();
        };
        let mut events = Vec::new();
        if !is_cut {
            let command = plain(command);
            // What is done once for each command is not done more often.
            let held = Command {
                turn: 0,
                elevate: 0,
                ..command
            };
            let more = course.pace.jumps(course.ahead.steps()) as usize;
            for command in std::iter::repeat_n(held, more).chain([command]) {
                let level = self.raid.level();
                let own = course.ahead.step(level, &course.newest, &command);
                let who = Some(self.begins.me);
                events.extend(own.into_iter().map(|event| Told { who, event }));
                self.commands.push(command);
                course.late = f64::from(course.ahead.steps()) - 1.0 - course.shown.at;
                // What is on their screen while they do this.
                for event in course.ahead.hits(level, self.raid.state()) {
                    if course.guessed.len() == MOST_GUESSED {
                        course.guessed.pop_front();
                    }
                    course.guessed.push_back((course.ahead.steps(), event));
                    self.measured.guessed += u32::from(matches!(event, Event::Wounded { .. }));
                    events.push(Told { who, event });
                }
            }
        }
        events.append(&mut self.own);
        course.shown.step(self.now, course.newest.step);
        course.off = course.off * LEFT;
        let at = course.shown.at;
        let is_seen = |(step, _): &(u64, Told)| *step as f64 <= at;
        while self.others.front().is_some_and(is_seen) {
            let Some((_, told)) = self.others.pop_front() else {
                break;
            };
            events.push(told);
        }
        self.show();
        self.say();
        events
    }

    /// Say what the player did, if there is enough of it.
    fn say(&mut self) {
        let Some(course) = &self.course else { return };
        if self.commands.len() < SAID_EVERY || !self.connection.is_up() || self.times == 0 {
            return;
        }
        let last = course.ahead.steps();
        let mut first = last + 1 - self.commands.len() as u32;
        if self.now % ASKS_AGAIN == 0 {
            self.said = 0;
        }
        for commands in self.commands.chunks(wire::MOST_COMMANDS) {
            let asks = self.asks.iter().skip(self.said).take(MOST_ASKS);
            let asks: Vec<_> = asks.cloned().collect();
            self.said += asks.len();
            let does = FromGame::Does(Does {
                stamp: self.began.elapsed().as_millis() as u32,
                seen: course.newest.step as u32,
                heard: self.heard,
                late: (course.late.max(0.0) as f32 * LATE_PARTS) as u16,
                asks,
                first,
                commands: commands.into(),
            });
            let bytes = does.write();
            self.measured.said += bytes.len() as u64;
            self.connection.send(bytes);
            first += commands.len() as u32;
        }
        self.commands.clear();
    }

    /// Take in everything that has come.
    fn hear(&mut self) {
        let times = self.connection.times();
        if self.connection.is_up() && times != self.times && !self.is_elsewhere {
            // The other side does not know what was heard over the last one.
            self.times = times;
            self.measured.connections += 1;
            self.hears = Hears::new();
            // Something may be left of a raid before.
            self.connection.take();
            // What was done meanwhile comes too late for the raid. Sent all the same, it would look as
            // if everything had to be done sooner from now on.
            self.commands.clear();
            self.said = 0;
            if let Some(course) = &mut self.course {
                course.pace = Pace::default();
            }
            let here = FromGame::Here {
                raid: self.begins.raid,
                has_loaded: true,
                heard: self.course.is_some().then_some(self.heard),
            };
            self.connection.send(here.write());
        }
        for bytes in self.connection.take() {
            self.measured.came += bytes.len() as u64;
            let is_right = match FromServer::read(&bytes) {
                Some(FromServer::Waits { loaded }) => {
                    self.loaded = loaded;
                    true
                }
                Some(FromServer::Elsewhere) => {
                    self.is_elsewhere = true;
                    true
                }
                Some(FromServer::Tick(tick)) => self.go_on(tick).is_some(),
                None => false,
            };
            if !is_right {
                // Nothing more can be read of this one.
                return self.connection.renew();
            }
            self.silent = 0;
        }
    }

    /// One more view, and everything that came with it.
    fn go_on(&mut self, tick: Tick) -> Option<()> {
        let seen = self.hears.view(&tick.view)?;
        let step = u32::try_from(seen.view.step).ok()?;
        let me = self.begins.me;
        let is_new = self.measured.views == 0;
        self.measured.views += 1;
        self.measured.missed = tick.missed;
        if let Some((stamp, kept)) = tick.stamp {
            let now = self.began.elapsed().as_millis() as u32;
            let trip = now.saturating_sub(stamp).saturating_sub(kept.into());
            keep(&mut self.measured.trips, trip as f32);
        }
        let before = self.asks.len();
        self.asks.retain(|(number, _)| *number > tick.asked);
        self.said = self.said.saturating_sub(before - self.asks.len());
        let is_far = |course: &Course| {
            // After a while without anything, what was done meanwhile is worth nothing.
            seen.view.step > course.newest.step + u64::from(CUT)
                || step > course.ahead.steps() + CUT
        };
        if is_new || self.course.as_ref().is_none_or(is_far) {
            let ahead = Ahead::new(&seen.view, me, self.begins.chance)?.after(step, 0);
            self.commands.clear();
            self.course = Some(Course {
                ahead,
                pace: Pace::default(),
                shown: Shown::default(),
                views: VecDeque::new(),
                newest: seen.view.clone(),
                off: Vec3::ZERO,
                late: 0.0,
                guessed: VecDeque::new(),
            });
        }
        let course = self.course.as_mut()?;
        let before = course.ahead.player().position;
        let level = self.raid.level();
        course.ahead.correct(level, &seen.view, seen.done);
        let off = before - course.ahead.player().position;
        keep(&mut self.measured.corrected, off.length());
        course.off += off;
        if course.off.length() > FAR {
            course.off = Vec3::ZERO;
        }
        course.pace.hear(step, tick.margin, tick.missed);
        course.shown.hear(seen.view.step, self.now);
        if course.views.len() == MOST_VIEWS {
            course.views.pop_front();
        }
        course.views.push_back(seen.view.clone());
        course.newest = seen.view;
        let ahead = course.ahead.steps();
        for (number, news) in (tick.first..).zip(tick.news) {
            if number <= self.heard {
                continue;
            }
            self.heard = number;
            let (at, told) = match news {
                News::Told(at, told) => (at, told),
                News::Answer(answer) => {
                    self.answers.push(answer);
                    continue;
                }
            };
            for told in told {
                let is_own = told.who == Some(me);
                if !is_own {
                    self.others.push_back((at, told));
                } else if !is_known_ahead(&told.event) {
                    let late = i64::from(ahead) - at as i64;
                    if matches!(
                        told.event,
                        Event::Struck { .. } | Event::Knocked { .. } | Event::Wounded { .. }
                    ) {
                        let ms = late.max(0) as f32 * 1000.0 / STEP_RATE as f32;
                        keep(&mut self.measured.confirmed, ms);
                    }
                    self.has_ended |= matches!(told.event, Event::Escaped);
                    let has_seen = course.has_seen(at, &told.event);
                    if let Event::Wounded { .. } = told.event {
                        let measured = match has_seen {
                            true => &mut self.measured.right,
                            false => &mut self.measured.unseen,
                        };
                        *measured += 1;
                    }
                    match told.event {
                        // The blow was seen, but not that it was the last.
                        Event::Wounded {
                            who,
                            at,
                            wound,
                            how,
                            ..
                        } if has_seen && wound.killed => {
                            let wound = Wound {
                                damage: 0,
                                stopped: 0,
                                ..wound
                            };
                            let event = Event::Wounded {
                                who,
                                at,
                                wound,
                                weak: false,
                                how,
                            };
                            self.own.push(Told { event, ..told });
                        }
                        _ if has_seen => {}
                        _ => self.own.push(told),
                    }
                }
            }
        }
        // It happened, but over a connection that was cut long ago.
        let out = course.newest.players.get(me).and_then(|own| own.out);
        if out == Some(Out::Escaped) && !std::mem::replace(&mut self.has_ended, true) {
            self.own.push(Told {
                who: Some(me),
                event: Event::Escaped,
            });
        }
        Some(())
    }

    /// Put together what is seen now.
    fn show(&mut self) {
        let Some(course) = &mut self.course else {
            return;
        };
        let at = course.shown.at;
        while course
            .views
            .get(1)
            .is_some_and(|next| next.step as f64 <= at)
        {
            course.views.pop_front();
        }
        let mut now = match (course.views.front(), course.views.get(1)) {
            (Some(before), Some(after)) => {
                let steps = (after.step - before.step).max(1) as f64;
                let part = (at - before.step as f64) / steps;
                before.between(after, part as f32)
            }
            (Some(last), None) => {
                self.measured.stood += u32::from(at >= last.step as f64);
                **last
            }
            (None, _) => *course.newest,
        };
        let me = self.begins.me;
        if let (Some(own), Some(newest)) = (now.players.get_mut(me), course.newest.players.get(me))
        {
            *own = *newest;
            own.player = *course.ahead.player();
            own.player.position += course.off;
        }
        course.ahead.show_hits(&mut now, at);
        course.ahead.show_shots(&mut now);
        // Steps are counted here, and never go back.
        now.step = self.now;
        self.raid.show(&now);
    }
}
