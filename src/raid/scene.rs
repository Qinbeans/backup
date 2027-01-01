mod on_range;

use std::collections::BTreeMap;
use std::rc::Rc;
use std::str::FromStr;
use std::sync::Arc;
use std::thread;

use anyhow::{Context, Result};
use backup_recording::{Begin, Recorded};
use backup_sim::character::Stats;
use backup_sim::enemies::{Mood, is_live};
use backup_sim::explosives::{self, Burst, Explosive, Splinters};
use backup_sim::health::{Armour, Health, Limb, Wound};
use backup_sim::injuries::Sway;
use backup_sim::level::collision::Body;
use backup_sim::level::rooms::test_room;
use backup_sim::level::{BLOCK_SIZE, Block, Hit, Level};
use backup_sim::player::{BODY, KINDS, Loadout, Magazine, Player, WALK_SPEED};
use backup_sim::protocol::{By, Command, Commands, Did, Event, Harm, Kick, Snapshot, Told};
use backup_sim::raid::Raid;
use backup_sim::time::Time;
use backup_sim::utils::angle::Turn;
use backup_sim::utils::vec3::Vec3;
use backup_sim::{STEP, STEP_RATE};
use beam::{Camera3D, Manager, Scene, SceneBehavior};
use uuid::Uuid;

use super::blasts::{self, Blasts};
use super::clock::Clock;
use super::compass::Compass;
use super::effects::Effects;
use super::figure::{Figure, Spot};
use super::friends::Acting;
use super::hurt::Hurt;
use super::input::{Aim, Keys, Stance, Weapons};
use super::killer;
use super::pain::{self, Pain};
use super::recoil::Recoil;
use super::script::Script;
use super::search::Search;
use super::shell::Shell;
use super::sight_hint::{self, SightHint};
use super::underway::Underway;
use crate::audio::Sounds;
use crate::config::bindings::Action;
use crate::config::constants::WORLD_HEIGHT;
use crate::config::keys;
use crate::content::appearance::Appearance;
use crate::content::cast::Cast;
use crate::content::kit::{Gun, Kit};
use crate::content::looks::Looks;
use crate::content::maps::{self, Map};
use crate::content::pack::{self, Air, Shine};
use crate::content::placeholders;
use crate::logging::context::{self, InRaid};
use crate::logging::events;
use crate::loot::{Answer, Answers, OPENED_FROM, SEARCHED_FROM, Store, Where};
use crate::menus::input::Input;
use crate::menus::pages::{Asks, Outcome, Pages};
use crate::menus::screens::{Earned, Screen};
use crate::menus::settling::Settling;
use crate::menus::stash::Words;
use crate::menus::{self, Boxes, Writing};
use crate::online::live::{Live, Together};
use crate::online::people::{At, Raids};
use crate::online::{self, Going, Report, book};
use crate::range::{self, Rack, Range, Signs, Targets};
use crate::render::beams::Beams;
use crate::render::creature::{Behind, CLEAR, Creature, Distant, Flames, Place, Splashes};
use crate::render::floor::Floor;
use crate::render::friend::{Friend, Moment, Shining};
use crate::render::hands::{Hands, Holding, LooksAt, Motion, Through, scope::Glass};
use crate::render::level::{Building, Lights, Marks, SODIUM, Shown, Sight, Sky};
use crate::render::portal::Gates;
use crate::render::shaders::{Look, Reticle};
use crate::render::thrown::Thrown;
use crate::render::tracers::Tracers;
use crate::render::view::{self, Head};
use crate::render::vision::{self, Goggles, Sees, Veil, Vision};
use crate::stage::Stage;
use crate::storage::file;
use crate::storage::stash::Locker;

pub const NAME: &str = "raid";

/// How much of the usual field of view is left while aiming.
const CLOSER: f32 = 0.72;
/// From how near on somebody moves one's gun aside, in metres, how far up it goes at most, and how far while it is
/// aimed or fired. How much of that it goes down and up in a second.
const PRESSED_AT: f32 = 1.15;
const PRESSED: f32 = 0.5;
const PRESSED_SHOOTING: f32 = 0.16;
const PRESSES: [f32; 2] = [3.0, 2.4];
/// So far around whoever plays one sees current jump out of a floor, in metres.
const SPARKS: f32 = 6.0;
/// So many places are looked at for one of them, as most floors are not live.
const TRIES: usize = 8;

/// Degrees that the view tilts when leaning over all the way.
const ROLL: f32 = 10.0;

/// Where to start instead of the level's own place, in metres and degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Start {
    pub x: f32,
    pub z: f32,
    pub yaw: f32,
    pub pitch: f32,
    /// How high up, if it is not on the same floor.
    pub y: Option<f32>,
}

/// Metres that the eye goes down in a hard landing.
const DIPS: f32 = 0.12;
/// How far a shock in the ground throws the view up and to a side, in the steps of a turn: 3.5 degrees.
const JOLT: i32 = 640;
/// How far any part of somebody is from their middle, in metres.
const CREATURE: f32 = 1.5;
/// How far a chest that heaves lifts the eye, in metres.
const HEAVES: f32 = 0.012;
/// How brightly a dying lamp lights what is around it, while it is on.
const DYING: f32 = 0.7;
/// Steps from one shot to the next of a script that fights.
const FIGHTS: u64 = 12;
/// How far ahead of somebody the end of a lance is that is not seen, in metres.
const LANCE: f32 = 0.9;
/// The lamps of machines light nothing up from further away, in metres.
const LAMPS: f32 = 22.0;
/// How a shell of an enemy bursts, for how that looks.
const SHELL: Burst = Burst {
    damage: 120,
    wide: 40,
    splinters: Splinters {
        count: 0,
        damage: 0,
        penetration: 0,
        reach: 0,
    },
};
/// How far below the eyes a chest is, in metres.
const CHEST: f32 = 0.4;
/// Seconds after the way out until there is a menu.
const GOES: f32 = 1.1;
/// And after the server said that there is no raid any more.
const ENDS: f32 = 1.5;
/// How high the eyes of the dead are above the floor, in metres, and how far their view tilts.
const FALLEN: f32 = 0.28;
const FALLEN_ROLL: f32 = 62.0;
/// How much of the wind is left within clouds.
const WIND_IN_CLOUDS: f32 = 0.25;

/// Where an enemy is at first.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Appears {
    /// Out of sight.
    Somewhere,
    /// In metres and degrees.
    At { x: f32, z: f32, yaw: f32 },
}

impl FromStr for Appears {
    type Err = String;

    /// `somewhere`, or a place such as `5,3,-90`.
    fn from_str(text: &str) -> Result<Self, String> {
        if text == "somewhere" {
            return Ok(Self::Somewhere);
        }
        let numbers = text.split(',').map(|part| part.trim().parse::<f32>());
        let numbers = numbers.collect::<Result<Vec<_>, _>>();
        match numbers.as_deref() {
            Ok(&[x, z, yaw]) if [x, z, yaw].iter().all(|n| n.is_finite()) => {
                Ok(Self::At { x, z, yaw })
            }
            _ => Err("it has to be somewhere, or three numbers: x, z and yaw".into()),
        }
    }
}

/// What a raid begins with.
#[derive(Clone, Debug, Default)]
pub struct Setup {
    pub mode: &'static str,
    /// Where it is. It is in the test room if this is none and no waves come.
    pub map: Option<maps::Id>,
    /// What the level is made from.
    pub seed: u64,
    /// Whatever happens by chance goes by this.
    pub chance: u64,
    /// The time of the day at which it begins.
    pub time: Time,
    pub kit: Kit,
    /// Everything that is taken along. Without it, nothing can be taken home.
    pub pack: Option<Locker>,
    /// Without it, nobody is told of the raid.
    pub going: Option<Going>,
    pub enemies: Vec<Appears>,
    /// Who they are, in turns. The plain ones if it is empty.
    pub who: Vec<String>,
    /// In place of those: the waves of the map, without the first so many.
    pub waves: Option<usize>,
    pub start: Option<Start>,
    /// What is wrong with the player and with the enemies from the beginning.
    pub hurt: Hurt,
    pub hurt_enemies: Hurt,
    /// Open its menu at once.
    pub paused: bool,
    /// The number of whoever plays, among the players of the raid. Alone it is 0.
    pub me: u8,
    /// Who else is there, by their numbers.
    pub friends: Vec<(u8, Appearance)>,
    /// What those do who are only made up, to try things on one computer.
    pub acting: Option<Acting>,
    /// Keep aiming, to look at it.
    pub aiming: bool,
    /// Play by itself.
    pub script: Option<Script>,
    /// It goes on at the server, with others.
    pub together: Option<Together>,
    /// In place of all that, it is the range, with a copy of what the player owns.
    pub range: Option<Locker>,
}

/// A raid before any of it is drawn or heard.
pub struct Prepared {
    /// The number of whoever plays, among the players of the raid. Alone it is 0.
    pub me: u8,
    pub raid: Underway,
    pub building: Building,
    pub lights: Arc<Lights>,
    pub air: Air,
    pub kit: Kit,
    pub cast: Option<Cast>,
    pub friends: Vec<(u8, Appearance)>,
    acting: Option<Acting>,
    mode: &'static str,
    /// The name of the level.
    place: &'static str,
    seed: u64,
    chance: u64,
    /// Waves that were left out.
    skipped: u8,
    /// Everything that can be found, and what all players have with them. With others, the server has
    /// that.
    things: Option<Store>,
    going: Option<(Going, book::Place<'static>)>,
    aim: Aim,
    aiming: bool,
    paused: bool,
    script: Option<Script>,
    /// If it is the range: what stands there.
    pub range: Option<(pack::Range, Targets)>,
}

/// What the player carries, as they see it. It stays where it is drawn.
#[derive(Default)]
pub struct Seen {
    search: Option<Search>,
    rack: Option<Rack>,
}

/// All that is drawn and heard in it.
pub struct Added {
    pub camera: Camera3D,
    pub shown: Shown,
    pub sky: Option<Sky>,
    pub marks: Marks,
    pub splashes: Splashes,
    pub flames: Flames,
    pub distant: Distant,
    pub tracers: Tracers,
    pub thrown: Thrown,
    pub gates: Gates,
    pub floor: Floor,
    /// By their numbers in the rules.
    pub creatures: Vec<Creature>,
    pub friends: Vec<(u8, Friend)>,
    pub hands: Hands,
    pub beams: Beams,
    pub sounds: Sounds,
    pub signs: Option<Signs>,
    pub seen: Seen,
}

/// The map to go to. Without one, a raid is in the test room, to try things in.
fn chosen(map: Option<maps::Id>, waves: Option<usize>) -> Result<Option<&'static Map>> {
    let Some(map) = map.or(waves.map(|_| maps::Id::FIRST)) else {
        return Ok(None);
    };
    let map = maps::open()?.get(map.number());
    map.context("there are no maps").map(Some)
}

/// What the player takes along, as the rules know it.
pub struct Packed {
    loadout: Loadout,
    pack: Option<Locker>,
    begin: Option<Begin>,
    /// Who is told of the raid, and where it is then.
    going: Option<(Going, book::Place<'static>)>,
    /// If it is the range.
    range: Option<pack::Range>,
}

/// The first part, which is quick: take what is packed out of `setup`. `stats` are the player's.
pub fn pack(setup: &mut Setup, stats: Stats) -> Result<(Packed, Seen)> {
    if let Some(copy) = setup.range.take() {
        return on_range::pack(copy, stats);
    }
    let (pack, going) = (setup.pack.take(), setup.going.take());
    let place = chosen(setup.map, setup.waves)?.map_or("test_room", |map| map.id);
    // Only what can be had from the menus: the whole raid, from its beginning.
    let is_hurt = setup
        .hurt
        .limbs()
        .chain(setup.hurt_enemies.limbs())
        .next()
        .is_some();
    let is_whole =
        setup.waves == Some(0) && setup.start.is_none() && setup.enemies.is_empty() && !is_hurt;
    let going = going.filter(|_| is_whole);
    let which = book::Place {
        map: place,
        seed: setup.seed,
        chance: setup.chance,
        time: setup.time,
    };
    let begin = going.is_some().then(|| {
        let pack = pack.as_ref().context("nothing is taken along")?;
        book::begin(online::pack()?, which, pack, stats)
    });
    let taken = pack.as_ref().map(|pack| book::loadout(pack, stats));
    let taken = taken.transpose()?;
    let kit = setup.kit.rules()?;
    let loadout = match taken {
        // What they wear is as it was asked for.
        Some(taken) => Loadout {
            weapons: kit.weapons,
            armour: kit.armour,
            plates: kit.plates,
            ..taken
        },
        None => Loadout { stats, ..kit },
    };
    let search = pack.clone();
    let search = search.map(|pack| Search::new(pack, stats, setup.chance));
    // If it is not as it would be from the same things again, it is of no use to anybody.
    let begin = begin.and_then(Result::ok);
    let begin = begin.filter(|begin| begin.loadout == loadout);
    if going.is_some() && begin.is_none() {
        tracing::warn!(
            event = events::RAID_SET_ASIDE,
            why = "it begins in another way"
        );
    }
    let going = going.filter(|_| begin.is_some());
    let packed = Packed {
        loadout,
        pack,
        begin,
        going: going.map(|going| (going, which)),
        range: None,
    };
    let seen = Seen { search, rack: None };
    Ok((packed, seen))
}

/// What can be worked out before any of it is drawn or heard, on any thread.
pub fn prepare(setup: Setup, packed: Packed) -> Result<Prepared> {
    let Setup {
        mode,
        map,
        seed,
        chance,
        time,
        kit,
        pack: _,
        going: _,
        enemies,
        who,
        waves,
        start,
        hurt,
        hurt_enemies,
        paused,
        me,
        friends,
        mut acting,
        aiming,
        script,
        together,
        range: _,
    } = setup;
    let map = chosen(map, waves)?;
    let Packed {
        loadout,
        pack,
        begin,
        going,
        range,
    } = packed;
    let (mut room, place, air) = match (&range, map) {
        (Some(range), _) => (
            range::level(&range.boards, &range.rails()),
            "range",
            range.air,
        ),
        (None, Some(map)) => (map.build(seed)?, map.id, map.air),
        (None, None) => (test_room(seed), "test_room", Air::default()),
    };
    // The room is long in x, so look along it.
    let mut aim = Aim::new(90.0, 0.0);
    if let Some(start) = start {
        let near = start.y.unwrap_or(room.spawn.y);
        let spawn = stands(&room, BODY, [start.x, near, start.z]);
        room.spawn = spawn.with_context(|| format!("there is no room to stand at {start:?}"))?;
        aim = Aim::new(start.yaw, start.pitch);
    }
    // What is drawn can be made while the rules learn the ways. A copy shares what is in it.
    let drawn = {
        let (level, air) = (Arc::new(room.clone()), air);
        let work = thread::Builder::new().name("building".into());
        work.spawn(move || {
            let lights = Arc::new(Lights::of(&level, &air));
            Building::new(&level, &lights).map(|building| (building, lights))
        })
        .context("no thread for the building")?
    };
    let mut raid = Raid::new(room, chance, &loadout).with_time(time);
    if let Some(acting) = &mut acting {
        raid = acting.join(raid, aim.yaw)?;
    }
    let range = match range {
        Some(range) => Some(on_range::fill(range, &mut raid)?),
        None => None,
    };
    let (range, targets) = range.unzip();
    let cast = match waves {
        _ if targets.is_some() => targets,
        Some(skipped) => Some(Cast::of_raid(
            &map.context("waves come on a map")?.raid()?,
            skipped,
            chance,
        )?),
        None if enemies.is_empty() => None,
        None => Some(Cast::new(enemies.len(), &who)?),
    };
    // Who comes to one with others, and when, is up to the server.
    if let Some(cast) = cast
        .as_ref()
        .filter(|_| together.is_none() && range.is_none())
    {
        let kinds = cast.kinds()?;
        if waves.is_some() {
            raid = raid.with_waves(cast.waves(&kinds));
        }
        for (kind, appears) in kinds.iter().copied().zip(enemies) {
            raid = match appears {
                Appears::Somewhere => raid.with_enemy(kind),
                Appears::At { x, z, yaw } => {
                    let at = stands(raid.level(), kind.body, [x, raid.level().spawn.y, z])
                        .with_context(|| format!("there is no room for an enemy at {x},{z}"))?;
                    raid.with_enemy_at(kind, at, Turn::from_degrees(yaw))
                }
            };
        }
        raid = cast.ends(raid, &kinds);
    }
    for (limb, left) in hurt.limbs() {
        raid = raid.with_hurt(limb, left);
    }
    for (limb, left) in hurt_enemies.limbs() {
        raid = raid.with_hurt_enemies(limb, left);
    }
    let things = pack.filter(|_| together.is_none()).map(|pack| {
        let mut things = Store::new(chance, cast.clone(), raid.level())?;
        if let Some(map) = map {
            things = things.on(map, raid.level())?;
        }
        things.enter(me, pack, Looks::default())?;
        for (who, pack, looks) in acting.iter().flat_map(Acting::packs) {
            things.enter(who, pack.clone(), looks)?;
        }
        anyhow::Ok(things)
    });
    let things = things.transpose()?;

    // A panic there is one here too.
    let (building, lights) = drawn
        .join()
        .unwrap_or_else(|why| std::panic::resume_unwind(why))?;
    let me = together.as_ref().map_or(me, |one| one.begins.me);
    let raid = match together {
        Some(one) => Underway::Together(Box::new(Live::new(one.connection, one.begins, raid))),
        None if range.is_some() => Underway::Range(Box::new(raid)),
        None => Underway::Alone(Box::new(Recorded::new(raid, begin.as_ref()))),
    };
    Ok(Prepared {
        building,
        lights,
        me,
        raid,
        mode,
        place,
        air,
        seed,
        chance,
        kit,
        cast,
        friends,
        acting,
        skipped: waves.unwrap_or(0) as u8,
        things,
        going,
        aim,
        aiming,
        paused,
        script,
        range,
    })
}

/// Begin it, once all of it is there.
pub fn begin(stage: &Stage, prepared: Prepared, added: Added) -> Scene {
    let Prepared {
        building: _,
        lights,
        me,
        raid,
        mode,
        place,
        air,
        seed,
        chance,
        kit,
        cast,
        friends: _,
        acting,
        skipped,
        things,
        going,
        aim,
        aiming,
        paused,
        script,
        range,
    } = prepared;
    let Added {
        camera,
        shown,
        sky,
        marks,
        splashes,
        flames,
        distant,
        tracers,
        thrown,
        gates,
        floor,
        creatures,
        friends,
        hands,
        beams,
        sounds,
        signs,
        seen: Seen { search, rack },
    } = added;
    let range = range.zip(rack).zip(signs);
    let range = range
        .map(|(((range, targets), rack), signs)| Range::new(rack, targets, range.boards, signs));
    let cameras = [camera.clone(), hands.camera().clone()];
    let sky = sky.map(Rc::new);
    let glass = Glass::new(&camera, &stage.shader, sky.clone());
    let in_glass = glass.node().clone();
    let mut goggles = Goggles::default();
    goggles.wear(kit.goggles.and_then(placeholders::night));
    let scene = Scene::with_behavior(
        NAME,
        Playing {
            stage: stage.clone(),
            report: going.map(|(going, which)| Report::new(stage.online().clone(), going, which)),
            under_way: None,
            has_lost: false,
            mode,
            me,
            friends,
            acting,
            air,
            seed,
            before: Box::new(raid.snapshot()),
            weapons: Weapons::with(raid.snapshot().players[me].hands.out()),
            stance: Stance::default(),
            always_aiming: aiming,
            script,
            recoil: Recoil::default(),
            effects: Effects::default(),
            blasts: Blasts::default(),
            thrown,
            sight_hint: SightHint::default(),
            range_hint: SightHint::default(),
            canted_hint: SightHint::default(),
            magnifier_hint: SightHint::default(),
            casing: false,
            sky,
            marks,
            splashes,
            flames,
            shells: Vec::new(),
            distant,
            tracers,
            behind: Behind::default(),
            gates,
            floor,
            beams,
            glow: [0.0; 3],
            can_shine: false,
            shining: Vec::new(),
            cast,
            skipped,
            creatures,
            pain: Pain::default(),
            glass,
            through: Through::default(),
            pressed: 0.0,
            goggles,
            lifted: false,
            veil: Veil::default(),
            before_the_eyes: None,
            red: None,
            figure: Figure::new(),
            body_boxes: None,
            compass: Compass::default(),
            compass_boxes: None,
            earned: Earned::default(),
            killer: None,
            brought: things
                .as_ref()
                .and_then(|all| Some(all.pack(me)?.carried()))
                .unwrap_or_default(),
            search,
            things,
            chance,
            place,
            shown,
            gone: None,
            ended: 0.0,
            pointer: (0.0, 0.0),
            raid,
            clock: Clock::default(),
            aim,
            lights,
            camera,
            hands,
            sounds,
            writing: None,
            menu: paused.then(|| Pages::new(&[Screen::Paused])),
            settling: Settling::default(),
            range,
            time: 0.0,
        },
    );
    for camera in &cameras {
        scene.add(camera);
    }
    scene.add(&in_glass);
    scene
}

/// The floor under or a little over a place. Shots get through a grating, so it is looked for block by block.
fn floor_near(level: &Level, at: Vec3) -> Option<Vec3> {
    let highest = (at.y / BLOCK_SIZE).round() * BLOCK_SIZE + 1.0;
    let is_solid = |y: f32| level.block_at(Vec3::new(at.x, y, at.z)).is_solid();
    let mut floors = (0..6_u8).map(|n| highest - f32::from(n) * BLOCK_SIZE);
    let y = floors.find(|y| is_solid(y - 0.1) && !is_solid(y + 0.1))?;
    Some(Vec3::new(at.x, y, at.z))
}

/// The floor at a place that is the nearest to `near` in height.
pub(super) fn stands(level: &Level, body: Body, [x, near, z]: [f32; 3]) -> Option<Vec3> {
    let floors = (0..level.size()[1]).map(|y| Vec3::new(x, y as f32 * BLOCK_SIZE, z));
    let floors = floors.filter(|at| {
        // Nobody gets up onto a tree.
        let under = level.block_at(*at - Vec3::new(0.0, BLOCK_SIZE / 2.0, 0.0));
        !body.is_stuck(level, *at) && body.is_held(level, *at) && under != Block::Needles
    });
    let away = |at: &Vec3| (at.y - near).abs();
    floors.min_by(|a, b| away(a).total_cmp(&away(b)))
}

/// While there is one of these, a raid is being played. Its end is logged however it ends.
struct UnderWay {
    outcome: &'static str,
    _in_raid: InRaid,
}

impl Drop for UnderWay {
    fn drop(&mut self) {
        tracing::info!(event = events::RAID_ENDED, outcome = self.outcome);
    }
}

struct Playing {
    stage: Stage,
    report: Option<Report>,
    under_way: Option<UnderWay>,
    /// Whether what was taken along is lost already.
    has_lost: bool,
    mode: &'static str,
    /// The number of whoever plays, among the players of the raid.
    me: u8,
    /// The others, by their numbers.
    friends: Vec<(u8, Friend)>,
    acting: Option<Acting>,
    air: Air,
    seed: u64,
    raid: Underway,
    /// The state one step ago: what is shown lies between that and the present one.
    before: Box<Snapshot>,
    clock: Clock,
    aim: Aim,
    weapons: Weapons,
    stance: Stance,
    always_aiming: bool,
    script: Option<Script>,
    recoil: Recoil,
    effects: Effects,
    blasts: Blasts,
    /// What flies or lies there and has not gone off yet.
    thrown: Thrown,
    sight_hint: SightHint,
    range_hint: SightHint,
    canted_hint: SightHint,
    magnifier_hint: SightHint,
    /// Whether a casing has yet to be thrown out.
    casing: bool,
    sky: Option<Rc<Sky>>,
    marks: Marks,
    splashes: Splashes,
    flames: Flames,
    /// Those that are in the air.
    shells: Vec<Shell>,
    distant: Distant,
    tracers: Tracers,
    behind: Behind,
    gates: Gates,
    floor: Floor,
    beams: Beams,
    /// How brightly the portal lights the hands.
    glow: [f32; 3],
    /// Whether the gun that is out has a torch or a laser.
    can_shine: bool,
    /// What the others had switched on in the last frame.
    shining: Vec<Shining>,
    cast: Option<Cast>,
    /// Waves that were left out.
    skipped: u8,
    /// By their numbers in the rules.
    creatures: Vec<Creature>,
    pain: Pain,
    /// Over the picture, for whoever is hurt.
    red: Option<Boxes>,
    /// What is in the glass of a scope, and how the player looks through it.
    glass: Glass,
    through: Through,
    /// How far one's gun is up because somebody is right before it, from 0 to 1.
    pressed: f32,
    /// What is on the player's helmet to see in the dark with, the dark around its picture, and what
    /// dazzles them in it.
    goggles: Goggles,
    /// They are up for as long as the player aims.
    lifted: bool,
    veil: Veil,
    before_the_eyes: Option<Boxes>,
    /// How one's own body is.
    figure: Figure,
    body_boxes: Option<Boxes>,
    compass: Compass,
    compass_boxes: Option<Boxes>,
    /// What this raid has taught the player so far.
    earned: Earned,
    /// Who or what the player died of, as the screen after that says it.
    killer: Option<String>,
    /// How many of each kind of thing they came with.
    brought: BTreeMap<String, usize>,
    search: Option<Search>,
    /// Everything that can be found, and what all players have with them, if this game runs the raid.
    things: Option<Store>,
    chance: u64,
    /// The name of the level, and what of it is drawn.
    place: &'static str,
    shown: Shown,
    /// Seconds since the player went through the portal.
    gone: Option<f32>,
    /// And since the server knows of no raid that they are in.
    ended: f32,
    pointer: (f32, f32),
    lights: Arc<Lights>,
    camera: Camera3D,
    hands: Hands,
    sounds: Sounds,
    writing: Option<Writing>,
    /// What Escape opens. The raid goes on behind it.
    menu: Option<Pages>,
    /// Neither they nor what is searched take a click that was meant for something else.
    settling: Settling<(Option<Asks>, bool)>,
    /// What there is beside that on the range.
    range: Option<Range>,
    time: f32,
}

impl Playing {
    /// Whoever plays, as they are now.
    fn player(&self) -> &Player {
        &self.raid.state().players[self.me]
    }

    /// What can be searched here, with whether that has been done before. What was put down and the
    /// player looks at comes first, then a container that nobody has opened or a body, and then
    /// whatever is nearest.
    fn near(&self) -> Option<(Where, bool)> {
        let search = self.search.as_ref()?;
        if self.pain.is_dead() || self.gone.is_some() {
            return None;
        }
        let player = self.player();
        let feet = player.position;
        let floor = search.floor_near(feet, player.eye(), self.looking().ahead());
        if let Some((number, _, true)) = floor {
            return Some((Where::Floor(number), false));
        }
        let floor = floor.map(|(number, away, _)| (true, away, Where::Floor(number)));
        let containers = (0u16..).zip(&self.raid.level().containers);
        let containers = containers.filter_map(|(number, one)| {
            let away = one.away(feet).filter(|away| *away < OPENED_FROM)?;
            Some((search.has_opened(number), away, Where::Container(number)))
        });
        let bodies = self.body().into_iter().chain(self.dead_friends());
        let bodies = bodies.map(|(at, away)| (false, away, at));
        let near = containers.chain(bodies).chain(floor);
        let first = near.min_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
        first.map(|(is_known, _, near)| (near, is_known))
    }

    /// The body within reach that is nearest, and how far away it is.
    fn body(&self) -> Option<(Where, f32)> {
        self.cast.as_ref()?;
        let now = self.raid.state();
        let (who, away) = now.body_near(self.me, SEARCHED_FROM)?;
        let before = now.enemies[usize::from(who)].as_ref()?.before();
        Some((Where::Body(who, before), away))
    }

    /// The other players within reach who are dead.
    fn dead_friends(&self) -> impl Iterator<Item = (Where, f32)> {
        let feet = self.player().position;
        let others = self.raid.state().players.iter();
        let dead = others.filter(|(who, one)| {
            *who != self.me && one.out.is_none() && one.player.health.is_dead()
        });
        let dead = dead.map(move |(who, one)| {
            let away = (one.player.position - feet).length();
            (Where::Friend(who), away)
        });
        dead.filter(|(_, away)| *away < SEARCHED_FROM)
    }

    fn is_searching(&self) -> bool {
        self.search.as_ref().is_some_and(Search::is_open)
    }

    /// Ask to go through something, or with none, to look at what the player has with them.
    fn begin_search(&mut self, at: Option<Where>, manager: &Manager) {
        if let Some(search) = &mut self.search {
            search.begin(at);
        }
        self.attend(manager);
    }

    /// Whatever the player asks for is heard, if it is this game that runs the raid.
    fn attend(&mut self, manager: &Manager) {
        let Some(search) = &mut self.search else {
            return;
        };
        let asks = search.asks(false);
        if asks.is_empty() {
            return;
        }
        if let Some(live) = self.raid.live() {
            return live.ask(asks);
        }
        let Some(things) = &mut self.things else {
            return;
        };
        match things.hear(self.me, &asks, &mut self.raid) {
            Ok(answers) => self.answer(answers, manager),
            Err(error) => self.stage.fail(error),
        }
    }

    /// What has become of the things in the raid.
    fn answer(&mut self, answers: Answers, manager: &Manager) {
        for (who, answer) in answers {
            if who.is_none_or(|who| who == self.me)
                && let Err(error) = self.follow_things(&answer, manager)
            {
                return self.stage.fail(error);
            }
        }
    }

    fn follow_things(&mut self, answer: &Answer, manager: &Manager) -> Result<()> {
        let was_open = self.is_searching();
        let Some(search) = &mut self.search else {
            return Ok(());
        };
        match answer {
            Answer::Laid(laid) => {
                search.lay_out(laid);
                if !was_open && search.is_open() {
                    self.has_opened(laid.at, manager);
                }
            }
            Answer::Done(number) => search.is_done(*number),
            Answer::Closed(number) => {
                if search.shut_after(*number) {
                    self.has_closed(manager);
                }
            }
            Answer::Found(id) => {
                if let Some(thing) = search.find(*id) {
                    tracing::info!(event = events::THING_FOUND, thing);
                    let (_, volume) = self.stage.settings().volumes();
                    self.sounds.found(volume);
                }
            }
            Answer::Carries { place, gun } => self.carry(*place, gun.as_ref(), manager)?,
            Answer::Looks { who, looks } if *who == self.me => {
                self.dress(looks.worn.gloves, looks.worn.goggles, manager)?;
            }
            Answer::Looks { who, looks } => {
                let mut friends = self.friends.iter_mut();
                if let Some((_, friend)) = friends.find(|(one, _)| one == who) {
                    friend.wear(looks, &self.camera, &self.stage.shader, manager)?;
                    self.beams.come_last();
                }
                for (place, gun) in looks.guns.iter().enumerate() {
                    let manager = self.stage.sound();
                    self.sounds
                        .friend_carries(*who, place, gun.as_ref(), manager)?;
                }
            }
            Answer::Opened(number) => {
                search.is_opened(*number);
                // The light stays on in a car, so that one knows it again.
                let level = self.raid.level();
                let one = level.containers.get(usize::from(*number));
                let car = level.cars.iter();
                let car = car
                    .zip(0..)
                    .find(|(car, _)| one.is_some_and(|one| one.at() == car.at));
                car.iter().for_each(|(_, car)| self.shown.light_up(*car));
            }
            Answer::Bare { who, before, parts } => {
                let who = usize::from(*who);
                let enemy = self.raid.state().enemies.get(who).and_then(Option::as_ref);
                let is_same = enemy.is_some_and(|enemy| enemy.before() == *before);
                let creature = self.creatures.get_mut(who).filter(|_| is_same);
                if let Some(creature) = creature {
                    parts
                        .iter()
                        .for_each(|(part, still)| creature.has(part, *still));
                }
            }
            Answer::Floor(floor) => search.lay(self.raid.level(), floor)?,
        }
        Ok(())
    }

    /// The player begins to go through something.
    fn has_opened(&mut self, at: Where, manager: &Manager) {
        match at {
            Where::Body(who, _) => self.raid.search(Some(who)),
            Where::Container(number) => {
                let kind = self.raid.level().containers[usize::from(number)].kind;
                tracing::info!(event = events::CONTAINER_OPENED, number, kind);
                self.raid.open(number);
            }
            Where::Friend(_) | Where::Floor(_) => self.raid.search(None),
        }
        self.weapons.let_go();
        manager.set_mouse_captured(false);
    }

    fn has_closed(&mut self, manager: &Manager) {
        self.raid.close();
        manager.set_mouse_captured(self.menu.is_none());
    }

    /// Say what has become of something that the player wanted to use.
    fn treat(&mut self) {
        let player = self.player();
        let is_busy = player.treating.is_some();
        let is_well = player.health.left == Health::PERSON;
        let Some(search) = &mut self.search else {
            return;
        };
        for (medicine, helps) in search.used() {
            if helps {
                tracing::info!(event = events::PLAYER_TREATS, heals = medicine.heals);
                let (_, volume) = self.stage.settings().volumes();
                self.sounds.found(volume);
            } else if is_busy {
                search.say("One thing at a time");
            } else if is_well {
                search.say("You are not hurt");
            } else {
                search.say("That takes a medkit");
            }
        }
    }

    fn stop_search(&mut self, manager: &Manager) {
        let Some(search) = self.search.as_mut().filter(|search| search.is_open()) else {
            return;
        };
        search.end();
        self.attend(manager);
        self.has_closed(manager);
    }

    /// These are on the player's own hands and before their eyes from now on.
    fn dress(
        &mut self,
        gloves: Option<&'static str>,
        goggles: Option<&'static str>,
        manager: &Manager,
    ) -> Result<()> {
        self.hands.wear(gloves, manager)?;
        self.goggles.wear(goggles.and_then(placeholders::night));
        Ok(())
    }

    /// The weapon in one of the two places is another from now on.
    fn carry(&mut self, place: u8, gun: Option<&Gun>, manager: &Manager) -> Result<()> {
        self.hands.carry(place.into(), gun, manager)?;
        self.sounds.carry(place.into(), gun, self.stage.sound())?;
        let weapon = gun.map_or("none", |gun| gun.folder);
        tracing::info!(event = events::WEAPON_CARRIED, place, weapon);
        // Nothing of the one before is left to be seen.
        let now = self.player().hands;
        self.before.players[self.me].hands = now;
        self.weapons.out = now.out();
        Ok(())
    }

    /// Go through what is open.
    fn search(&mut self, delta: f32, manager: &Manager) {
        let mut input = Input::read(manager, &self.stage.settings().keys);
        self.pointer = input.pointer;
        let held = self.player().grenades.held();
        let Some(search) = &mut self.search else {
            return;
        };
        self.settling
            .update((None, search.is_sure()), &mut input, delta);
        search.update(&input, held, delta);
        match search.swap() {
            Ok(Some((gun, sound))) => {
                let (_, volume) = self.stage.settings().volumes();
                self.sounds.swap(gun, sound, volume);
            }
            Ok(None) => {}
            Err(error) => return self.stage.fail(error),
        }
        if search.has_clicked() {
            let (_, volume) = self.stage.settings().volumes();
            self.sounds.round(volume);
        }
        let step = self.raid.state().step + 1;
        if let Some(script) = &self.script {
            if script.takes(step) {
                search.take_all();
            }
            if script.drops(step) {
                search.drop_one();
            }
        }
        self.attend(manager);
        self.treat();
        let kept_up = self.search.as_mut().map(|search| search.keep_up(manager));
        if let Some(Err(error)) = kept_up {
            return self.stage.fail(error);
        }
        let list_closed = input.back && self.search.as_mut().is_some_and(Search::close_list);
        let is_used = self.search.as_ref().is_some_and(Search::has_used_key);
        let done = input.back || input.inventory || (input.search && !is_used);
        if done && !list_closed {
            self.stop_search(manager);
        }
    }

    /// The player learns from killing this one.
    fn learn(&mut self, who: u8) {
        if self.range.is_some() {
            return;
        }
        let Some(cast) = &self.cast else { return };
        // There is nothing to learn from a deer.
        if cast.npc(who.into()).is_game() {
            return;
        }
        let experience = cast.npc(who.into()).experience;
        self.earned.add(experience);
        tracing::info!(event = events::EXPERIENCE_EARNED, experience);
        if !self.raid.is_alone() {
            return;
        }
        self.stage.change_character(|one| {
            one.earn(experience);
            one.record.kills += 1;
        });
    }

    /// Count the way that the player went in this step, and the time.
    fn count(&self, before: Vec3, now: Vec3) {
        let mut way = now - before;
        way.y = 0.0;
        self.stage.change_character(|one| {
            one.record.metres += f64::from(way.length());
            one.record.seconds += 1.0 / f64::from(STEP_RATE);
        });
    }

    /// Out of the raid, with everything found.
    fn escape(&mut self, manager: &Manager) {
        self.stop_search(manager);
        self.gone = Some(0.0);
        self.weapons.let_go();
        if let Some(under_way) = &mut self.under_way {
            under_way.outcome = "escaped";
        }
        if !self.raid.is_alone() {
            return;
        }
        let mut looted = 0;
        let home = self.things.as_mut();
        let home = home.map(|things| things.leave(self.me, &mut self.raid));
        let home = home.transpose().unwrap_or_else(|error| {
            self.stage.fail(error);
            None
        });
        if let (Some(_), Some(pack)) = (self.search.take(), home.flatten()) {
            let new = |(kind, now): (String, usize)| {
                now.saturating_sub(self.brought.get(&kind).copied().unwrap_or(0))
            };
            looted = pack.carried().into_iter().map(new).sum();
            self.report(Some(&pack));
            if let Err(error) = pack.send_home() {
                file::failed(&error);
            }
            self.stage.bring_home(pack);
        }
        self.stage.change_character(|one| {
            one.record.escapes += 1;
            one.record.looted += looted as u32;
        });
        self.stage.save_character();
    }

    /// Whoever dies, gives up or closes the window loses what they had with them but for what is secured, and at once, so
    /// that closing the game does not help. Only a crash costs nothing.
    fn lose(&mut self) {
        let is_over = self.gone.is_some() || std::mem::replace(&mut self.has_lost, true);
        if is_over || !self.raid.is_alone() || std::thread::panicking() {
            return;
        }
        let Some(search) = &self.search else { return };
        let kept = search.lost();
        if let Err(error) = kept.send_home() {
            file::failed(&error);
        }
        self.stage.bring_home(kept);
    }

    /// Tell of the raid, now that it is over. `pack` is what comes out of it: without one that is what
    /// is secured.
    fn report(&mut self, pack: Option<&Locker>) {
        if pack.is_none() {
            self.lose();
        }
        if let (Some(report), Some(end)) = (&self.report, self.raid.finish()) {
            let kept = self.search.as_ref().map(Search::lost);
            report.over(end, pack.or(kept.as_ref()));
        }
    }

    /// Tell the server that the player gives up, if they are still in a raid there.
    fn let_go(&mut self) {
        let is_over = self.gone.is_some() || self.pain.is_dead();
        let people = self.stage.online().people();
        if let (Some(live), Some(people), false) = (self.raid.live(), people, is_over) {
            people.leave(live.begins().raid);
        }
    }

    /// The server may say that a raid with others is over while it goes on here, or have the player in
    /// it with another game. Then there is nothing to see any more.
    fn look_whether_it_ended(&mut self, delta: f32) {
        let is_over = self.gone.is_some() || self.pain.is_dead();
        let Some(live) = self.raid.live().filter(|_| !is_over) else {
            return;
        };
        let known = self
            .stage
            .online()
            .people()
            .map(|people| people.known().raid);
        if !live.is_elsewhere() && !matches!(known, Some(Raids::Nowhere)) {
            self.ended = 0.0;
            return;
        }
        // How it ended may still be on its way.
        self.ended += delta;
        if self.ended > ENDS {
            self.stage.show(menus::scene::NAME);
        }
    }

    /// There is a page now, and the pointer lies wherever it is put.
    fn show_pointer(&mut self, manager: &Manager) {
        manager.set_mouse_captured(false);
        let pointer = (manager.get_mouse_x() as f32, manager.get_mouse_y() as f32);
        self.settling.begin(pointer);
    }

    fn input(&mut self, delta: f32, manager: &Manager) -> Keys {
        if let Some(pages) = &mut self.menu {
            let mut input = Input::read(manager, &self.stage.settings().keys);
            let there = (Some(pages.asks()), false);
            self.settling.update(there, &mut input, delta);
            if let Some(range) = &self.range {
                on_range::fill_in(range, pages, self.raid.state().players[self.me].hands.out());
            }
            let outcome = pages.update(&input);
            if let Some(outcome) = outcome {
                self.follow(outcome, manager);
            }
            return Keys::default();
        }
        let ends = [
            (self.pain.is_dead(), self.pain.is_over(), Screen::Died),
            (self.gone.is_some(), self.gone > Some(GOES), Screen::Escaped),
        ];
        if let Some((_, is_over, screen)) = ends.into_iter().find(|(has_ended, ..)| *has_ended) {
            if is_over {
                let mut pages = Pages::new(&[screen]);
                let mut lines = pages.page().lines.clone();
                if let Some(killer) = &self.killer {
                    lines.insert(0, killer.clone());
                }
                lines.extend(self.earned.lines(&self.stage.character()));
                pages.say(lines);
                self.menu = Some(pages);
                self.show_pointer(manager);
            }
            return Keys::default();
        }
        let step = self.raid.state().step + 1;
        let script = self.script.as_ref();
        let scripted = script.is_some_and(|script| script.searches(step));
        let opens = script.is_some_and(|script| script.opens(step));
        if self.is_searching() {
            self.search(delta, manager);
            if scripted || opens {
                self.stop_search(manager);
            }
            return Keys::default();
        }
        if self.range.is_some() && self.try_out(delta, manager, [scripted, opens]) {
            return Keys::default();
        }
        let settings = self.stage.settings();
        let bindings = &settings.keys;
        if (scripted || bindings.is_pressed(Action::Search, manager))
            && let Some((near, _)) = self.near()
        {
            self.begin_search(Some(near), manager);
            return Keys::default();
        }
        if opens || bindings.is_pressed(Action::Inventory, manager) {
            self.begin_search(None, manager);
            return Keys::default();
        }
        if manager.is_key_pressed(keys::ESCAPE) {
            self.menu = Some(Pages::new(&[Screen::Paused]));
            self.weapons.let_go();
            self.show_pointer(manager);
            return Keys::default();
        }
        self.weapons.read(bindings, manager, settings.aim_stays);
        if bindings.is_pressed(Action::Light, manager) {
            self.switch();
        }
        if bindings.is_pressed(Action::Goggles, manager) {
            self.turn_goggles();
        }
        let moved = manager.get_mouse_delta();
        // As much slower as things look larger.
        let slower = 1.0 + (CLOSER - 1.0) * self.aimed();
        self.aim.turn(
            moved.x,
            moved.y,
            settings.sensitivity * slower / self.through.zoomed(),
        );
        let keys = Keys::read(bindings, manager);
        self.stance.read(keys, bindings, manager, delta);
        keys
    }

    /// Switch what shines on the gun on or off.
    fn switch(&mut self) {
        if !self.can_shine {
            return self.effects.say("No light on this gun");
        }
        self.weapons.light = !self.weapons.light;
        let (_, volume) = self.stage.settings().volumes();
        let out = self.player().hands.out();
        self.sounds.swap(Some(out.into()), "selector", volume);
        tracing::debug!(event = events::LIGHT_SWITCHED, on = self.weapons.light);
    }

    /// Whether goggles can stay down behind the sight that is used now.
    fn has_room(&self) -> bool {
        let hands = &self.player().hands;
        let magnified = hands.has_magnifier() && hands.aside() < 0.5;
        let looks = match magnified {
            _ if hands.canted() >= 0.5 => LooksAt::Canted,
            true => LooksAt::Magnified,
            false => LooksAt::First,
        };
        self.hands.has_room(hands.out().into(), looks)
    }

    /// No eye with goggles gets close to a sight behind which they have no room, unless the other eye is free for it.
    /// They are turned up first, then the gun comes up, and they only come down again once it is down.
    fn make_room(&mut self, command: &mut Command) {
        let hands = &self.player().hands;
        let is_close = !self.goggles.leaves_an_eye() && !self.has_room();
        let aims = command.aiming || hands.aimed() > 0.0;
        let lifts = command.goggles && is_close && aims;
        if lifts {
            command.goggles = false;
            command.aiming &= self.goggles.are_up();
        }
        if lifts != self.lifted && self.goggles.has_any() {
            let (_, volume) = self.stage.settings().volumes();
            self.sounds
                .swap(Some(command.weapon.into()), "selector", volume);
            if lifts {
                self.effects.say("Sight too close for the goggles");
            }
        }
        self.lifted = lifts;
    }

    /// Turn what is on the helmet down before the eyes, or up.
    fn turn_goggles(&mut self) {
        if !self.goggles.has_any() {
            return self.effects.say("No goggles on your helmet");
        }
        self.weapons.goggles = !self.weapons.goggles;
        let (_, volume) = self.stage.settings().volumes();
        let out = self.player().hands.out();
        self.sounds.swap(Some(out.into()), "selector", volume);
        tracing::debug!(event = events::GOGGLES_TURNED, down = self.weapons.goggles);
    }

    /// How everything is seen now, with the eye here and this much light from one's own shot.
    fn vision(&mut self, eye: Vec3, shining: &[Shining], delta: f32) -> Vision {
        let light = [1.0, -1.0].map(|up| self.lights.at(eye, Vec3::new(0.0, up, 0.0)));
        // The moon is only on one side of everything, and what lies in shadow matters.
        let light = light.map(|light| light.iter().sum::<f32>() / 3.0);
        // The lamps of the range blind no goggles, so that one can try them there.
        let open = if self.range.is_some() { 0.0 } else { light[0] };
        let light = [light[0].min(light[1]), open];
        let is_down = self.player().goggles && !self.player().health.is_dead();
        self.goggles.follow(is_down, light, delta);
        let is_scoped = self.through.hides();
        let is_thermal = is_scoped && self.through.thermal;
        let has_room = self.has_room();
        // Whoever has a free eye takes that one for a scope that is too close for the other.
        let goggles = match self.goggles.sees() {
            _ if is_thermal || is_scoped && !has_room && self.goggles.leaves_an_eye() => Sees::Eye,
            sees => sees,
        };
        let has_goggles = goggles != Sees::Eye;
        // No light blinds what only sees warmth.
        let is_night = matches!(goggles, Sees::Night { .. });
        // Of the finer picture, in which the world is drawn.
        let picture = &self.stage.manager;
        let shape = picture.get_screen_width() as f32 / picture.get_screen_height().max(1) as f32;
        let lines = WORLD_HEIGHT as f32;
        let pixels = [(lines * shape).round(), lines];
        let flash = self.effects.light(self.raid.state().step);
        let level = self.raid.level();
        let torches = shining.iter().filter(|one| one.shines.kind == Shine::Torch);
        let torches = torches.filter(|one| level.is_open(one.at, eye));
        let veil = self
            .veil
            .follow(torches.map(|one| [one.at, one.ahead]), flash, eye, delta);
        Vision {
            sees: goggles,
            round: self.goggles.round(pixels),
            bare: has_goggles && self.goggles.leave_a_view(),
            veil: if is_night {
                veil.max(self.goggles.glare())
            } else {
                0.0
            },
            // Two pictures one behind the other, neither of which is where the eye wants it.
            blur: if has_goggles && is_scoped && !has_room {
                1.0
            } else {
                0.0
            },
        }
    }

    /// How everything is seen in the glass of a scope, if the rest is seen like this.
    fn see_in_glass(&self, all: Vision, around: Look) -> (Vision, Look) {
        let sees = match self.through.thermal && self.through.scoped > 0.0 {
            true => Sees::Heat,
            false => all.sees,
        };
        let vision = Vision { sees, ..all };
        let (air, settings) = (self.stage.air(), self.stage.settings());
        let look = vision.look(settings.look(&air));
        let inside = (vision, look, vision.furthest(&air));
        let around = (all, around, all.furthest(&air));
        self.glass.see([inside, around], self.time);
        (vision, look)
    }

    /// How near the eye is to the sights right now, from 0 to 1.
    fn aimed(&self) -> f32 {
        let (before, now) = (self.before.players[self.me].hands, self.player().hands);
        between(before.aimed(), now.aimed(), self.clock.part())
    }

    /// Where the player really looks. While aiming, that is not quite where they want to.
    fn looking(&self) -> Aim {
        self.aim.breathing(self.time, self.aimed())
    }

    fn follow(&mut self, outcome: Outcome, manager: &Manager) {
        match outcome {
            Outcome::Opened(screen) => {
                tracing::info!(event = events::SCREEN_OPENED, screen = screen.name());
                self.stage.store().save();
            }
            Outcome::Adjust(setting, up) => self.stage.adjust(setting, up),
            Outcome::Slide(setting, percent) => self.stage.slide(setting, percent),
            Outcome::Bind(action, bind) => {
                let moved = self.stage.bind(action, bind);
                if let Some(pages) = &mut self.menu {
                    pages.tell(moved);
                }
            }
            Outcome::UsualKeys => self.stage.usual_keys(),
            Outcome::Resume => {
                self.menu = None;
                manager.set_mouse_captured(true);
            }
            Outcome::Abandon if self.range.is_some() => self.stage.show(menus::scene::NAME),
            Outcome::SetUp => {
                self.set_up();
                self.menu = None;
                manager.set_mouse_captured(true);
            }
            Outcome::Round(round) => self.choose_round(round, manager),
            Outcome::Abandon => {
                self.report(None);
                self.let_go();
                if let Some(under_way) = self.under_way.as_mut().filter(|_| self.gone.is_none()) {
                    under_way.outcome = match self.pain.is_dead() {
                        true => "died",
                        false => "abandoned",
                    };
                }
                self.under_way = None;
                self.stage.show(menus::scene::NAME);
            }
            Outcome::Exit => manager.close(),
            // Those are in the main menu.
            Outcome::Start(..)
            | Outcome::Range
            | Outcome::Refused
            | Outcome::Spend(_)
            | Outcome::Wear(..)
            | Outcome::Deal(..)
            | Outcome::Make(_) => {}
        }
    }

    /// Where a script looks that follows somebody: at their head, and at the middle of the
    /// way out.
    fn followed(&self) -> Option<Aim> {
        let now = self.raid.state();
        let eye = now.players[self.me].eye();
        let enemies = now.enemies.iter().flatten();
        let heads = enemies
            .filter(|enemy| !enemy.is_dead())
            .map(|enemy| enemy.position + Vec3::new(0.0, enemy.kind().eyes, 0.0));
        let nearest = heads.min_by(|a, b| (*a - eye).length().total_cmp(&(*b - eye).length()));
        let out = now
            .nearest_portal(eye)
            .map(|portal| portal.position + Vec3::new(0.0, 1.2, 0.0));
        let to = nearest.or(out)? - eye;
        let pitch = to.y.atan2(to.x.hypot(to.z)).to_degrees();
        Some(Aim::new(to.x.atan2(-to.z).to_degrees(), pitch))
    }

    /// What a script does that fights: it aims at the nearest one in sight, at the head if that
    /// is all there is of them.
    fn fought(&self) -> Option<Aim> {
        let now = self.raid.state();
        let eye = now.players[self.me].eye();
        let alive = now.enemies.iter().flatten().filter(|one| !one.is_dead());
        let seen = alive.filter_map(|one| {
            let head = one.feet() + Vec3::new(0.0, one.kind().eyes, 0.0);
            let is_open = |at: &Vec3| self.raid.level().is_seen(eye, *at);
            [one.middle(), head].into_iter().find(is_open)
        });
        let to = seen.min_by(|a, b| (*a - eye).length().total_cmp(&(*b - eye).length()))? - eye;
        let pitch = to.y.atan2(to.x.hypot(to.z)).to_degrees();
        Some(Aim::new(to.x.atan2(-to.z).to_degrees(), pitch))
    }

    /// For a script that wants to see all of a raid.
    fn protect(&mut self) {
        let all = Armour {
            holds: 9999,
            rating: 250,
        };
        self.raid.wear([all; 4], Default::default());
        let hands = &self.player().hands;
        let inside = [0, 1].map(|place| {
            let magazine = hands.loaded(place)?.magazine?;
            let rounds = magazine.holds;
            Some(Magazine { rounds, ..magazine })
        });
        let chambers = [0, 1].map(|place| hands.loaded(place)?.ready());
        let is_low = hands.loaded(0).and_then(|loaded| loaded.magazine);
        if is_low.is_some_and(|magazine| magazine.rounds * 4 < magazine.holds) {
            self.raid.restock(Vec::new(), [0; KINDS], inside, chambers);
        }
    }

    fn step(&mut self, keys: Keys) {
        *self.before = self.raid.snapshot();
        let next = self.before.step + 1;
        let has = |act: fn(&Script, u64) -> bool| {
            let script = self.script.as_ref();
            script.is_some_and(|script| act(script, next))
        };
        let (fights, is_proof) = (has(Script::fights), has(Script::is_proof));
        if is_proof {
            self.protect();
        }
        let target = self.fought().filter(|_| fights);
        self.aim = target.unwrap_or(self.aim);
        let script = self.script.as_ref();
        if script.is_some_and(|script| script.follows(self.before.step + 1)) {
            self.aim = self.followed().unwrap_or(self.aim);
        }
        let mut weapons = self.weapons;
        // Not behind the menu.
        weapons.aiming = (weapons.aiming && self.menu.is_none()) || self.always_aiming;
        let mut command = keys.command(&self.looking(), weapons);
        command.posture = self.stance.posture;
        let step = self.before.step + 1;
        if let Some(script) = &self.script {
            script.press(step, &mut command);
        }
        command.turn *= self.hands.up(command.weapon.into());
        command.aiming |= fights;
        command.fire |= target.is_some() && step % FIGHTS == 0;
        self.make_room(&mut command);
        self.weapons.seen();
        let mut commands = Commands::default();
        commands[usize::from(self.me)] = Some(command);
        if let Some(acting) = &mut self.acting {
            acting.command(&self.raid, self.me, &mut commands);
        }
        let mut told = self.raid.step_all(&commands);
        self.stay_well(&mut told);
        self.note(&told);
        let (_, volume) = self.stage.settings().volumes();
        let (before, now) = (&self.before, self.raid.snapshot());
        // The wind is loud on the tops, and in the clouds one hears who walks there.
        let ears = now.players[self.me].eye();
        let hidden = self
            .raid
            .level()
            .clouds
            .is_some_and(|all| all.now().has(ears));
        self.sounds.hush(if hidden { WIND_IN_CLOUDS } else { 1.0 });
        self.sounds.step(
            self.raid.level(),
            [before, &now],
            &told,
            command.fire,
            self.aim.yaw,
            volume * self.blasts.hears(),
        );
        self.tracers.follow(&now, &told, self.raid.level());
        for &Told { who, event } in &told {
            if let Some(who) = who.filter(|who| *who != self.me) {
                self.follow_friend(who, &event);
                continue;
            }
            let event = match event {
                Event::WaveComes { number } => Event::WaveComes {
                    number: number + self.skipped,
                },
                event => event,
            };
            let open = self.raid.state().portals.iter().flatten().count();
            self.effects.count_ways_out(open);
            self.effects.follow(&event, step);
            match event {
                Event::Footstep { surface, pace } => {
                    tracing::trace!(event = events::FOOTSTEP, surface = ?surface, pace = ?pace);
                }
                Event::Jumped => tracing::debug!(event = events::PLAYER_JUMPED),
                Event::Landed { speed, .. } => {
                    let height = now.players[self.me].position.y;
                    tracing::debug!(event = events::PLAYER_LANDED, speed_mps = speed, height);
                }
                Event::Bumped { speed } => {
                    tracing::debug!(event = events::PLAYER_BUMPED, speed_mps = speed);
                }
                Event::Fired {
                    weapon, kick, last, ..
                } => {
                    self.recoil.add(kick);
                    tracing::debug!(event = events::SHOT_FIRED, weapon, last);
                }
                Event::Lobbed {
                    who,
                    from,
                    to,
                    flies,
                } => {
                    self.shells.push(Shell::new([from, to], step, flies));
                    tracing::debug!(event = events::ENEMY_ACTED, who, did = "Lobbed");
                }
                Event::Burst { at, .. } => {
                    self.burst(at, &SHELL, false);
                    tracing::debug!(event = events::ENEMY_ACTED, did = "Burst");
                }
                Event::Exploded { what, at, .. } => {
                    self.go_off(what, at);
                    tracing::debug!(event = events::BLAST, what = ?what, x = at.x, y = at.y, z = at.z);
                }
                Event::Pinned { .. }
                | Event::Unpinned { .. }
                | Event::Cooks { .. }
                | Event::Thrown { .. }
                | Event::GrenadeChosen { .. } => {
                    tracing::debug!(event = events::GRENADE_HANDLED, what = ?event);
                }
                Event::Bounced { .. } | Event::Rolled { .. } => {}
                Event::Beneath { is_under } => {
                    tracing::debug!(event = events::LAUNCHER_CHOSEN, is_under);
                }
                Event::Struck { hit } => {
                    self.mark(&hit);
                    tracing::trace!(event = events::SHOT_STRUCK, block = ?hit.block);
                }
                Event::Ejected => self.casing = true,
                Event::DryFired => tracing::debug!(event = events::DRY_FIRED),
                Event::Swung => tracing::debug!(event = events::STRIKE_SWUNG),
                Event::Knocked { hit } => {
                    tracing::debug!(event = events::STRIKE_KNOCKED, block = ?hit.block);
                }
                Event::Handled { stage } => {
                    tracing::debug!(event = events::GUN_HANDLED, stage = ?stage);
                }
                Event::Checked { magazine } => {
                    tracing::debug!(event = events::MAGAZINE_CHECKED, magazine = ?magazine);
                }
                Event::Counted { magazine } => {
                    tracing::debug!(event = events::MAGAZINE_COUNTED, magazine = ?magazine);
                }
                Event::ChamberSeen { round, spent } => {
                    tracing::debug!(event = events::CHAMBER_SEEN, round, spent);
                }
                Event::SightSet { setting } => {
                    tracing::debug!(event = events::SIGHT_SET, setting);
                    self.effects.say(
                        self.hands
                            .says(now.players[self.me].hands.out().into(), setting),
                    );
                }
                Event::Ranged { metres } => {
                    let hands = now.players[self.me].hands;
                    // It stands in a scope, but not in any other sight.
                    if hands.is_under() || !self.hands.has_scope(hands.out().into()) {
                        self.effects.say(format!("{metres} m"));
                    }
                    tracing::debug!(event = events::SCOPE_RANGED, metres);
                }
                Event::ModeChanged { mode } => {
                    tracing::debug!(event = events::FIRE_MODE_CHANGED, mode = ?mode);
                }
                Event::Refused { why } => {
                    tracing::debug!(event = events::GUN_REFUSED, why = ?why);
                }
                Event::Enemy { who, did, at } => {
                    let away = (at - self.player().position).length();
                    if did == Did::Rammed && away < blasts::RAMS {
                        self.blasts.ram();
                    }
                    if let Some(creature) = self.creatures.get_mut(usize::from(who)) {
                        creature.follow(did);
                    }
                    match did {
                        Did::Stepped { .. } => {}
                        _ => tracing::debug!(event = events::ENEMY_ACTED, who, did = ?did),
                    }
                }
                Event::Wounded {
                    who,
                    at,
                    wound,
                    weak,
                    how,
                } => {
                    self.splash((Some(who), at), &wound, weak, how);
                    let how = tracing::field::debug(how);
                    tracing::debug!(event = events::ENEMY_WOUNDED, who, how, wound = ?wound, weak);
                    if wound.killed {
                        self.learn(who);
                    }
                }
                Event::Crossfire { who, by, at, wound } => {
                    let eye = self.player().eye();
                    let is_machine = self.is_machine(who);
                    self.splashes.add(at, eye, &wound, &self.lights, is_machine);
                    tracing::debug!(event = events::CROSSFIRE, who, by, wound = ?wound);
                }
                Event::Hurt {
                    by,
                    how,
                    wound,
                    from,
                } => {
                    if wound.killed {
                        self.killer = self.killed_by(by, how, from);
                    }
                    let (who, player) = match by {
                        By::Enemy(who) => (Some(who), None),
                        By::Player(who) => (None, Some(who)),
                    };
                    if how == Harm::Quake {
                        let right = if self.raid.state().step % 2 == 0 {
                            1
                        } else {
                            -1
                        };
                        self.recoil.add(Kick {
                            up: JOLT,
                            right: right * JOLT,
                        });
                    }
                    let how = tracing::field::debug(how);
                    tracing::debug!(event = events::PLAYER_HURT, who, player, how, wound = ?wound);
                    self.feel(&wound);
                }
                Event::Hobbled { wound } | Event::Fell { wound } => {
                    if wound.killed {
                        let fell = matches!(event, Event::Fell { .. });
                        let words = if fell { killer::FELL } else { killer::HOBBLED };
                        self.killer = Some(words.into());
                    }
                    let how = Harm::Walking;
                    tracing::debug!(event = events::PLAYER_HURT, how = ?how, wound = ?wound);
                    self.feel(&wound);
                }
                Event::PortalOpened => {
                    for (number, portal) in now.portals.iter().flatten().enumerate() {
                        let at = portal.position;
                        tracing::info!(event = events::PORTAL_OPENED, number, x = at.x, z = at.z);
                    }
                }
                Event::WaveComes { number } => {
                    tracing::info!(event = events::WAVE_CAME, number);
                }
                Event::BossComes { who, again } => {
                    if let Some(cast) = &self.cast {
                        let npc = cast.npc(usize::from(who));
                        let has = if again { "is back" } else { "is here" };
                        self.effects.say(format!("{} {has}", npc.name));
                        tracing::info!(event = events::BOSS_CAME, who = npc.id, again);
                    }
                }
                Event::PortalCloses | Event::Traced { .. } => {}
                Event::PortalClosed => tracing::info!(event = events::PORTAL_CLOSED),
                Event::FloodComes => tracing::info!(event = events::FLOOD_CAME),
                Event::Treated => tracing::info!(event = events::PLAYER_TREATED),
                Event::Escaped => {
                    tracing::info!(event = events::PLAYER_ESCAPED);
                    let manager = self.stage.manager.clone();
                    self.escape(&manager);
                }
            }
        }
        let (before, now) = (self.before.players[self.me], *self.player());
        if !now.health.is_dead() && self.gone.is_none() && self.raid.is_alone() {
            self.count(before.position, now.position);
        }
        let step = self.raid.state().step;
        context::set_step(step);
        if let Some(live) = self.raid.live() {
            let answers = live.answers().into_iter();
            let manager = self.stage.manager.clone();
            self.answer(answers.map(|answer| (None, answer)).collect(), &manager);
        }
        let (raid, acting) = (&mut self.raid, &self.acting);
        let answers = self.things.as_mut().map(|all| {
            let mut answers = Answers::new();
            let down = acting.iter().flat_map(|one| one.puts_down(step, all));
            for (who, asks) in down.collect::<Vec<_>>() {
                answers.extend(all.hear(who, &asks, raid)?);
            }
            answers.extend(all.step(raid)?);
            anyhow::Ok(answers)
        });
        match answers {
            Some(Ok(answers)) => {
                let manager = self.stage.manager.clone();
                self.answer(answers, &manager);
            }
            Some(Err(error)) => self.stage.fail(error),
            None => {}
        }
    }

    /// Something has gone off: fire, dirt and smoke, and what one feels of it.
    fn go_off(&mut self, what: Explosive, at: Vec3) {
        let eye = self.player().eye();
        let feet = self.player().position;
        let level = self.raid.level();
        let under = level.first_hit(at, Vec3::new(0.0, -1.0, 0.0));
        let is_low = (at - under.at).length() < 1.0;
        let open = explosives::open(level, at, feet, eye.y - feet.y);
        if let Some(burst) = blasts::burst(what) {
            self.burst(at, &burst, matches!(what, Explosive::Round(_)));
            self.blasts.feel(&burst, blasts::away(eye, at), open);
        }
        if is_low {
            self.mark(&under);
        }
        let (_, volume) = self.stage.settings().volumes();
        self.sounds.ring(volume * self.blasts.rings());
    }

    /// What is seen of a blast.
    fn burst(&mut self, at: Vec3, burst: &Burst, is_fired: bool) {
        let level = self.raid.level();
        let under = level.first_hit(at + Vec3::new(0.0, 0.1, 0.0), Vec3::new(0.0, -1.0, 0.0));
        let is_low = (at - under.at).length() < 1.0;
        let place = Place {
            at,
            soil: is_low.then(|| crate::render::level::soil(under.block)),
            is_water: is_low && matches!(under.block, Block::Water | Block::Lake),
            lights: &self.lights,
            level,
        };
        self.flames.go_off(burst, is_fired, place);
    }

    fn mark(&mut self, hit: &Hit) {
        let (level, manager) = (self.raid.level(), &self.stage.manager);
        let marked = self.marks.add(hit, level, &self.lights, manager);
        if let Err(error) = marked {
            self.stage.fail(error);
        }
    }

    /// Whether the enemy with this number is one.
    fn is_machine(&self, who: u8) -> bool {
        let cast = self.cast.as_ref();
        cast.is_some_and(|cast| cast.npc(who.into()).is_machine())
    }

    /// An enemy with this number was hit there, maybe at a weak point, or a player.
    fn splash(&mut self, (who, at): (Option<u8>, Vec3), wound: &Wound, weak: bool, how: Harm) {
        let is_machine = who.is_some_and(|who| self.is_machine(who));
        let enemy = who.and_then(|who| self.raid.state().enemies[usize::from(who)].as_ref());
        let has_coils = enemy.is_some_and(|enemy| enemy.kind().air > 0);
        let eye = self.player().eye();
        // Only a bullet strikes sparks from armour.
        let is_blunt = matches!(how, Harm::Blow | Harm::Quake);
        let stopped = if is_blunt { 0 } else { wound.stopped };
        let seen = Wound { stopped, ..*wound };
        self.splashes.add(at, eye, &seen, &self.lights, is_machine);
        if weak && has_coils {
            self.flames.puffs(at, 10);
        } else if weak {
            self.flames.burst(at, if wound.killed { 60 } else { 14 });
        }
    }

    /// Show what another player did, or what happened to them.
    fn follow_friend(&mut self, who: u8, event: &Event) {
        let now = self.raid.state();
        let step = now.step;
        let mut all = self.friends.iter_mut();
        let Some((_, friend)) = all.find(|(number, _)| *number == who) else {
            return;
        };
        friend.follow(event, step);
        let Some(member) = now.players.get(who) else {
            return;
        };
        match *event {
            Event::Struck { hit } => self.mark(&hit),
            Event::Wounded {
                who,
                at,
                wound,
                weak,
                how,
            } => {
                self.splash((Some(who), at), &wound, weak, how);
            }
            Event::Hurt {
                by,
                from,
                how,
                wound,
            } => {
                let chest = member.player.eye() - Vec3::new(0.0, CHEST, 0.0);
                let at = chest + (from - chest).normalized() * 0.2;
                self.splash((None, at), &wound, false, how);
                let how = tracing::field::debug(how);
                let by = tracing::field::debug(by);
                tracing::debug!(event = events::FRIEND_HURT, who, by, how, wound = ?wound);
                if wound.killed {
                    tracing::info!(event = events::FRIEND_DIED, who);
                }
            }
            Event::Escaped => tracing::info!(event = events::FRIEND_ESCAPED, who),
            _ => {}
        }
    }

    /// Draw the other players. Nothing marks them: they are told apart by their looks and what they have
    /// on. Returns what shines on their guns.
    fn show_friends(&self, eye: Vec3, sight: &Sight, time: f32, sees: Sees) -> Vec<Shining> {
        let now = self.raid.state();
        let mut shining = Vec::new();
        for (who, friend) in &self.friends {
            let Some(member) = now.players.get(*who).filter(|one| one.out.is_none()) else {
                friend.leave();
                continue;
            };
            let moment = Moment {
                before: self.before.players.get(*who).unwrap_or(member),
                now: member,
                step: now.step,
                part: self.clock.part(),
            };
            let body = member.player.body();
            let middle = member.player.position + Vec3::new(0.0, body.height / 2.0, 0.0);
            if sight.has(middle, CREATURE) {
                friend.show(&moment, time, eye, (&self.lights, sees));
            } else {
                friend.leave();
            }
            shining.extend(friend.shining(&moment));
        }
        shining
    }

    /// What to say of whoever has killed the player from there. None if nobody knows who that is.
    fn killed_by(&mut self, by: By, how: Harm, from: Vec3) -> Option<String> {
        let metres = (from - self.player().position).length();
        match by {
            By::Enemy(who) => {
                let npc = self.cast.as_ref()?.npc(who.into());
                Some(killer::enemy(npc, how, metres))
            }
            By::Player(who) if usize::from(who) == usize::from(self.me) => {
                Some("Your own shot".into())
            }
            By::Player(who) => {
                let name = &self
                    .raid
                    .live()?
                    .begins()
                    .players
                    .get(usize::from(who))?
                    .name;
                Some(killer::player(name, how, metres))
            }
        }
    }

    /// The player was hurt like this, which may have been the end.
    fn feel(&mut self, wound: &Wound) {
        self.pain.feel(wound);
        self.figure.feel(wound.limb);
        if wound.killed {
            tracing::info!(event = events::PLAYER_DIED);
            if self.raid.is_alone() {
                self.stage.change_character(|one| one.record.deaths += 1);
                self.stage.save_character();
            }
            self.report(None);
        }
    }

    /// Draw what lies on the floor, as far as it can be seen.
    fn show_floor(&mut self, sight: &Sight) -> Result<()> {
        let manager = &self.stage.manager;
        if let Some(things) = self.search.as_mut().and_then(Search::on_the_floor) {
            self.floor.set(things, &self.lights, manager)?;
        }
        self.floor
            .show(sight, &self.lights, self.script.is_some(), manager)
    }

    /// The fire of those that have any: a small one at the lance, or what they spray. And the smoke of machines and hot guns.
    fn burn(&mut self, delta: f32, eye: Vec3) {
        let now = self.raid.state();
        self.shells.retain(|shell| shell.is_there(now.step));
        for shell in &self.shells {
            self.flames.trail(shell.at(now.step), delta);
        }
        for (who, friend) in &mut self.friends {
            let member = now.players.get(*who);
            let out = member.map_or(0, |member| usize::from(member.player.hands.out()));
            if let Some((at, much)) = friend.smokes(out, delta) {
                let light = self.lights.at(at, Vec3::new(0.0, 1.0, 0.0));
                self.flames.wisp(at, much, light, delta);
            }
        }
        for (enemy, creature) in now.enemies.iter().zip(&self.creatures) {
            if let Some(at) = enemy.as_ref().and_then(|enemy| creature.smokes(enemy)) {
                self.flames.smoke(at, delta);
            }
            let Some(enemy) = enemy.as_ref().filter(|enemy| !enemy.is_dead()) else {
                continue;
            };
            let attack = enemy.kind().attack;
            // What is left in his coils.
            if let Some(at) = creature.leaks(enemy) {
                (0..self.flames.clouds(delta * 0.1)).for_each(|_| self.flames.spark(at));
            }
            if let Some(current) = attack.current {
                // As a warning there are few of them, and then all that is live around the one who plays spits.
                let much = match enemy.mood {
                    Mood::Bracing => 0.8,
                    Mood::Quaking => 5.0,
                    _ => 0.0,
                };
                let near = now.players[self.me].position;
                let level = self.raid.level();
                for _ in 0..self.flames.clouds(delta * much) {
                    let mut tries = (0..TRIES).map(|_| {
                        let mut off = || self.flames.aside() * SPARKS;
                        floor_near(level, near + Vec3::new(off(), 0.0, off()))
                    });
                    let is_met = |at: &Vec3| {
                        (*at - enemy.position).length() <= current.reach && is_live(level, *at)
                    };
                    if let Some(at) = tries.by_ref().flatten().find(is_met) {
                        self.flames.spark(at);
                    }
                }
            }
            let runs = match enemy.mood {
                Mood::Quaking => attack.quake,
                Mood::Stamping => attack.stamp,
                _ => None,
            };
            if let Some(quake) = runs {
                let front = (f32::from(enemy.since) + self.clock.part()) * STEP * quake.speed;
                let is_there = front <= quake.reach + 1.0;
                let many = if is_there {
                    self.flames.clouds(delta)
                } else {
                    0
                };
                for _ in 0..many {
                    let level = self.raid.level();
                    let far = (front + self.flames.aside() * 0.5).clamp(0.8, quake.reach);
                    let ahead = enemy.ahead();
                    let side = Vec3::new(-ahead.z, 0.0, ahead.x);
                    let wide = quake.wide.acos() * self.flames.aside();
                    let way = ahead * wide.cos() + side * wide.sin();
                    let over = enemy.position + Vec3::new(0.0, 0.7, 0.0);
                    if level.is_open(over, over + way * far) {
                        let ground = level.first_hit(over + way * far, Vec3::new(0.0, -1.0, 0.0));
                        self.flames.dust(ground.at);
                    }
                }
            }
            let Some(spray) = enemy.kind().attack.spray else {
                continue;
            };
            let (middle, nozzle) = (enemy.nozzle(), creature.nozzle());
            if enemy.mood == Mood::Spraying {
                let mut to = now.players[self.me].eye() - middle;
                let far = Vec3::new(to.x, 0.0, to.z).length().max(1.0);
                to = enemy.ahead() + Vec3::new(0.0, to.y / far, 0.0);
                let ahead = to.normalized();
                let at = nozzle.unwrap_or(middle + ahead * LANCE);
                let fire = [middle, at, ahead];
                self.flames
                    .spray(fire, spray.reach, self.raid.level(), eye, delta);
            } else if let Some(at) = nozzle {
                self.flames.pilot(at, delta);
            }
        }
    }

    fn show(&mut self, delta: f32) {
        let settings = self.stage.settings();
        let (before, now) = (self.before.players[self.me], *self.player());
        let step = self.raid.state().step;
        let fallen = self.pain.fallen();
        let mut eye = before.eye().lerp(now.eye(), self.clock.part());
        eye.y -= self.effects.dipped() * DIPS;
        eye.y = between(eye.y, now.position.y + FALLEN, fallen);
        let (part, aimed) = (self.clock.part(), self.aimed());
        // The rules let shots go there, too.
        let sway = swayed(before.sways(), now.sways(), part);
        let looking = self.looking();
        let looking = Aim::new(looking.yaw + sway.right, looking.pitch + sway.up);
        let heaved = [before, now].map(|player| {
            let heaving = player.injuries.heaving;
            heaving.risen() * heaving.much()
        });
        let heaved = between(heaved[0], heaved[1], part);
        eye.y += heaved * HEAVES * (1.0 - fallen);
        let closer = 1.0 + (CLOSER - 1.0) * aimed;
        let (out, setting) = (now.hands.out().into(), now.hands.on_the_gun().setting());
        let canted = between(before.hands.canted(), now.hands.canted(), part);
        let aside = between(before.hands.aside(), now.hands.aside(), part);
        let looks = [aimed, canted, aside];
        self.through = self.hands.look_through(out, setting, looks, delta);
        let half = (settings.field_of_view * closer / 2.0).to_radians().tan();
        // Only what is in the glass is nearer.
        let zoomed = (half / self.through.zoomed()).atan().to_degrees() * 2.0;
        let field = half.atan().to_degrees() * 2.0;
        self.camera.set_fovy(field);
        // Straight from the mouse and not from the rules, so that aiming never lags.
        let over = between(before.leaning.over(), now.leaning.over(), part);
        let roll = if settings.lean_tilts {
            over * ROLL
        } else {
            0.0
        };
        let roll = between(roll, FALLEN_ROLL, fallen);
        // Nobody is dazed in a menu, or when it is over for them.
        let is_there = self.menu.is_none() && self.gone.is_none() && !self.pain.is_dead();
        let dazed = if is_there { settings.shake } else { 0.0 };
        let [up, right, over] = self.blasts.shaken(self.time, dazed);
        let pitch = (looking.pitch + up) * (1.0 - fallen);
        let head = Head {
            eye,
            yaw: looking.yaw + right,
            pitch,
            roll: roll + over,
        };
        view::aim(&self.camera, head);
        let air = self.air.at(self.raid.time());
        self.lights.become_(&air);
        let clouds = self.raid.level().clouds.zip(air.clouds);
        let clouds = clouds.map(|(all, looks)| (all.at(step, part), looks.color));
        if let Some(sky) = &self.sky {
            sky.show(head.eye, &air, clouds);
        }
        // Where the others are does not depend on how they are seen, but their lights are part of that.
        let shining = std::mem::take(&mut self.shining);
        let vision = self.vision(eye, &shining, delta);
        self.stage.see(vision, self.time);
        self.hands.see(&vision, self.time);
        if let Some(sky) = &self.sky {
            sky.see(&vision, self.time);
        }
        self.stage.set_air(air.with_daylight(self.lights.day(eye)));
        self.stage.shader.time(self.time);
        self.stage.shader.clouds(clouds, eye);
        let hazes = self.flames.airs().hazes();
        self.stage.shader.hazes(&hazes);
        if let Some(sky) = &self.sky {
            sky.hazes(&hazes);
        }
        let mut waves = (self.flames.airs()).waves((&head, field), self.raid.level());
        let much = self.stage.settings().shake;
        waves.iter_mut().for_each(|wave| wave.shifts *= much);
        self.stage.screen.bend(&waves);
        (self.stage.screen).double(self.blasts.doubled(self.time, dazed));
        let look = self.stage.look();
        let picture = &self.stage.manager;
        let (in_glass, look_in_glass) = self.see_in_glass(vision, look);
        // Bodies are only marked as warm while there is a glass that shows it.
        let bodies = in_glass.sees;
        let sight = Sight::new(
            eye,
            head.turn(Vec3::new(0.0, 0.0, -1.0)),
            field,
            picture.get_screen_width() as f32 / picture.get_screen_height().max(1) as f32,
            look.fog_range[1].max(look_in_glass.fog_range[1]),
        );
        if let Err(error) = self.shown.follow(eye, &self.stage.manager) {
            tracing::warn!(event = events::GROUND_MISSING, error = %format!("{error:#}"));
        }
        self.shown.see(&sight);
        if let Err(error) = self.show_floor(&sight) {
            self.stage.fail(error);
        }
        let time = (step as f32 + part) * STEP;
        let present = self.raid.snapshot();
        self.behind.next();
        let mut lamps = Vec::new();
        for (who, creature) in self.creatures.iter_mut().enumerate() {
            let Some(now) = &present.enemies[who] else {
                creature.hide();
                continue;
            };
            creature.is_now(now.before());
            // Somebody else can have the number now.
            let before = self.before.enemies[who].as_ref();
            let same = before.filter(|before| before.before() == now.before());
            // Whoever is behind the eye, a hill or the fog costs no time.
            let is_seen = sight.has(now.middle(), CREATURE)
                && !self.behind.has(who, now, eye, self.raid.level());
            if is_seen {
                let lights = (self.raid.level(), &*self.lights, bodies);
                creature.show(same.unwrap_or(now), now, part, time, eye, lights);
            } else {
                creature.leave();
            }
            let steps = [same.unwrap_or(now), now];
            // One sees its light before one sees it.
            if (now.position - eye).length() < LAMPS {
                lamps.extend(creature.shining(steps, [part, time]));
            }
            if self.range.is_none() {
                creature.glow(
                    steps,
                    [part, time],
                    self.raid.level(),
                    eye,
                    (field, vision.sees),
                );
            }
        }
        let mut shining = self.show_friends(eye, &sight, time, bodies);
        shining.extend(lamps);
        self.glow = (self.gates).show(&present.portals, eye, &self.stage.shader);
        // There is one light that changes, and the way out needs it more than a dying lamp.
        if let Some((at, bright)) = self.shown.flicker(self.time, eye)
            && !present.is_open()
        {
            let glow = SODIUM.map(|channel| channel * bright * DYING);
            self.stage.shader.glow(at, glow);
            let away = eye - at;
            self.glow = glow.map(|much| much / (1.0 + away.dot(away) * 0.5));
        }
        self.distant.show(&self.raid, eye, field, self.time);
        self.tracers
            .show(self.raid.level(), eye, field, time, look.fog_range[1]);
        let live = [&*self.before, &present].map(|state| &state.live);
        let held = present.enemies.iter().zip(&self.creatures);
        let held = held.filter_map(|(enemy, creature)| creature.about_to_throw(enemy.as_ref()?));
        let friends = self.friends.iter().filter(|(who, _)| *who != self.me);
        let friends =
            friends.filter_map(|(who, friend)| friend.about_to_throw(present.players.get(*who)?));
        self.thrown
            .show(live, held.chain(friends), part, &self.lights);
        self.burn(delta, eye);
        let (at, fire) = self.flames.light(time);
        self.stage.shader.fire(at, fire);
        let away = eye - at;
        for (own, fire) in self.glow.iter_mut().zip(fire) {
            *own += fire / (1.0 + away.dot(away) * 0.5);
        }
        // As far as it has come, also between two steps.
        let doing = now.hands.doing().map(|doing| {
            let done = (f32::from(doing.done) - 1.0 + part).max(0.0);
            (doing.stage, done / f32::from(doing.takes))
        });
        let fired = self.effects.fired(step, now.hands.out());
        // Somebody before a gun moves it aside for its owner, who still can shoot.
        let near = self.creatures.iter().filter_map(Creature::near);
        let near = near.fold(f32::INFINITY, f32::min);
        let thrown = between(before.hands.recoiling(), now.hands.recoiling(), part);
        let up = between(PRESSED, PRESSED_SHOOTING, aimed.max(thrown.min(1.0)));
        let wanted = ((PRESSED_AT - near) / (PRESSED_AT - CLEAR)).clamp(0.0, 1.0) * up;
        let [down, up] = PRESSES.map(|much| much * delta);
        self.pressed += (wanted - self.pressed).clamp(-down, up);
        let ejects = std::mem::take(&mut self.casing).then(|| self.effects.shots());
        let holding = Holding {
            out: now.hands.out().into(),
            raised: if before.hands.out() == now.hands.out() {
                between(before.hands.raised(), now.hands.raised(), part)
            } else {
                now.hands.raised()
            } * (1.0 - fallen)
                * (1.0 - now.treating.map_or(0.0, |treating| treating.lowered()))
                * (1.0
                    - now
                        .grenades
                        .throwing()
                        .map_or(0.0, |throwing| throwing.lowered())),
            aimed,
            canted,
            aside,
            setting,
            through: self.through,
            field: zoomed,
            lowered: between(before.hands.lowered(), now.hands.lowered(), part),
            crowded: between(before.hands.crowded(), now.hands.crowded(), part).max(self.pressed),
            aiming: now.hands.aimed() > before.hands.aimed(),
            goggled: self.goggles.lowered(),
            walked: between(before.walked, now.walked, part),
            swing: if now.stands {
                (now.velocity.length() / WALK_SPEED).min(1.0) * settings.bob
            } else {
                0.0
            },
            heaved,
            trembles: swayed(before.trembles(), now.trembles(), part),
            thrown,
            above: between(before.hands.above(), now.hands.above(), part),
            doing,
            throwing: now.grenades.throwing(),
            nudged: self.effects.nudged(),
            under: now.hands.is_under(),
            motion: Motion::of(&now.hands.on_the_gun(), fired, doing),
            flash: self.effects.flash(step),
            ejects,
            shots: self.effects.shots(),
            looks: [looking.yaw, pitch],
        };
        let flash = self.effects.light(step);
        self.stage.shader.flash(flash);
        // The gun is behind its own flash, and only catches some of it.
        let [above, below] = [1.0, -1.0].map(|up| self.lights.at(eye, Vec3::new(0.0, up, 0.0)));
        let light = std::array::from_fn(|i| above[i].max(below[i]) + flash * 0.5 + self.glow[i]);
        let manager = &self.stage.manager;
        let hurt = Limb::ARMS.map(|arm| now.health.is_broken(arm));
        self.hands.hurt(hurt);
        let (there, raised) = self.goggles.hand();
        self.hands.lift(there, raised);
        let mut beams = self.hands.show(holding, delta, light, &look, manager);
        // It is drawn over everything, so also over an inventory or the dark.
        let tries = self
            .range
            .as_ref()
            .is_some_and(|range| range.rack.is_open());
        let is_open = self.is_searching() || self.menu.is_some() || tries;
        let is_over = self.gone.is_some() || self.pain.is_dead();
        let reticle = self.hands.reticle().filter(|_| !is_open && !is_over);
        // In goggles it has their colour, and is lost where they are out of focus.
        let reticle = reticle.filter(|_| vision.blur <= 0.0).copied();
        let reticle = reticle.map(|reticle| Reticle {
            light: vision.light(reticle.light),
            ..reticle
        });
        self.stage.screen.show(reticle.as_ref());
        self.can_shine = !beams.is_empty();
        if !now.hands.is_lit() {
            beams.clear();
        }
        let shader = &self.stage.shader;
        self.beams.show(
            (&beams, &shining),
            head,
            &self.raid,
            (&look, &vision),
            shader,
            manager,
        );
        self.shining = shining;
        let width = manager.get_screen_width() as f32;
        let lens = self.hands.lens();
        self.glass.show(lens, self.through, head, half, width);

        if let Some(boxes) = &mut self.before_the_eyes {
            // An eye that looks through a scope sees nothing of them.
            let is_in_the_way = vision.sees != Sees::Eye || !self.through.hides();
            vision::show(&self.goggles, boxes, width, is_in_the_way);
        }
        if let Some(red) = &mut self.red {
            self.pain.show(&now.health, red, width);
            pain::breath(now.running.breath(), red, width);
            if let Some(gone) = self.gone {
                pain::out(gone / GOES, red, width);
            }
        }
        let near = self.near();
        let is_searching = self.is_searching();
        let has_key = settings.keys.get(Action::Canted).is_some();
        let crosses = now.hands.has_canted() && has_key && aimed == 1.0 && !is_open;
        let times = settings.canted_hints;
        if self.canted_hint.update(crosses, times, delta) {
            self.stage
                .store()
                .change(|settings| settings.canted_hints = times + 1);
        }
        let crosses = crosses && self.canted_hint.is_shown(times);
        let has_key = settings.keys.get(Action::Magnifier).is_some();
        let swings = now.hands.has_magnifier() && has_key && aimed == 1.0 && !is_open;
        let swings = swings && canted == 0.0 && !crosses;
        let times = settings.magnifier_hints;
        if self.magnifier_hint.update(swings, times, delta) {
            self.stage
                .store()
                .change(|settings| settings.magnifier_hints = times + 1);
        }
        let swings = swings && self.magnifier_hint.is_shown(times);
        let sets = self
            .hands
            .switches(out)
            .filter(|_| aimed == 1.0 && canted == 0.0 && !is_open && !crosses && !swings);
        let times = settings.sight_hints;
        if self.sight_hint.update(sets.is_some(), times, delta) {
            self.stage
                .store()
                .change(|settings| settings.sight_hints = times + 1);
        }
        let sets = sets.filter(|_| self.sight_hint.is_shown(times));
        let range = now.hands.range();
        let range = range.filter(|_| canted == 0.0);
        let range = range.filter(|_| aimed == 1.0 && !is_open && self.gone.is_none());
        let times = settings.range_hints;
        let has_finder = now.hands.has_finder();
        let explains = range.is_some() && !has_finder && sets.is_none() && !crosses && !swings;
        if self.range_hint.update(explains, times, delta) {
            self.stage
                .store()
                .change(|settings| settings.range_hints = times + 1);
        }
        let explains = explains && self.range_hint.is_shown(times);
        if let Some(boxes) = &mut self.body_boxes {
            let inspects = self.search.as_ref().is_some_and(Search::is_inspecting) || tries;
            let is_covered =
                inspects || self.range.is_some() || self.menu.is_some() || self.gone.is_some();
            let spot = match is_searching {
                true => Spot::Inventory,
                false => Spot::Corner,
            };
            if is_covered || self.pain.is_dead() {
                self.figure.hide(boxes);
            } else {
                self.figure.show(&now.health, spot, boxes);
            }
        }
        if let Some(boxes) = &mut self.compass_boxes {
            // Where they want to look: their breath would only make the number restless.
            let is_seen = settings.show_compass && !is_open && !is_over;
            let yaw = is_seen.then_some(self.aim.yaw);
            self.compass.show(yaw, settings.compass_panel, boxes, width);
        }
        let on_range = self.said_on_range(is_open, width);
        if let Some(writing) = &mut self.writing {
            writing.fps(self.stage.fps(), width);
            writing.range(range, now.hands.is_lost(), width);
            let left = present.kills_left.filter(|left| *left > 0 && !is_open);
            let left = left.filter(|_| self.gone.is_none() && !self.pain.is_dead());
            writing.kills_left(left, width);
            match &self.menu {
                Some(pages) => writing.show(pages, &settings, self.time),
                None if tries => writing.clear(),
                None if is_searching => {
                    writing.clear();
                    let search = self.search.as_mut();
                    let words = search.map(|search| {
                        let treating = now.treating.map(|treating| treating.part());
                        search.show(self.pointer, width, treating)
                    });
                    for Words { words, at, color } in words.unwrap_or_default() {
                        writing.plain(&settings.keys.fill(&words), at.0, at.1, color);
                    }
                }
                None if self.raid.is_cut() && !self.pain.is_dead() && self.gone.is_none() => {
                    writing.say("No connection. You are still standing there");
                }
                None => match self.effects.said() {
                    Some(words) => writing.say(&settings.keys.fill(words)),
                    None if crosses => {
                        writing.say(&settings.keys.fill(sight_hint::other(canted > 0.5)));
                    }
                    None if swings => {
                        let is_aside = now.hands.aside() > 0.5;
                        writing.say(&settings.keys.fill(sight_hint::magnifier(is_aside)));
                    }
                    None if sets.is_some() => {
                        let has_key = settings.keys.get(Action::Sight).is_some();
                        let words = sight_hint::words(sets.unwrap_or_default(), has_key);
                        writing.say(&settings.keys.fill(&words));
                    }
                    None if matches!(near, Some((Where::Floor(_), _))) => {
                        writing.say(&settings.keys.fill("[Search]  Pick up"));
                    }
                    None if explains => {
                        writing.say(&settings.keys.fill(sight_hint::RANGES));
                    }
                    None if near.is_some_and(|(_, is_known)| is_known) => {
                        writing.say(&settings.keys.fill("[Search]  Search again"));
                    }
                    None if near.is_some() => writing.say(&settings.keys.fill("[Search]  Search")),
                    None => match (now.treating, present.portals[0]) {
                        (Some(_), _) => writing.say("Patching up..."),
                        (None, Some(portal)) if !portal.is_taken => {
                            let left = (portal.left as f32 * STEP).ceil();
                            let several = present.portals[1].is_some();
                            let ways = if several { "Ways" } else { "Way" };
                            writing.say(&format!("{ways} out: {left:.0} s"));
                        }
                        _ => writing.clear(),
                    },
                },
            }
            for Words { words, at, color } in on_range {
                writing.plain(&settings.keys.fill(&words), at.0, at.1, color);
            }
        }
    }
}

fn between(before: f32, now: f32, part: f32) -> f32 {
    before + (now - before) * part
}

fn swayed(before: Sway, now: Sway, part: f32) -> Sway {
    Sway {
        up: between(before.up, now.up, part),
        right: between(before.right, now.right, part),
    }
}

impl Drop for Playing {
    fn drop(&mut self) {
        // The window can be closed in the middle of it.
        self.report(None);
    }
}

impl SceneBehavior for Playing {
    fn init(&mut self, scene: &Scene, manager: &Manager) {
        // What is drawn later is on top.
        self.before_the_eyes = Some(Boxes::new(scene, vision::BOXES));
        self.red = Some(Boxes::new(scene, 16));
        self.body_boxes = Some(Boxes::new(scene, self.figure.most()));
        self.compass_boxes = Some(Boxes::new(scene, Compass::MOST));
        if let Some(Err(error)) = self.search.as_mut().map(|s| s.init(scene, &self.stage)) {
            self.stage.fail(error);
        }
        if let Some(Err(error)) = self.range.as_mut().map(|r| r.init(scene, &self.stage)) {
            self.stage.fail(error);
        }
        self.writing = Some(Writing::new(scene));
        scene.init_children(manager);
    }

    fn on_enter(&mut self, _: &Scene, manager: &Manager) {
        manager.set_mouse_captured(self.menu.is_none());
        self.stage.set_air(self.air.at(self.raid.time()));
        if self.range.is_some() {
            // It is no raid, and nobody is told or writes down that there was one.
            return tracing::info!(event = events::RANGE_OPENED);
        }
        let id = match self.raid.live() {
            Some(live) => Some(live.begins().raid),
            None => self.report.as_mut().map(Report::began),
        };
        let id = id.unwrap_or_else(Uuid::new_v4);
        self.under_way = Some(UnderWay {
            outcome: "closed",
            _in_raid: context::enter_raid(id),
        });
        self.earned = Earned::new(&self.stage.character());
        if self.raid.is_alone() {
            self.stage.change_character(|one| one.record.raids += 1);
        } else if let Some(people) = self.stage.online().people() {
            people.go(At::Raid);
        }
        let (mode, seed) = (self.mode, self.seed);
        tracing::info!(
            event = events::RAID_STARTED,
            mode,
            map = self.place,
            seed,
            chance = self.chance
        );
    }

    fn update(&mut self, scene: &Scene, delta: f32, manager: &Manager) {
        let passed = delta;
        let delta = if self.script.is_some() { STEP } else { delta };
        self.time += delta;
        if self.is_called() {
            return self.stage.show(menus::scene::NAME);
        }
        let keys = self.input(delta, manager);
        let steps = match self.script {
            Some(_) => 1,
            None => self.clock.advance(delta * self.raid.rate()),
        };
        for _ in 0..steps {
            self.step(keys);
        }
        self.recoil.push(&mut self.aim, delta);
        self.effects.update(delta);
        self.blasts.update(delta);
        self.marks.update(delta);
        self.splashes.update(delta);
        self.flames
            .update(self.player().eye(), self.raid.level(), delta);
        self.beams.update(delta);
        self.pain.update(delta);
        self.figure.update(delta);
        self.gone = self.gone.map(|gone| gone + delta);
        self.look_whether_it_ended(delta);
        if self.pain.is_dead() {
            self.stop_search(manager);
        }
        self.show(delta);
        // Whoever hears a song does not hear what comes for them.
        self.stage.frame(passed, false);
        scene.update_children(delta, manager);
    }

    fn on_exit(&mut self, _: &Scene, manager: &Manager) {
        manager.set_mouse_captured(false);
        let freed = self.floor.free_all(manager);
        if let Err(error) = freed.and_then(|()| self.shown.free(manager)) {
            self.stage.fail(error);
        }
        // The menu is drawn with the same shader.
        self.stage.shader.flash(0.0);
        self.stage.shader.glow(Vec3::ZERO, [0.0; 3]);
        self.stage.shader.fire(Vec3::ZERO, [0.0; 3]);
        self.stage.shader.other_torch(None);
        self.stage.screen.show(None);
        self.stage.see(Vision::default(), 0.0);
        self.stage.set_air(Air::default());
        // The room behind the menus is drawn with the same shader.
        self.stage.shader.clouds(None, Vec3::ZERO);
        self.stage.shader.hazes(&[]);
        self.stage.screen.bend(&[]);
        self.stage.screen.double(None);
        if let Some(range) = &self.range {
            return on_range::closed(range);
        }
        self.report(None);
        // Whatever is still to be seen there, one does not go back for it.
        if let (Some(live), Some(people)) = (self.raid.live(), self.stage.online().people()) {
            people.let_be(live.begins().raid);
        }
        self.under_way = None;
        self.stage.save_character();
    }
}
