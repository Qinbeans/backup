//! Getting a raid ready while something else is drawn: first on a thread of its own, then a little in
//! every frame, as only one thread can draw.

use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use beam::{Camera3D, Scene, Vector3};

use super::scene::{self, Added, NAME, Prepared, Seen, Setup};
use crate::audio::{self, Present};
use crate::content::cast::Cast;
use crate::logging::events;
use crate::range::Signs;
use crate::render::beams::Beams;
use crate::render::creature::{Creature, Distant, Flames, Splashes};
use crate::render::floor::Floor;
use crate::render::friend::Friend;
use crate::render::hands::Hands;
use crate::render::level::{Marks, Shown, Sky};
use crate::render::portal::Gates;
use crate::render::thrown::Thrown;
use crate::render::tracers::Tracers;
use crate::stage::Stage;

/// How long to go on in one frame. There is time left to draw it at 60 in a second.
const SLICE: Duration = Duration::from_millis(12);
/// How much of the bar is for what the thread does, and how long that takes about, in seconds.
const FIRST: f32 = 0.35;
const TAKES: f32 = 0.35;
/// How much of the rest is for each step of a kind: they do not take equally long.
const CREATURE: usize = 12;
const HANDS: usize = 30;

/// A raid on its way.
pub struct Loading {
    since: Instant,
    /// What the player carries, as they see it.
    seen: Seen,
    state: State,
}

enum State {
    Preparing(Option<JoinHandle<Result<Prepared>>>),
    Adding(Box<Adding>),
}

/// What is added so far. Its order is that of the fields.
struct Adding {
    prepared: Prepared,
    camera: Camera3D,
    shown: Shown,
    around: Option<Around>,
    creatures: Vec<Creature>,
    friends: Vec<(u8, Friend)>,
    hands: Option<(Hands, Beams)>,
    sounds: Option<audio::Loading>,
    /// How far away things are, on the range.
    signs: Option<Signs>,
    /// How much there was to do.
    all: usize,
}

/// What is there beside the level.
type Around = (
    Option<Sky>,
    Marks,
    Splashes,
    Flames,
    Distant,
    Tracers,
    Thrown,
    Gates,
    Floor,
);

impl Loading {
    pub fn new(stage: &Stage, mut setup: Setup) -> Result<Self> {
        let (packed, seen) = scene::pack(&mut setup, stage.character().stats())?;
        let work = thread::Builder::new().name("raid".into());
        let work = work.spawn(move || scene::prepare(setup, packed));
        Ok(Self {
            since: Instant::now(),
            seen,
            state: State::Preparing(Some(work.context("no thread for the raid")?)),
        })
    }

    /// Go on for a moment. Returns the raid once it can begin.
    pub fn go_on(&mut self, stage: &Stage) -> Result<Option<Scene>> {
        let until = Instant::now() + SLICE;
        loop {
            match &mut self.state {
                State::Preparing(work) => {
                    let Some(done) = work.take_if(|work| work.is_finished()) else {
                        return Ok(None);
                    };
                    // A panic there is one here too.
                    let prepared = done
                        .join()
                        .unwrap_or_else(|why| std::panic::resume_unwind(why));
                    self.state = State::Adding(Box::new(Adding::new(stage, prepared?)?));
                }
                State::Adding(adding) if adding.left() > 0 => {
                    // Something can be drawn while a part of the level is still worked out.
                    if !adding.prepared.building.is_ready() {
                        return Ok(None);
                    }
                    adding.step(stage)?;
                }
                State::Adding(adding) => {
                    // The others may still be at it.
                    let live = adding.prepared.raid.live();
                    if live.is_some_and(|live| !live.has_begun()) {
                        return Ok(None);
                    }
                    return self.finish(stage).map(Some);
                }
            }
            if Instant::now() >= until {
                return Ok(None);
            }
        }
    }

    fn finish(&mut self, stage: &Stage) -> Result<Scene> {
        let State::Adding(adding) = std::mem::replace(&mut self.state, State::Preparing(None))
        else {
            anyhow::bail!("there is no raid to begin");
        };
        let ms = self.since.elapsed().as_millis() as u64;
        tracing::info!(event = events::RAID_LOADED, ms);
        adding.done(stage, std::mem::take(&mut self.seen))
    }

    /// Whom it waits for, once everything is loaded here.
    pub fn waits_for(&mut self) -> Option<Vec<String>> {
        let State::Adding(adding) = &mut self.state else {
            return None;
        };
        let is_done = adding.left() == 0;
        let live = adding.prepared.raid.live().filter(|_| is_done)?;
        Some(live.waits_for().map(String::from).collect())
    }

    /// Whether the player is in it with another game now.
    pub fn is_elsewhere(&mut self) -> bool {
        match &mut self.state {
            State::Adding(adding) => {
                let live = adding.prepared.raid.live();
                live.is_some_and(|live| live.is_elsewhere())
            }
            State::Preparing(_) => false,
        }
    }

    /// How far it is, from 0 to 1.
    pub fn share(&self) -> f32 {
        match &self.state {
            State::Preparing(_) => {
                let share = self.since.elapsed().as_secs_f32() / TAKES;
                // Ever slower, as nobody knows how long it takes here.
                FIRST * share / (share + 0.5)
            }
            State::Adding(adding) => {
                let left = adding.left() as f32 / adding.all.max(1) as f32;
                FIRST + (1.0 - FIRST) * (1.0 - left)
            }
        }
    }

    /// All at once, for whoever has nothing to draw meanwhile.
    pub fn at_once(stage: &Stage, mut setup: Setup) -> Result<Scene> {
        let (packed, seen) = scene::pack(&mut setup, stage.character().stats())?;
        let prepared = scene::prepare(setup, packed)?;
        let mut adding = Adding::new(stage, prepared)?;
        while adding.left() > 0 {
            adding.step(stage)?;
        }
        adding.done(stage, seen)
    }
}

/// Whom one hears there.
fn present(prepared: &Prepared) -> Present<'_> {
    Present {
        weapons: &prepared.kit.weapons,
        me: prepared.me,
        friends: &prepared.friends,
        // Targets are made of wood.
        cast: prepared.cast.as_ref().filter(|_| prepared.range.is_none()),
        wind: prepared.air.wind,
    }
}

impl Adding {
    fn new(stage: &Stage, prepared: Prepared) -> Result<Self> {
        let sounds = stage
            .sound()
            .map(|_| audio::Loading::new(present(&prepared)));
        let camera = Camera3D::new("world", Vector3::default(), Vector3::default());
        camera.set_fine(true);
        let mut adding = Self {
            camera,
            shown: prepared.building.shown(),
            around: None,
            creatures: Vec::new(),
            friends: Vec::new(),
            hands: None,
            sounds: sounds.transpose()?,
            signs: None,
            all: 0,
            prepared,
        };
        adding.all = adding.left();
        Ok(adding)
    }

    /// All that can ever come, as nothing can be added later.
    fn missing(&self) -> usize {
        let all = self.prepared.cast.as_ref().map_or(0, Cast::most);
        all - self.creatures.len()
    }

    /// How much there still is to do.
    fn left(&self) -> usize {
        let once = |is_there: bool, much| if is_there { 0 } else { much };
        self.prepared.building.left()
            + once(self.around.is_some(), CREATURE)
            + self.missing() * CREATURE
            + (self.prepared.friends.len() - self.friends.len()) * CREATURE
            + once(self.hands.is_some(), HANDS)
            + self.sounds.as_ref().map_or(0, audio::Loading::left)
    }

    fn step(&mut self, stage: &Stage) -> Result<()> {
        let (shader, manager, camera) = (&stage.shader, &stage.manager, &self.camera);
        let Prepared {
            building,
            air,
            kit,
            cast,
            raid,
            lights,
            me,
            friends,
            range,
            ..
        } = &mut self.prepared;
        if building.left() > 0 {
            return building.add_next(NAME, &mut self.shown, camera, shader, manager);
        }
        if self.around.is_none() {
            let of = (raid.level(), &*lights);
            building.follow(NAME, &mut self.shown, of, camera, shader, manager)?;
            let ways_out = cast.as_ref().map_or(1, |cast| cast.ways_out[1]);
            self.around = Some((
                Sky::new(NAME, air, camera, manager)?,
                Marks::new(camera, shader, manager)?,
                Splashes::new(camera, shader, manager)?,
                Flames::new(camera, shader, manager)?,
                Distant::new(camera, shader, manager)?,
                Tracers::new(camera, shader, manager)?,
                Thrown::new(camera, shader, manager)?,
                Gates::new(ways_out, camera, shader, manager)?,
                Floor::new(camera, shader, manager)?,
            ));
            if let Some((range, _)) = range {
                self.signs = Some(Signs::new(&range.boards, camera, shader, manager)?);
            }
            return Ok(());
        }
        let who = self.creatures.len();
        if let Some(cast) = cast.as_ref().filter(|cast| who < cast.most()) {
            let npc = cast.npc(who);
            let mut others = (0..).zip(&self.creatures);
            let like = others.find(|(other, _)| cast.npc(*other).id == npc.id);
            let like = like.map(|(_, creature)| creature);
            let creature = Creature::new(who, npc, like, camera, shader, manager)?;
            self.creatures.push(creature);
            return Ok(());
        }
        if let Some((who, one)) = friends.get(self.friends.len()) {
            let friend = Friend::new(*who, one, camera, shader, manager)?;
            self.friends.push((*who, friend));
            return Ok(());
        }
        if self.hands.is_none() {
            let hands = Hands::new(&kit.weapons, kit.gloves, kit.looks, manager)?;
            // One sees all of the others through them.
            let beams = Beams::new(air, [camera, hands.camera()], (*me, friends.len()), manager)?;
            self.hands = Some((hands, beams));
            return Ok(());
        }
        match &mut self.sounds {
            Some(sounds) => sounds.load_next(manager),
            None => Ok(()),
        }
    }

    fn done(self, stage: &Stage, seen: Seen) -> Result<Scene> {
        let sounds = self.sounds;
        let sounds = sounds.map(|sounds| sounds.done(present(&self.prepared)));
        let sounds = sounds.transpose()?.unwrap_or_default();
        let around = self.around.context("nothing is around it")?;
        let (sky, marks, splashes, flames, distant, tracers, thrown, gates, floor) = around;
        let (hands, beams) = self.hands.context("nobody has hands")?;
        let added = Added {
            camera: self.camera,
            shown: self.shown,
            sky,
            marks,
            splashes,
            flames,
            distant,
            tracers,
            thrown,
            gates,
            floor,
            creatures: self.creatures,
            friends: self.friends,
            hands,
            beams,
            sounds,
            signs: self.signs,
            seen,
        };
        Ok(scene::begin(stage, self.prepared, added))
    }
}
