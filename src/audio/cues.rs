//! When a raid makes which sound, worked out from the rules. Nothing here plays any, so all
//! of it is tested without a window.

use backup_sim::STEP_RATE;
use backup_sim::enemies::{Enemy, Mood};
use backup_sim::level::Surface;
use backup_sim::party::MOST_PLAYERS;
use backup_sim::player::{HEARD, Mode, Player, Stage};
use backup_sim::protocol::{By, Did, Event, Harm, Pace, Snapshot, Told, Why};
use backup_sim::raid::Portal;
use backup_sim::utils::vec3::Vec3;

use super::blasts;

/// Milliseconds from a shot, or a pump, until its case hits the floor.
const FALLS: u32 = 550;
/// Milliseconds from a shot until it has pushed a trigger forward again that does so.
const PUSHED: u32 = 35;
/// Steps from one breath of an enemy to the next, at rest and while it is after somebody.
const BREATHES: [u64; 2] = [210, 150];
/// Steps from one tune to the next of whoever is guarded, and how far off it becomes quieter as
/// usual, in metres.
const TUNES: u64 = 60 * 9;
const TUNE_FAR: f32 = 16.0;
/// Steps from one hum of the portal to the next. Each fades out while the next fades in.
const HUMS: u32 = STEP_RATE * 6 / 5;
/// How loud steps are for whoever sneaks.
const SNEAKS: f32 = 0.3;
/// How far off shots and a way out that opens become quieter as usual, in metres, and how much of
/// what is beyond that still counts.
const GUN_FAR: f32 = 18.0;
const PORTAL_FAR: f32 = 26.0;
const BEYOND: f32 = 0.09;
/// What a stalker lets one hear of them: the whistle when they have seen somebody comes from this far off, in metres,
/// and the crack of a round that is faster than sound from right beside one, on the side that they shot from.
const WHISTLES: f32 = 22.0;
const CRACKS: f32 = 6.0;
/// Up to how far off a shot through a silencer is heard as well as an open one is, and from where
/// on not at all, in metres.
const SLAPS: [f32; 2] = [60.0, 130.0];
/// How high the middle of the portal is.
const PORTAL: Vec3 = Vec3::new(0.0, 0.96, 0.0);
/// How far below their eyes somebody's hands are, in metres.
const HANDS: f32 = 0.35;
/// A gun that needs longer than this before it shoots, in steps, has to get going first.
const SPINS_UP: u16 = STEP_RATE as u16;
/// Steps from one roar of a flame to the next. They overlap as the hums do.
const ROARS: u16 = 36;
/// The same for broken coils.
const LEAKS: u64 = 60;
/// How loud the grunts of somebody with broken legs are, from one foot to the other, and what is
/// left of that for whoever sneaks.
const GRUNTS: [f32; 2] = [1.0, 0.65];
const GRUNTS_SNEAKING: f32 = 0.4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// The first weapon or the second.
    Gun(u8),
    /// The same of another player.
    FriendGun {
        who: u8,
        weapon: u8,
    },
    Cases,
    Steps,
    /// The feet of an enemy, which may have steps of its own.
    EnemySteps(u8),
    /// The voice of a player.
    Own,
    /// The voice of an enemy, and what it hits and is hit with.
    Enemy(u8),
    /// What an enemy shoots with.
    EnemyGun(u8),
    Portal,
    /// A strike with a gun, and what it meets.
    Strike,
    /// Grenades, and whatever goes off.
    Blast,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cue {
    pub source: Source,
    pub name: &'static str,
    /// Where it comes from, if that is not the player.
    pub at: Option<Vec3>,
    /// How loud it is beside others of its kind.
    pub loud: f32,
}

impl Cue {
    fn here(source: Source, name: &'static str) -> Self {
        Self {
            source,
            name,
            at: None,
            loud: 1.0,
        }
    }
}

/// A moment in a stage of handling a gun, in milliseconds.
#[derive(Clone, Copy)]
enum At {
    AfterStart(u32),
    /// So that the loudest part of a sound falls together with the end of the movement.
    BeforeEnd(u32),
}

/// All that is heard in a raid by one of its players.
#[derive(Debug, Default)]
pub struct Cues {
    /// The number of whoever plays, whose ears these are.
    pub me: u8,
    /// What the guns of the others are like, by the numbers of the players.
    pub friends: [[Sounding; GUNS]; MOST_PLAYERS],
    heard: [Heard; MOST_PLAYERS],
}

/// What is heard of one player.
#[derive(Debug, Default)]
struct Heard {
    /// Each with the step it is due at.
    waiting: Vec<(u64, Cue)>,
    /// The trigger is still back since the last shot, and clicks when it is let go.
    pulled: bool,
    /// The next step with broken legs is on the other foot.
    other_foot: bool,
}

fn steps(ms: u32) -> u16 {
    ((ms * STEP_RATE + 500) / 1000) as u16
}

/// What a gun is like, as far as it is heard.
#[derive(Clone, Copy, Debug, Default)]
pub struct Sounding {
    /// Its shells go in one by one.
    pub by_hand: bool,
    /// It throws shells and not brass.
    pub shells: bool,
}

/// The two guns that somebody carries, and the launchers under those.
pub const GUNS: usize = 4;

/// What is heard while hands do something. As semi-automatic, `stays`, a pump does not move, and the bolt
/// is let go instead.
fn during(
    stage: Stage,
    by_hand: bool,
    stays: bool,
    by_bolt: bool,
) -> &'static [(&'static str, At)] {
    use At::{AfterStart, BeforeEnd};
    match stage {
        // A bolt that is worked by hand is turned and drawn back, and pushed home and turned.
        Stage::Pump if by_bolt => &[
            ("slide_back", AfterStart(230)),
            ("slide_forward", BeforeEnd(400)),
        ],
        Stage::MagazineOut => &[("magazine_out", AfterStart(50))],
        Stage::MagazineIn => &[("magazine_in", BeforeEnd(132))],
        // Only those with a charging handle have the first of these.
        Stage::Pump if !stays => &[("pump", AfterStart(100))],
        Stage::SlideForward | Stage::Pump => &[
            ("slide_back", BeforeEnd(204)),
            ("slide_forward", BeforeEnd(50)),
        ],
        Stage::Shell => &[("shell_in", BeforeEnd(128))],
        Stage::Check | Stage::Count | Stage::Chamber if by_hand => &[("look_over", AfterStart(50))],
        // Drawn back, and let go of gently.
        Stage::Chamber => &[
            ("slide_back", AfterStart(330)),
            ("slide_forward", BeforeEnd(290)),
        ],
        Stage::Check | Stage::Count => &[
            ("magazine_out", AfterStart(80)),
            ("magazine_in", BeforeEnd(200)),
        ],
        Stage::LookOver => &[("look_over", AfterStart(50))],
        Stage::Adjust => &[("optic", AfterStart(210))],
        Stage::Cant => &[("look_over", AfterStart(20))],
        // Its hinge gives way, and holds again.
        Stage::Swing => &[("optic", AfterStart(20)), ("selector", BeforeEnd(60))],
        // The latch gives way, and holds again.
        Stage::Fold => &[("look_over", AfterStart(50)), ("selector", BeforeEnd(250))],
        // The rules say when it is swung.
        Stage::Strike => &[],
    }
}

fn walk(surface: Surface, runs: bool) -> &'static str {
    match (surface, runs) {
        (Surface::Concrete, false) => "concrete_walk",
        (Surface::Metal, false) => "metal_walk",
        (Surface::Wood, false) => "wood_walk",
        (Surface::Grating, false) => "grating_walk",
        (Surface::Tile, false) => "tile_walk",
        (Surface::Wet, false) => "wet_walk",
        (Surface::Earth, false) => "earth_walk",
        (Surface::Grass, false) => "grass_walk",
        (Surface::Gravel, false) => "gravel_walk",
        (Surface::Water, false) => "water_walk",
        (Surface::Concrete, true) => "concrete_run",
        (Surface::Metal, true) => "metal_run",
        (Surface::Wood, true) => "wood_run",
        (Surface::Grating, true) => "grating_run",
        (Surface::Tile, true) => "tile_run",
        (Surface::Wet, true) => "wet_run",
        (Surface::Earth, true) => "earth_run",
        (Surface::Grass, true) => "grass_run",
        (Surface::Gravel, true) => "gravel_run",
        (Surface::Water, true) => "water_run",
    }
}

fn land(surface: Surface) -> &'static str {
    match surface {
        Surface::Concrete => "concrete_land",
        Surface::Metal => "metal_land",
        Surface::Wood => "wood_land",
        Surface::Grating => "grating_land",
        Surface::Tile => "tile_land",
        Surface::Wet => "wet_land",
        Surface::Earth => "earth_land",
        Surface::Grass => "grass_land",
        Surface::Gravel => "gravel_land",
        Surface::Water => "water_land",
    }
}

/// Something loud is heard across a whole level, always from where it is: what is further off than
/// `most` sounds as if it were only a little further than that.
pub(super) fn carried(ears: Vec3, at: Vec3, most: f32) -> Vec3 {
    let away = at - ears;
    let far = away.length();
    if far <= most {
        return at;
    }
    ears + away * ((most + (far - most) * BEYOND) / far)
}

/// How much of a shot through a silencer is left, which seems to be this far off as [`carried`] has
/// it: it is still a slap across a yard, but not across the whole land.
pub fn slaps(seems: f32) -> f32 {
    let far = GUN_FAR + (seems - GUN_FAR).max(0.0) / BEYOND;
    let [from, none] = SLAPS;
    ((none - far) / (none - from)).clamp(0.0, 1.0)
}

/// What is heard while an enemy puts another magazine into its gun, and after which part of the time.
const RELOADS: [(&str, f32); 3] = [
    ("magazine_out", 0.12),
    ("magazine_in", 0.7),
    ("slide_forward", 0.9),
];

/// What enemies and the portal sound like.
fn others(me: u8, before: &Snapshot, now: &Snapshot, events: &[Event]) -> Vec<Cue> {
    let mut cues = Vec::new();
    let mut add = |source, name, at| {
        let cue = Cue {
            at,
            ..Cue::here(source, name)
        };
        // All pellets of a shot hit at once.
        if !cues.contains(&cue) {
            cues.push(cue);
        }
    };
    let mouth = |who: u8| {
        let enemy = now.enemies.get(usize::from(who)).and_then(Option::as_ref);
        enemy.map(|enemy| enemy.position + Vec3::new(0.0, enemy.kind().eyes, 0.0))
    };
    let ears = now.players[me].eye();
    // Those far away are not heard from there, but one hears where they are.
    let from = |portal: &Portal| carried(ears, portal.position + PORTAL, PORTAL_FAR);
    for event in events {
        match *event {
            Event::Enemy { who, at, did } => {
                let enemy = now.enemies.get(usize::from(who)).and_then(Option::as_ref);
                let runs = enemy.is_some_and(|enemy| {
                    matches!(enemy.mood, Mood::Hunting | Mood::Dashing) && !enemy.is_creeping()
                });
                if matches!(did, Did::Stepped { .. }) && enemy.is_some_and(Enemy::grunts) {
                    add(Source::Enemy(who), "grunt", mouth(who));
                }
                let lurks = enemy.is_some_and(Enemy::lurks);
                let ears = now.players[me].eye();
                if lurks && did == Did::Fired {
                    let at = carried(ears, at, CRACKS);
                    add(Source::Enemy(who), "crack", Some(at));
                }
                if lurks && did == Did::Noticed {
                    let at = carried(ears, at, WHISTLES);
                    add(Source::Enemy(who), "notice", Some(at));
                    continue;
                }
                let (source, name) = match did {
                    Did::Noticed => (Source::Enemy(who), "notice"),
                    Did::Stepped { surface } => (Source::EnemySteps(who), walk(surface, runs)),
                    // With a gun of the pack nothing spins up, and the bolt is the warning.
                    Did::WoundUp if enemy.is_some_and(|e| e.kind().attack.reload > 0) => {
                        (Source::EnemyGun(who), "slide_back")
                    }
                    Did::WoundUp => {
                        let shoots = enemy.is_some_and(|e| e.kind().attack.hits.is_some());
                        // Whoever hunts only aims for long.
                        let is_slow = enemy.is_some_and(|e| {
                            e.kind().attack.wind_up > SPINS_UP && e.kind().stalks.is_none()
                        });
                        match (shoots, is_slow) {
                            (false, _) => (Source::Enemy(who), "wind_up"),
                            (true, true) => (Source::Enemy(who), "spin_up"),
                            // Whoever aims holds their breath.
                            (true, false) => continue,
                        }
                    }
                    Did::Swung | Did::Rammed => (Source::Enemy(who), "swing"),
                    Did::Fired => {
                        let at = carried(now.players[me].eye(), at, GUN_FAR);
                        add(Source::EnemyGun(who), "fire", Some(at));
                        continue;
                    }
                    // Heard for as long as it burns, below.
                    Did::Sprayed => (Source::Enemy(who), "light"),
                    Did::Braced => (Source::Enemy(who), "brace"),
                    // His feet are heard.
                    Did::Charged => continue,
                    Did::Crashed => (Source::Enemy(who), "crash"),
                    Did::Died => (Source::Enemy(who), "die"),
                    // Something in it fills up, and then it beeps.
                    Did::Signalled => (Source::Enemy(who), "wind_up"),
                    Did::Quaked => (Source::Enemy(who), "quake"),
                    Did::Reared => (Source::Enemy(who), "rear"),
                    Did::Stamped => (Source::Enemy(who), "stamp"),
                    Did::Leaked => (Source::Enemy(who), "leak"),
                    // It shouts, so that everybody around knows.
                    Did::Called | Did::Scared | Did::Pinned => (Source::Enemy(who), "notice"),
                    Did::Knelt => (Source::Enemy(who), "mend"),
                    // Not a word, but one hears what they think of it.
                    Did::Fumbled => (Source::Enemy(who), "grunt"),
                    Did::Threw => (Source::Enemy(who), "swing"),
                    Did::Levelled => (Source::Enemy(who), "notice"),
                    Did::Launched => {
                        let at = carried(now.players[me].eye(), at, GUN_FAR);
                        add(Source::EnemyGun(who), "fire", Some(at));
                        continue;
                    }
                };
                add(source, name, Some(at));
            }
            Event::Lobbed { who, from, to, .. } => {
                let tube = carried(ears, from, GUN_FAR);
                add(Source::EnemyGun(who), "lob", Some(tube));
                // As long as it flies, and it comes from where it will be.
                add(Source::EnemyGun(who), "whistle", Some(to));
            }
            Event::Burst { who, at } => {
                add(
                    Source::EnemyGun(who),
                    "burst",
                    Some(carried(ears, at, GUN_FAR)),
                );
            }
            // It grunts already.
            Event::Wounded {
                how: Harm::Walking, ..
            } => {}
            Event::Wounded {
                who,
                wound,
                weak,
                how,
                ..
            } => {
                let source = Source::Enemy(who);
                let (hit, clank, flesh) = match how {
                    Harm::Blow => (strikes(&now.players[me]), "armour", "body"),
                    _ => (source, "clank", "flesh"),
                };
                if wound.stopped > 0 {
                    add(hit, clank, mouth(who));
                }
                if wound.damage > 0 {
                    add(hit, flesh, mouth(who));
                }
                if weak {
                    add(source, "weak", mouth(who));
                }
                if wound.damage > 0 && !wound.killed {
                    add(source, "hurt", mouth(who));
                }
            }
            Event::Crossfire { who, wound, .. } => {
                let source = Source::Enemy(who);
                if wound.stopped > 0 {
                    add(source, "clank", mouth(who));
                }
                if wound.damage > 0 {
                    add(source, "flesh", mouth(who));
                    if !wound.killed {
                        add(source, "hurt", mouth(who));
                    }
                }
            }
            Event::Hurt { by, how, .. } => {
                let (source, name) = struck(by, how);
                add(source, name, None);
            }
            Event::Swung => add(strikes(&now.players[me]), "swing", None),
            Event::Knocked { hit } => add(strikes(&now.players[me]), "wall", Some(hit.at)),
            Event::PortalOpened => {
                for portal in now.portals.iter().flatten() {
                    add(Source::Portal, "open", Some(from(portal)));
                }
            }
            Event::Escaped => add(Source::Portal, "through", None),
            Event::FloodComes => add(Source::Portal, "swarm", None),
            _ => {}
        }
    }
    for (who, enemy) in (0u8..).zip(&now.enemies) {
        let Some(enemy) = enemy.as_ref().filter(|enemy| !enemy.is_dead()) else {
            continue;
        };
        if enemy.mood == Mood::Spraying && enemy.since % ROARS == 0 {
            add(Source::Enemy(who), "roar", mouth(who));
        }
        if enemy.mood == Mood::Loading {
            let whole = enemy.kind().attack.reload;
            for (name, at) in RELOADS {
                if enemy.since == (f32::from(whole) * at) as u16 {
                    add(Source::EnemyGun(who), name, mouth(who));
                }
            }
        }
        if enemy.leaks() && (now.step + u64::from(who) * 13) % LEAKS == 0 {
            add(Source::Enemy(who), "leaking", mouth(who));
        }
        if enemy.heaves() {
            if enemy.injuries.heaving.begins() {
                add(Source::Enemy(who), "heave", mouth(who));
            }
            continue;
        }
        let after = !matches!(enemy.mood, Mood::Standing | Mood::Roaming);
        // Whoever is guarded has no need to be quiet, and is heard from afar.
        if enemy.leads() && !after {
            if (now.step + u64::from(who) * 47) % TUNES == 60 {
                let tune = mouth(who).map(|at| carried(ears, at, TUNE_FAR));
                add(Source::Enemy(who), "tune", tune);
            }
            continue;
        }
        // Not all of them at once.
        if (now.step + u64::from(who) * 47) % BREATHES[usize::from(after)] == 60 {
            add(Source::Enemy(who), "breathe", mouth(who));
        }
    }
    for portal in now.portals.iter().flatten() {
        if !portal.is_taken && portal.since % HUMS == HUMS / 2 && before.is_open() {
            add(Source::Portal, "hum", Some(portal.position + PORTAL));
        }
    }
    cues
}

impl Cues {
    pub fn new(me: u8, friends: [[Sounding; GUNS]; MOST_PLAYERS]) -> Self {
        Self {
            me,
            friends,
            ..Self::default()
        }
    }

    /// What begins to sound at a step for whoever plays. `fire` is whether their trigger is held, and
    /// `guns` what the two that they carry are like.
    pub fn step(
        &mut self,
        before: &Snapshot,
        now: &Snapshot,
        told: &[Told],
        fire: bool,
        guns: [Sounding; GUNS],
    ) -> Vec<Cue> {
        let me = self.me;
        let of = |who: u8| {
            let own = told.iter().filter(move |told| told.who == Some(who));
            own.map(|told| told.event)
        };
        // What the others do to enemies is heard from those.
        let is_heard = |told: &&Told| {
            let is_own = told.who.is_none_or(|who| who == me);
            is_own || matches!(told.event, Event::Wounded { .. })
        };
        let blasts = blasts::heard(me, now, told);
        let heard = told.iter().filter(is_heard).map(|told| told.event);
        let mut cues = others(me, before, now, &heard.collect::<Vec<_>>());
        cues.extend(blasts);
        let own = told
            .iter()
            .filter(|told| told.who.is_none_or(|who| who == me));
        let own: Vec<_> = own.map(|told| told.event).collect();
        let seen = [&before.players[me], &now.players[me]];
        cues.extend(self.heard[usize::from(me)].step(seen, now.step, &own, fire, guns));
        for (who, member) in now.players.iter().filter(|(who, _)| *who != me) {
            let Some(before) = before.players.get(who) else {
                continue;
            };
            let events: Vec<_> = of(who).collect();
            let (seen, fire) = ([&before.player, &member.player], member.wants.fire);
            let guns = self.friends[usize::from(who)];
            let number = usize::from(who);
            let new = self.heard[number].step(seen, now.step, &events, fire, guns);
            let ears = now.players[me].eye();
            cues.extend(
                new.into_iter()
                    .map(|cue| from_there(who, ears, &member.player, cue)),
            );
            cues.extend(
                events
                    .iter()
                    .filter_map(|event| beside(who, &member.player, event)),
            );
        }
        cues
    }
}

/// Where the hands of somebody are, about.
/// A shot through a silencer. It is soft, and not the open shot made quieter.
pub const MUFFLED: &str = "fire_muffled";

/// Whether this is the sound of a gun that is fired.
pub fn is_shot(name: &str) -> bool {
    matches!(name, "fire" | "fire_last" | MUFFLED)
}

fn hands_of(player: &Player) -> Vec3 {
    player.eye() - Vec3::new(0.0, HANDS, 0.0)
}

/// Something that another player does, heard from where they are.
fn from_there(who: u8, ears: Vec3, player: &Player, cue: Cue) -> Cue {
    let at = match cue.source {
        Source::Steps | Source::Cases => player.position,
        Source::Gun(_) if is_shot(cue.name) => carried(ears, hands_of(player), GUN_FAR),
        Source::Own => player.eye(),
        _ => hands_of(player),
    };
    let source = match cue.source {
        Source::Gun(weapon) => Source::FriendGun { who, weapon },
        source => source,
    };
    let at = Some(at);
    Cue { source, at, ..cue }
}

/// What a strike of somebody sounds like. Something that is made for it has sounds of its own.
fn strikes(player: &Player) -> Source {
    match player.hands.is_swung() {
        true => Source::Gun(player.hands.out()),
        false => Source::Strike,
    }
}

/// What happens to another player, or what they strike.
fn beside(who: u8, player: &Player, event: &Event) -> Option<Cue> {
    let with = match strikes(player) {
        Source::Gun(weapon) => Source::FriendGun { who, weapon },
        source => source,
    };
    let (source, name, at) = match *event {
        Event::Hurt { by, how, .. } => {
            let (source, name) = struck(by, how);
            (source, name, hands_of(player))
        }
        Event::Swung => (with, "swing", hands_of(player)),
        Event::Knocked { hit } => (with, "wall", hit.at),
        Event::Escaped => (Source::Portal, "through", player.position + PORTAL),
        _ => return None,
    };
    let at = Some(at);
    Some(Cue {
        at,
        ..Cue::here(source, name)
    })
}

/// What it sounds like when a player is hit.
fn struck(by: By, how: Harm) -> (Source, &'static str) {
    let source = match by {
        By::Enemy(who) => Source::Enemy(who),
        By::Player(_) => Source::Own,
    };
    let name = match how {
        Harm::Blow => "hit",
        Harm::Shot | Harm::Walking => "flesh",
        Harm::Fire => "burn",
        Harm::Blast => "blast",
        Harm::Quake => "shaken",
        Harm::Splinter => "flesh",
    };
    (source, name)
}

impl Heard {
    /// What they do in a step, as they were before it and are now.
    fn step(
        &mut self,
        [before, now]: [&Player; 2],
        step: u64,
        events: &[Event],
        fire: bool,
        guns: [Sounding; GUNS],
    ) -> Vec<Cue> {
        let hands = &now.hands;
        let drawn = hands.out();
        let out = drawn + if hands.is_under() { 2 } else { 0 };
        let Sounding { by_hand, shells } = guns.get(usize::from(out)).copied().unwrap_or_default();
        let gun = |name| Cue::here(Source::Gun(out), name);
        let mut cues = Vec::new();
        for event in events {
            match *event {
                Event::Footstep { surface, pace } => {
                    let foot = Cue::here(Source::Steps, walk(surface, pace == Pace::Runs));
                    let loud = if pace == Pace::Sneaks { SNEAKS } else { 1.0 };
                    cues.push(Cue { loud, ..foot });
                    if now.grunts() {
                        // With one good leg every other step is no worse than the lesser of two.
                        let is_worse = now.hobbles() && !self.other_foot;
                        let foot = GRUNTS[usize::from(!is_worse)];
                        self.other_foot = !self.other_foot;
                        let less = if pace == Pace::Sneaks {
                            GRUNTS_SNEAKING
                        } else {
                            1.0
                        };
                        let loud = foot * less;
                        cues.push(Cue {
                            loud,
                            ..Cue::here(Source::Own, "grunt")
                        });
                    }
                }
                Event::Landed { surface, .. } => {
                    cues.push(Cue::here(Source::Steps, land(surface)));
                }
                Event::Fired {
                    weapon,
                    last,
                    noise,
                    muffled,
                    ..
                } => {
                    // A trigger that is pushed forward again clicks by itself, with each shot.
                    self.pulled = !hands.is_pushed();
                    if !self.pulled {
                        let due = step + u64::from(steps(PUSHED));
                        self.waiting.push((due, gun("trigger")));
                    }
                    // The slide stays back only where there is a magazine.
                    let by_hand = guns.get(usize::from(weapon)).is_some_and(|gun| gun.by_hand);
                    let stays = by_hand || hands.has_bolt();
                    let name = match (muffled, last && !stays) {
                        (true, _) => MUFFLED,
                        (false, true) => "fire_last",
                        (false, false) => "fire",
                    };
                    let loud = f32::from(noise) / f32::from(HEARD);
                    let shot = Cue::here(Source::Gun(weapon), name);
                    cues.push(Cue { loud, ..shot });
                }
                Event::DryFired | Event::Refused { why: Why::OnSafe } => {
                    self.pulled = true;
                    cues.push(gun("dry_fire"));
                }
                Event::ModeChanged { .. } | Event::Ranged { .. } | Event::Beneath { .. } => {
                    cues.push(gun("selector"))
                }
                Event::Ejected => {
                    let name = if shells { "shell" } else { "brass" };
                    let due = step + u64::from(steps(FALLS));
                    self.waiting.push((due, Cue::here(Source::Cases, name)));
                }
                // Heard while it happens, below, and not once it is done.
                Event::Handled { .. } | Event::SightSet { .. } => {}
                // Above.
                Event::Enemy { .. }
                | Event::Wounded { .. }
                | Event::Crossfire { .. }
                | Event::Lobbed { .. }
                | Event::Burst { .. }
                | Event::Hurt { .. }
                | Event::Hobbled { .. }
                | Event::Fell { .. }
                | Event::Swung
                | Event::Knocked { .. }
                | Event::PortalOpened
                | Event::FloodComes
                | Event::WaveComes { .. }
                | Event::BossComes { .. }
                | Event::PortalCloses
                | Event::PortalClosed
                | Event::Treated
                | Event::Traced { .. }
                | Event::Pinned { .. }
                | Event::Unpinned { .. }
                | Event::Cooks { .. }
                | Event::Thrown { .. }
                | Event::GrenadeChosen { .. }
                | Event::Bounced { .. }
                | Event::Rolled { .. }
                | Event::Exploded { .. }
                | Event::Escaped => {}
                Event::Jumped
                | Event::Bumped { .. }
                | Event::Struck { .. }
                | Event::Checked { .. }
                | Event::Counted { .. }
                | Event::ChamberSeen { .. }
                | Event::Refused { .. } => {}
            }
        }
        // After the end nothing changes any more.
        let heaving = now.injuries.heaving;
        let breathes = heaving != before.injuries.heaving && heaving.begins();
        if breathes && now.heaves() {
            cues.push(Cue::here(Source::Own, "heave"));
        }
        if before.hands.out() != drawn && hands.loaded(drawn).is_some() {
            self.pulled = false;
            cues.push(gun("draw"));
        }
        if self.pulled && !fire {
            self.pulled = false;
            cues.push(gun("trigger"));
        }
        if let Some(doing) = hands.doing() {
            // Each is passed once, also when somebody far away is only heard of now and then.
            let last_seen = before.hands.doing().filter(|one| one.stage == doing.stage);
            let from = last_seen.map_or(0, |one| if one.done <= doing.done { one.done } else { 0 });
            let last = doing.takes.saturating_sub(1);
            let is_now = |at: &At| {
                let at = match *at {
                    At::AfterStart(ms) => steps(ms),
                    At::BeforeEnd(ms) => doing.takes.saturating_sub(steps(ms)),
                };
                (from + 1..=doing.done).contains(&at.clamp(1.min(last), last))
            };
            let stays = hands.mode() == Some(Mode::Semi);
            let due = during(doing.stage, by_hand, stays, hands.has_bolt()).iter();
            cues.extend(due.filter(|(_, at)| is_now(at)).map(|(name, _)| gun(name)));
        }
        self.waiting.retain(|&(due, cue)| {
            if due <= step {
                cues.push(cue);
            }
            due > step
        });
        cues
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use backup_sim::health::Limb;
    use backup_sim::level::rooms::test_room;
    use backup_sim::protocol::Command;
    use backup_sim::raid::Raid;

    use super::*;
    use crate::audio::bank::files;
    use crate::config::paths;
    use crate::content::cast::Cast;
    use crate::content::kit::{Gun, Kit};

    /// What happened in a raid with only one player.
    fn told(events: impl IntoIterator<Item = Event>) -> Vec<Told> {
        let all = events.into_iter();
        all.map(|event| Told { who: None, event }).collect()
    }

    /// What is heard, and at which step, when these commands are held for so many steps.
    fn hear(guns: [&'static str; 2], held: &[(Command, u64)]) -> Vec<(u64, Cue)> {
        hear_with(guns.map(Gun::new), held)
    }

    fn hear_with(guns: [Gun; 2], held: &[(Command, u64)]) -> Vec<(u64, Cue)> {
        let folders = guns.each_ref().map(|gun| gun.folder);
        let kit = Kit {
            goggles: None,
            gloves: None,
            looks: Default::default(),
            weapons: guns.map(Some),
            magazines: vec![
                ("core:g9_magazine", "core:9mm"),
                ("core:smg9_magazine", "core:9mm"),
                ("core:saba_magazine", "core:00_buck"),
                ("core:stanag_magazine", "core:5_56"),
                ("core:c11_drum_magazine", "core:35mm_he"),
            ],
            shells: vec!["core:00_buck", "core:40mm_he"],
            armour: Default::default(),
        };
        let mut raid = Raid::new(test_room(1), 1, &kit.rules().unwrap());
        let [first, second] = folders.map(|gun| {
            let is_shotgun = gun.ends_with("bernard") || gun.ends_with("add");
            let by_hand = is_shotgun || gun.ends_with("gl");
            let shells = is_shotgun || gun.ends_with("saba");
            Sounding { by_hand, shells }
        });
        let sounding = [first, second, Sounding::default(), Sounding::default()];
        let (mut cues, mut heard) = (Cues::default(), Vec::new());
        for (command, count) in held {
            for _ in 0..*count {
                let before = raid.snapshot();
                let events = told(raid.step(command));
                let now = raid.snapshot();
                let new = cues.step(&before, &now, &events, command.fire, sounding);
                heard.extend(new.into_iter().map(|cue| (now.step, cue)));
            }
        }
        heard
    }

    fn names(heard: &[(u64, Cue)]) -> Vec<&'static str> {
        heard.iter().map(|(_, cue)| cue.name).collect()
    }

    const NOTHING: Command = Command {
        goggles: false,
        forward: 0,
        right: 0,
        yaw: backup_sim::utils::angle::Turn(0),
        pitch: backup_sim::utils::angle::Turn(0),
        lean: 0,
        posture: backup_sim::player::Posture::Standing,
        sprint: false,
        jump: false,
        light: false,
        aiming: false,
        fire: false,
        mode: false,
        reload: false,
        look_over: false,
        count: false,
        chamber: false,
        adjust: false,
        canted: false,
        magnifier: false,
        fold: false,
        strike: false,
        throw: false,
        choose: false,
        under: false,
        turn: 0,
        elevate: 0,
        weapon: 0,
    };
    const FIRE: Command = Command {
        fire: true,
        ..NOTHING
    };
    const RELOAD: Command = Command {
        reload: true,
        ..NOTHING
    };

    #[test]
    fn a_silencer_is_heard_across_a_yard_and_not_across_the_land() {
        use crate::audio::bank::loudness;

        let heard = |far: f32| {
            let seems = carried(Vec3::ZERO, Vec3::new(far, 0.0, 0.0), GUN_FAR).length();
            slaps(seems) * loudness(seems)
        };
        assert!(heard(10.0) > heard(25.0) && heard(25.0) > heard(50.0));
        assert!(heard(50.0) > 0.06, "{}", heard(50.0));
        assert!(heard(100.0) < heard(50.0) / 2.0);
        assert_eq!(heard(140.0), 0.0);
    }

    #[test]
    fn a_shot_the_trigger_and_then_the_case() {
        // It has to be out first.
        let held = [(NOTHING, 60), (FIRE, 10), (NOTHING, 90)];
        let heard = hear(["weapons/g9", "weapons/smg9"], &held);
        assert_eq!(names(&heard), ["fire", "trigger", "brass"]);
        assert_eq!((heard[0].0, heard[1].0), (61, 71));
        assert_eq!(heard[2].0 - heard[0].0, 33);
    }

    /// It goes back and forth with every shot, though the finger stays where it is.
    #[test]
    fn a_dtt_clicks_with_every_shot() {
        let held = [(NOTHING, 60), (FIRE, 11), (NOTHING, 3)];
        let gun = Gun::new("weapons/smg9").with("trigger", "items/dtt_smg9");
        let heard = hear_with([gun, Gun::new("weapons/g9")], &held);
        let one = ["fire", "trigger"];
        assert_eq!(names(&heard), [one, one, one].concat());
        let at: Vec<_> = heard.iter().map(|(step, _)| *step).collect();
        assert_eq!(at, [61, 63, 66, 68, 71, 73]);
    }

    #[test]
    fn an_empty_smg9_is_reloaded_with_everything_heard_once() {
        let auto = Command {
            mode: true,
            ..NOTHING
        };
        let turned = [(NOTHING, 60), (auto, 1), (NOTHING, 1)];
        let fired = [(FIRE, 200), (NOTHING, 60), (RELOAD, 5), (NOTHING, 200)];
        let held = [&turned[..], &fired].concat();
        let heard = names(&hear(["weapons/smg9", "weapons/g9"], &held));
        assert_eq!(heard[0], "selector");
        let count = |name| heard.iter().filter(|heard| **heard == name).count();
        assert_eq!((count("fire"), count("fire_last")), (29, 1));
        let reload = ["magazine_out", "magazine_in", "slide_back", "slide_forward"];
        assert!(heard.ends_with(&reload), "{heard:?}");
        assert!(reload.iter().all(|name| count(name) == 1));
    }

    #[test]
    fn a_shotgun_is_pumped_and_filled_up() {
        let held = [(FIRE, 5), (NOTHING, 120), (RELOAD, 5), (NOTHING, 120)];
        let heard = names(&hear(["weapons/bernard", "weapons/add"], &held));
        // One takes the place of the shot, and one of the shell it began with in the barrel.
        for (name, expected) in [("fire", 1), ("pump", 1), ("shell", 1), ("shell_in", 2)] {
            let count = heard.iter().filter(|heard| **heard == name).count();
            assert_eq!(count, expected, "{name} in {heard:?}");
        }
    }

    /// It throws its shells by itself then, and only its bolt is let go once it is loaded again.
    #[test]
    fn a_shotgun_on_semi_is_not_pumped() {
        let semi = Command {
            mode: true,
            ..NOTHING
        };
        let shots = [[(FIRE, 5), (NOTHING, 40)]; 6].concat();
        let held = [
            vec![(NOTHING, 60), (semi, 1), (NOTHING, 40)],
            shots,
            vec![(RELOAD, 5), (NOTHING, 80), (RELOAD, 5), (NOTHING, 300)],
        ];
        let heard = names(&hear(["weapons/bernard", "weapons/add"], &held.concat()));
        let count = |name| heard.iter().filter(|heard| **heard == name).count();
        assert_eq!((count("fire"), count("pump")), (5, 0), "{heard:?}");
        assert_eq!((count("slide_back"), count("slide_forward")), (1, 1));
        assert_eq!(count("shell"), 5);
    }

    #[test]
    fn an_empty_saba_throws_shells_and_is_racked() {
        let held = [
            (NOTHING, 80),
            (FIRE, 2),
            (NOTHING, 20),
            (FIRE, 2),
            (NOTHING, 20),
        ];
        let shots = [held.as_slice(); 4].concat();
        let after = [(NOTHING, 60), (RELOAD, 5), (NOTHING, 260)];
        let held = [shots, after.to_vec()].concat();
        let heard = names(&hear(["weapons/saba", "weapons/g9"], &held));
        let count = |name| heard.iter().filter(|heard| **heard == name).count();
        assert_eq!((count("fire"), count("fire_last")), (7, 1), "{heard:?}");
        assert_eq!((count("shell"), count("brass")), (8, 0));
        let reload = ["magazine_out", "magazine_in", "slide_back", "slide_forward"];
        assert!(heard.ends_with(&reload), "{heard:?}");
    }

    #[test]
    fn nothing_is_asked_for_that_the_pack_does_not_have() {
        let pack = paths::core_pack().unwrap();
        let held = |command: Command| (command, 30);
        let all = [
            held(FIRE),
            (NOTHING, 90),
            (RELOAD, 5),
            (NOTHING, 200),
            (RELOAD, 40),
            (NOTHING, 100),
            held(Command {
                look_over: true,
                ..NOTHING
            }),
            (NOTHING, 160),
            held(Command {
                chamber: true,
                ..NOTHING
            }),
            (NOTHING, 90),
            held(Command {
                count: true,
                ..NOTHING
            }),
            (NOTHING, 160),
            (
                Command {
                    forward: 1,
                    ..NOTHING
                },
                90,
            ),
            held(Command {
                forward: 1,
                sprint: true,
                jump: true,
                ..NOTHING
            }),
            (
                // Back again, or there would soon be a wall.
                Command {
                    forward: 1,
                    yaw: backup_sim::utils::angle::Turn(0x8000),
                    sprint: true,
                    ..NOTHING
                },
                90,
            ),
            held(Command {
                mode: true,
                ..NOTHING
            }),
            (
                Command {
                    fire: true,
                    weapon: 1,
                    ..NOTHING
                },
                90,
            ),
        ];
        let guns = [
            "g9",
            "smg9",
            "bernard",
            "add",
            "saba",
            "novacain",
            "giselle",
            "mk4",
            "mk16",
            "hyna",
            "canis",
            "mk7",
            "huntx",
            "k47",
            "k74",
            "k74u",
            "k9",
            "shaft",
            "threadcutter",
            "thunderstorm",
            "jukebox",
            "xrc",
            "mkgl",
            "mn40gl",
            "c11",
        ];
        for (i, gun) in guns.iter().enumerate() {
            let other = guns[(i + 1) % guns.len()];
            let folder = |name| match name {
                "g9" => "weapons/g9",
                "smg9" => "weapons/smg9",
                "bernard" => "weapons/bernard",
                "add" => "weapons/add",
                "novacain" => "weapons/novacain",
                "giselle" => "weapons/giselle",
                "mk4" => "weapons/mk4",
                "mk16" => "weapons/mk16",
                "hyna" => "weapons/hyna",
                "canis" => "weapons/canis",
                "mk7" => "weapons/mk7",
                "huntx" => "weapons/huntx",
                "shaft" => "weapons/shaft",
                "threadcutter" => "weapons/threadcutter",
                "thunderstorm" => "weapons/thunderstorm",
                "k47" => "weapons/k47",
                "k74" => "weapons/k74",
                "k74u" => "weapons/k74u",
                "k9" => "weapons/k9",
                "jukebox" => "weapons/jukebox",
                "xrc" => "weapons/xrc",
                "mkgl" => "weapons/mkgl",
                "mn40gl" => "weapons/mn40gl",
                "c11" => "weapons/c11",
                _ => "weapons/saba",
            };
            let heard = hear([folder(gun), folder(other)], &all);
            let in_folder = |name: &str| {
                let found = files(&pack.join(name)).unwrap();
                found.into_keys().collect::<BTreeSet<_>>()
            };
            let has = [gun, other].map(|name| in_folder(&format!("weapons/{name}/sounds")));
            let (cases, steps) = (in_folder("sounds/cases"), in_folder("sounds/steps"));
            let blasts = in_folder("sounds/blasts");
            assert!(names(&heard).contains(&"draw") && names(&heard).contains(&"look_over"));
            let ends = |with| names(&heard).iter().any(|name| name.ends_with(with));
            assert!(ends("_walk") && ends("_run") && ends("_land"), "{heard:?}");
            for (_, cue) in heard {
                let there = match cue.source {
                    Source::Gun(weapon) => &has[usize::from(weapon)],
                    Source::Cases => &cases,
                    Source::Steps => &steps,
                    Source::Blast => &blasts,
                    source => panic!("nobody else is there: {source:?}"),
                };
                // Not every gun has a charging handle and a selector.
                let silent = matches!(cue.name, "slide_back" | "selector");
                assert!(silent || there.contains(cue.name), "{cue:?} of {gun}");
            }
        }
    }

    #[test]
    fn a_trigger_clicks_on_safe_but_not_for_every_refusal() {
        let raid = Raid::new(test_room(1), 1, &Kit::default().rules().unwrap());
        let now = raid.snapshot();
        let heard = |why| {
            let events = told([Event::Refused { why }]);
            let cues =
                Cues::default().step(&now, &now, &events, false, [Sounding::default(); GUNS]);
            cues.iter().any(|cue| cue.name == "dry_fire")
        };
        assert!(heard(Why::OnSafe));
        assert!(!heard(Why::NoSpare));
    }

    #[test]
    fn a_strike_is_heard_by_what_it_meets() {
        use backup_sim::health::{Armour, Wound};
        use backup_sim::level::{Block, Hit};

        let cast = Cast::new(1, &[]).unwrap();
        let mut raid = Raid::new(test_room(1), 1, &Kit::default().rules().unwrap());
        raid = raid.with_enemy(cast.kinds().unwrap()[0]);
        let now = raid.snapshot();
        let mut heard = Vec::new();
        let mut meets = |event| {
            let events = told([event]);
            let guns = [Sounding::default(); GUNS];
            let all = Cues::default().step(&now, &now, &events, false, guns);
            let own = all.into_iter().filter(|cue| cue.source == Source::Strike);
            let own: Vec<_> = own.map(|cue| cue.name).collect();
            heard.extend(own.clone());
            own
        };
        assert_eq!(meets(Event::Swung), ["swing"]);
        let at = Vec3::ZERO;
        let (normal, block) = (at, Block::Concrete);
        let hit = Hit { at, normal, block };
        assert_eq!(meets(Event::Knocked { hit }), ["wall"]);
        let mut health = backup_sim::health::Health::default();
        health.armour[Limb::Head as usize] = Armour {
            holds: 50,
            rating: 1,
        };
        let front = backup_sim::health::Side::Front;
        let mut wounded = |limb, how| {
            let wound: Wound = health.club(limb, front, 10);
            let (who, weak) = (0, false);
            meets(Event::Wounded {
                who,
                at,
                wound,
                weak,
                how,
            })
        };
        assert_eq!(wounded(Limb::Torso, Harm::Blow), ["body"]);
        assert_eq!(wounded(Limb::Head, Harm::Blow), ["armour", "body"]);
        assert!(
            wounded(Limb::Head, Harm::Shot).is_empty(),
            "that is another"
        );
        let pack = paths::core_pack().unwrap();
        let there = files(&pack.join("sounds/strike")).unwrap();
        assert!(heard.iter().all(|name| there.contains_key(*name)));
        assert_eq!(there.len(), 4);
    }

    /// What the player and an enemy who are hurt like this are heard to do in ten seconds.
    fn hurt(command: Command, own: &[(Limb, u16)], other: &[(Limb, u16)]) -> Vec<Cue> {
        let cast = Cast::new(1, &[]).unwrap();
        let mut raid = Raid::new(test_room(1), 4, &Kit::default().rules().unwrap());
        raid = raid.with_enemy(cast.kinds().unwrap()[0]);
        for (limb, left) in own {
            raid = raid.with_hurt(*limb, *left);
        }
        for (limb, left) in other {
            raid = raid.with_hurt_enemies(*limb, *left);
        }
        let (mut cues, mut heard) = (Cues::default(), Vec::new());
        for step in 0..600u32 {
            let before = raid.snapshot();
            // To and fro, or there would soon be a wall.
            let yaw =
                backup_sim::utils::angle::Turn(if step / 60 % 2 == 0 { 0x4000 } else { 0xc000 });
            let events = told(raid.step(&Command { yaw, ..command }));
            let now = raid.snapshot();
            heard.extend(cues.step(&before, &now, &events, false, [Sounding::default(); GUNS]));
        }
        heard
    }

    #[test]
    fn whoever_is_badly_hurt_is_heard() {
        let walk = Command {
            forward: 1,
            ..NOTHING
        };
        let sneak = Command {
            posture: backup_sim::player::Posture::Crouching,
            ..walk
        };
        let of = |heard: &[Cue], name| -> Vec<Cue> {
            let own = heard.iter().filter(|cue| cue.source == Source::Own);
            own.filter(|cue| cue.name == name).copied().collect()
        };
        let legs = Limb::LEGS.map(|leg| (leg, 0));
        let whole = hurt(walk, &[], &[]);
        assert!(
            !whole
                .iter()
                .any(|cue| matches!(cue.name, "grunt" | "heave"))
        );
        let limping = hurt(walk, &legs, &[]);
        let steps = limping.iter();
        let steps = steps.filter(|cue| cue.source == Source::Steps && cue.at.is_none());
        let grunts = of(&limping, "grunt");
        assert_eq!(steps.count(), grunts.len(), "one for every step");
        assert!(grunts.len() > 5, "{}", grunts.len());
        assert!(grunts.windows(2).all(|pair| pair[0].loud != pair[1].loud));
        // On one leg it is every other step, and never as loud.
        for leg in legs {
            let some = of(&hurt(walk, &[leg], &[]), "grunt");
            assert!(some.len() > 5 && some.iter().all(|cue| cue.loud < 0.7));
        }
        let crawl = Command {
            posture: backup_sim::player::Posture::Prone,
            ..walk
        };
        assert!(
            of(&hurt(crawl, &legs, &[]), "grunt").len() <= 1,
            "getting down"
        );
        let quiet = of(&hurt(sneak, &legs, &[]), "grunt");
        assert!(!quiet.is_empty() && quiet.iter().all(|cue| cue.loud < 0.5));
        // A breath takes a little over two seconds, and nothing heaves with one point more.
        let heaves = |left| of(&hurt(NOTHING, &[(Limb::Torso, left)], &[]), "heave").len();
        assert_eq!((heaves(22), heaves(23)), (5, 0));
        let pack = paths::core_pack().unwrap();
        let own = files(&pack.join("sounds/injuries")).unwrap();
        assert!(own["grunt"].len() >= 6 && own["heave"].len() >= 4);
    }

    #[test]
    fn a_hurt_enemy_is_heard_where_it_is() {
        let heard = hurt(NOTHING, &[], &[(Limb::Torso, 15), (Limb::LeftLeg, 0)]);
        for name in ["grunt", "heave"] {
            let mut its = heard.iter().filter(|cue| cue.name == name).peekable();
            assert!(its.peek().is_some(), "{name}");
            assert!(its.all(|cue| cue.source == Source::Enemy(0) && cue.at.is_some()));
        }
        // It does not breathe twice at once.
        assert!(!heard.iter().any(|cue| cue.name == "breathe"));
        let voice = Cast::new(1, &[]).unwrap().npc(0).sounds();
        let voice = files(&paths::core_pack().unwrap().join(voice)).unwrap();
        assert!(voice.contains_key("grunt") && voice.contains_key("heave"));
    }

    /// The first player stands there, and the second shoots, reloads and goes away.
    #[test]
    fn another_player_is_heard_where_they_are() {
        use backup_sim::protocol::Commands;

        let kit = Kit {
            weapons: [Some(Gun::new("weapons/smg9")), None],
            ..Kit::default()
        };
        let loadout = kit.rules().unwrap();
        let hear = |me: u8| {
            let mut raid = Raid::new(test_room(1), 1, &Default::default()).with_player(&loadout);
            let (mut cues, mut heard) = (Cues::new(me, Default::default()), Vec::new());
            for step in 0..240 {
                let walks = Command {
                    // Not at the first one.
                    yaw: backup_sim::utils::angle::Turn(0x8000),
                    forward: i8::from(step > 120),
                    fire: (60..63).contains(&step),
                    reload: (70..73).contains(&step),
                    ..NOTHING
                };
                let before = raid.snapshot();
                let mut commands = Commands::default();
                (commands[0], commands[1]) = (Some(NOTHING), Some(walks));
                let told = raid.step_all(&commands);
                let now = raid.snapshot();
                let guns = [Sounding::default(); GUNS];
                let at = now.players[1].position;
                let new = cues.step(&before, &now, &told, me == 1 && walks.fire, guns);
                heard.extend(new.into_iter().map(|cue| (cue, at)));
            }
            heard
        };
        let (own, other) = (hear(1), hear(0));
        let names =
            |all: &[(Cue, Vec3)]| -> Vec<_> { all.iter().map(|(cue, _)| cue.name).collect() };
        assert!(names(&other).contains(&"fire") && names(&other).contains(&"brass"));
        assert!(names(&other).iter().any(|name| name.ends_with("_walk")));
        for (cue, _) in &own {
            assert_eq!(cue.at, None, "{cue:?}");
        }
        for (cue, at) in &other {
            // Nothing of one's own gun, and all from where they are.
            assert!(!matches!(cue.source, Source::Gun(_)), "{cue:?}");
            assert!(
                cue.at.is_some_and(|from| (from - *at).length() < 1.8),
                "{cue:?}"
            );
        }
        assert_eq!(names(&own), names(&other), "nothing is left out");
    }

    /// Two enemies who find a player that does nothing.
    #[test]
    fn enemies_are_heard_where_they_are_and_the_pack_has_all_of_it() {
        let cast = Cast::new(2, &[]).unwrap();
        let kinds = cast.kinds().unwrap();
        let mut raid = Raid::new(test_room(1), 4, &Kit::default().rules().unwrap());
        for kind in &kinds[..2] {
            raid = raid.with_enemy(*kind);
        }
        raid = raid.with_flood(cast.flood(&kinds), cast.stays);
        let (mut cues, mut heard) = (Cues::default(), Vec::new());
        for _ in 0..60 * 60 {
            let before = raid.snapshot();
            let events = told(raid.step(&NOTHING));
            let now = raid.snapshot();
            for cue in cues.step(&before, &now, &events, false, [Sounding::default(); GUNS]) {
                if let Source::Enemy(who) | Source::EnemyGun(who) = cue.source {
                    let at = now.enemies[usize::from(who)].unwrap().position;
                    assert!(
                        cue.at.is_none_or(|from| (from - at).length() < 2.0),
                        "{cue:?}"
                    );
                }
                heard.push(cue);
            }
        }
        let pack = paths::core_pack().unwrap();
        for cue in &heard {
            let folder = match cue.source {
                Source::Enemy(who) => cast.npc(who.into()).sounds(),
                Source::EnemyGun(who) => {
                    format!(
                        "{}/sounds",
                        cast.npc(who.into()).gun().unwrap().unwrap().folder
                    )
                }
                Source::EnemySteps(_) => "sounds/steps".into(),
                Source::Portal => "sounds/portal".into(),
                Source::Own => "sounds/injuries".into(),
                source => panic!("{source:?}"),
            };
            let found = files(&pack.join(&folder)).unwrap();
            assert!(found.contains_key(cue.name), "{cue:?} in {folder}");
        }
        let count = |name| heard.iter().filter(|cue| cue.name == name).count();
        assert!(count("breathe") > 5 && count("notice") > 0);
        assert!(
            count("hit") + count("flesh") > 0,
            "one of them got the player"
        );
        assert!((count("concrete_run") + count("metal_run")) > 5);
        let portal = files(&pack.join("sounds/portal")).unwrap();
        let all = ["hum", "open", "swarm", "through"];
        assert!(portal.keys().eq(all), "{:?}", portal.keys());
    }
}
