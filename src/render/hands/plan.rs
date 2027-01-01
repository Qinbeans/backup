//! Where everything about a gun goes, worked out from the named points of its models.

use anyhow::{Context, Result};
use backup_sim::player::Magazine;
use backup_sim::utils::vec3::Vec3;

use super::carry::{LEANING, PUSHED_AIMED, in_hand, swung, uneased};
use super::clear;
use super::front;
use super::goggled;
use super::motion::{self, Belongs};
use crate::content::kit;
use crate::content::models::{Piece, Placed, Shape};
use crate::content::pack::{
    self, CANTED, Dot, Jump, MAGNIFIER, Magnifier, Shines, Weapon, first_dot,
};
use crate::render::voxel::Model;
pub use crate::render::voxel::VOXEL;
use crate::utils::rotation::Rotation;

pub struct Planned {
    pub name: String,
    pub model: Model,
    /// Which of its voxels is at the gun's grip.
    pub origin: [f32; 3],
    /// The piece of the gun that it is.
    pub piece: usize,
    pub belongs: Belongs,
    /// If it is only seen with a magazine of some sizes in the gun: how many rounds those hold.
    pub sizes: Option<Vec<u8>>,
}

/// A magazine that goes into a gun, and is not the one of its own model.
struct Other {
    holds: u8,
    model: Model,
    at: [i32; 3],
}

/// Where a hand takes a bolt that it works after each shot.
const BOLT_KNOB: &str = "bolt_knob";
/// Voxels from the glass of a sight to where a hand sets it.
const KNOB: f32 = 9.0;

/// How far a gun is rolled over for its second sight, in degrees.
pub const CANTED_BY: f32 = 45.0;
/// The least from the eye to that one, in metres. It can be further back than the first one.
const CANTED_AWAY: f32 = 0.16;

/// How a gun is aimed with its second sight.
pub struct Canted {
    /// The light in its glass, if it has one.
    pub dot: Option<Dot>,
    /// Of the grip, while the gun is rolled over.
    pub at_eye: Vec3,
    /// Where one looks through it, from the grip.
    pub aim: Vec3,
}

/// How far the opening at the end of a magnifier is from its middle to its rim, in voxels.
const MAGNIFIES: f32 = 6.0;

/// Where rounds go into a launcher.
pub const BREECH: &str = "breech";
/// Where they come out of one that hangs under a gun.
pub const LAUNCHES: &str = "launches";

/// The least from the eye to a sight that is no scope, in metres.
const NEAREST: f32 = 0.08;

/// How much further ahead its sight is than without a slot of its own, in metres.
fn ahead(gun: &kit::Gun, aim: [f32; 3]) -> Result<f32> {
    if gun.slots.is_empty() {
        return Ok(0.0);
    }
    let usual = kit::Gun {
        slots: Default::default(),
        ..gun.at_rest()
    };
    let (usual, now) = (Shape::of_gun(&usual)?, Shape::of_gun(&gun.at_rest())?);
    // Other parts can make the whole longer, and everything is measured from its front.
    let from_grip = |shape: &Shape, aim: [f32; 3]| Some(aim[2] - shape.point("grip")?[2]);
    let was = usual.point("aim").and_then(|aim| from_grip(&usual, aim));
    let is = from_grip(&now, aim);
    Ok(was.zip(is).map_or(0.0, |(was, is)| (was - is) * VOXEL))
}

/// Which sight is looked through.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LooksAt {
    First,
    /// The first one, with the magnifier behind it.
    Magnified,
    Canted,
}

/// What room there is between the eye and the sights of a gun that is at the shoulder.
#[derive(Clone, Copy, Debug)]
pub struct Room {
    /// How much further ahead each sight would have to be for goggles that are down, in metres.
    pub lacks: [f32; 3],
    /// From the eye to the end of its scope, in metres.
    pub to_scope: Option<f32>,
}

/// The room on this gun, without drawing it.
pub fn room(gun: &kit::Gun) -> Result<Room> {
    let plan = Plan::new(gun)?;
    Ok(Room {
        lacks: plan
            .room
            .map(|room| room.err().map_or(0.0, |lacks| lacks.max(VOXEL))),
        to_scope: plan.to_scope,
    })
}

/// The same of a scope.
fn opening(dot: &Dot) -> f32 {
    (dot.glass[0] / 2.0).min(7.0)
}

/// How far the end of a scope is behind the point that one aims with, in metres.
fn behind(shape: &Shape, aim: [f32; 3], dot: &Dot) -> f32 {
    let Some(piece) = shape.piece_with("aim").map(|piece| &shape.pieces[piece]) else {
        return 0.0;
    };
    let [x, y, z] = std::array::from_fn(|i| aim[i] as i32 - piece.at[i]);
    let beside = x + opening(dot) as i32;
    // It can be wider at its end.
    let is_ring = |z: &i32| (0..5).any(|more| piece.model.at([beside + more, y, *z]).is_some());
    let ring = (z..).take_while(is_ring);
    ring.count() as f32 * VOXEL
}

/// How far from the eye an opening looks as large as it should, in metres.
fn close(opening: f32) -> f32 {
    let half = (super::FIELD_OF_VIEW[1] / 2.0).to_radians().tan();
    opening * VOXEL / (half * super::scope::RADIUS)
}

/// What enlarges the first sight.
pub struct Magnified {
    pub by: Magnifier,
    /// Of the grip, while one looks through it.
    pub at_eye: Vec3,
    /// What a hand takes to swing it, with its piece.
    pub body: (usize, Vec3),
}

pub struct Plan {
    pub shape: Shape,
    pub parts: Vec<Planned>,
    /// If it is aimed with a light in a glass.
    pub dot: Option<Dot>,
    pub canted: Option<Canted>,
    pub magnifier: Option<Magnified>,
    /// What can be switched on, each with the place it is at.
    pub shines: Vec<(String, Shines)>,
    /// How bright the flash of a shot is.
    pub flash: f32,
    /// Whether shells fly out of it, and not cases of brass.
    pub throws_shells: bool,
    pub jump: Jump,
    /// From the eye to where it is aimed with, in metres.
    pub eye: f32,
    /// Seconds to raise it to the eye.
    pub raise: f32,
    /// Of the grip.
    pub at_hip: Vec3,
    pub at_eye: Vec3,
    /// How far it goes out of its way while its magnifier swings, and while it is rolled over.
    pub on_the_way: [Vec3; 2],
    /// Where the grip would be behind the first sight if the head stayed at the shoulder, as far back as that is.
    shoulder: f32,
    /// From the eye to the end of its scope while the gun is at the shoulder, in metres.
    to_scope: Option<f32>,
    /// How much further ahead it is held with goggles down, in metres, behind each sight: the first, that with the
    /// magnifier, and the second. If they have no room there, how much further ahead that sight would have to be.
    room: [Result<f32, f32>; 3],
    /// Its own middle, from the grip.
    pub middle: Vec3,
    /// What the other hand takes to load it, each with its piece and in metres from the grip:
    /// the magazine by its lower end, and what closes the gun from above.
    pub magazine: Option<(usize, Vec3)>,
    /// The same end of each of the others that go in, by how many rounds they hold.
    pub others: Vec<(u8, Vec3)>,
    pub slide: Option<(usize, Vec3)>,
    /// The bolt that is worked by hand after each shot, and its knob.
    pub bolt: Option<(usize, Vec3)>,
    /// Where shells go in, from below.
    pub gate: Option<(usize, Vec3)>,
    /// Where its sight is set, with its piece.
    pub knob: Option<(usize, Vec3)>,
    /// The stock and its middle, where a hand takes it to fold it.
    pub stock: Option<(usize, Vec3)>,
}

/// Whether what belongs there, and only to magazines of these sizes, is seen with this one.
pub fn is_seen(belongs: Belongs, sizes: Option<&[u8]>, magazine: Option<Magazine>) -> bool {
    let is_size = |sizes: &[u8]| magazine.is_some_and(|m| sizes.contains(&m.holds));
    belongs.is_seen(magazine) && sizes.is_none_or(is_size)
}

impl Plan {
    pub fn new(gun: &kit::Gun) -> Result<Self> {
        let folder = gun.folder;
        let weapon = Weapon::load(folder)?;
        let handling = weapon.handling;
        let [right, up, back] = handling.held;
        // The stock moves, so it is built as it comes.
        let mut shape = Shape::of_gun(&gun.at_rest())?;
        front::hold(&mut shape, gun)?;
        if shape.is_animated() {
            motion::check(&shape).with_context(|| format!("{folder} cannot be animated"))?;
        }
        let need = |name: &str| {
            let point = shape.point(name);
            point.with_context(|| format!("{folder} has no point {name}"))
        };
        need("muzzle")?;
        need("port")?;
        let (grip, aim) = (need("grip")?, need("aim")?);
        let items = gun.items()?;
        let changes = weapon.changes(&items);
        let shines = items.iter();
        let shines = shines.filter_map(|(place, item)| Some((place.clone(), item.shines?)));

        let others = others(&shape, folder, &weapon.magazines)?;
        let mut parts = Vec::new();
        for (number, piece) in shape.pieces.iter().enumerate() {
            let model = &piece.model;
            let belongs = Belongs::of(piece);
            parts.push(Planned {
                name: piece.name.clone(),
                // One cannot see through voxels.
                model: super::dot::without_glass(model),
                origin: minus(grip, piece.at.map(|n| n as f32)),
                piece: number,
                belongs,
                sizes: sizes(piece, belongs, &weapon.magazines, &others)?,
            });
        }
        let own = shape
            .pieces
            .iter()
            .position(|piece| piece.name == "magazine");
        for other in &others {
            parts.push(Planned {
                name: format!("magazine of {}", other.holds),
                model: other.model.clone(),
                origin: minus(grip, other.at.map(|n| n as f32)),
                piece: own.context("there is no magazine in it")?,
                belongs: Belongs::ToMagazine,
                sizes: Some(vec![other.holds]),
            });
        }
        let middle = shape.size.map(|n| n as f32 / 2.0);
        let hold = |name: &str, spot: &dyn Fn(&Piece) -> [f32; 3]| {
            let piece = shape.pieces.iter().position(|piece| piece.name == name)?;
            let of = &shape.pieces[piece];
            let is_there = of.model.size() != [0; 3];
            is_there.then(|| (piece, metres(minus(spot(of), grip))))
        };
        let magazine = hold("magazine", &|piece: &Piece| {
            lower_end(&piece.model, piece.at)
        });
        let ends = others.iter().map(|other| {
            let end = lower_end(&other.model, other.at);
            (other.holds, metres(minus(end, grip)))
        });
        // Other guns are closed by something at their side, and a hand comes over them too.
        let over = |piece: &Piece| {
            let z = piece.at[2] as f32 + piece.model.size()[2] as f32 / 2.0;
            let top = surface(&shape, grip[0], z, true);
            [grip[0], top.unwrap_or(grip[1]), z]
        };
        // Most of an AR's handle is inside the receiver, so that says where it is pulled.
        let pulled = |piece: &Piece| shape.point("pull").unwrap_or_else(|| over(piece));
        let slide = hold("slide", &back_of_top)
            .or_else(|| hold("charging_handle", &pulled))
            .or_else(|| hold("bolt", &over));
        let bolt = shape.piece_with(BOLT_KNOB);
        let bolt = bolt.zip(shape.point(BOLT_KNOB));
        let bolt = bolt.map(|(piece, at)| (piece, metres(minus(at, grip))));
        let port = need("port")?[2];
        let gate = surface(&shape, grip[0], port, false).filter(|_| magazine.is_none());
        let gate = gate.map(|y| (0, metres(minus([grip[0], y, port], grip))));
        // A launcher is loaded from behind, and so is one that hangs under a gun.
        let breech = shape.piece_with(BREECH).zip(shape.point(BREECH));
        let breech = breech.map(|(piece, at)| (piece, metres(minus(at, grip))));
        let gate = breech.or(gate);
        let dot = first_dot(&items);
        // The gun stays at the shoulder, so a sight further ahead is further from the eye.
        let from_shoulder = handling.eye + ahead(gun, aim)?;
        let shoulder = metres(minus(grip, aim)).z - from_shoulder;
        let scope = dot.as_ref().filter(|dot| dot.is_scope());
        let to_scope = scope.map(|dot| from_shoulder - behind(&shape, aim, dot));
        let handling_eye = match dot {
            Some(dot) if dot.is_scope() => close(opening(dot)) + behind(&shape, aim, dot),
            _ => from_shoulder.max(NEAREST),
        };
        let at_eye = metres(minus(grip, aim)) - Vec3::new(0.0, 0.0, handling_eye);
        let second = items.get(CANTED).zip(shape.point("aim_canted"));
        let canted = second.map(|(item, aim)| {
            let aim = metres(minus(aim, grip));
            let Vec3 { x, y, .. } = Rotation::about(2, CANTED_BY).turn(aim);
            Canted {
                dot: item.dot.clone(),
                at_eye: Vec3::new(-x, -y, at_eye.z.min(-CANTED_AWAY - aim.z)),
                aim,
            }
        });
        let magnifier = items.get(MAGNIFIER).and_then(|item| item.magnifier);
        let end = shape.point("aim_magnifier");
        let magnifier = magnifier.zip(end).map(|(by, end)| {
            let behind = metres(minus(end, grip)).z;
            let [x, y, z] = end;
            Magnified {
                by,
                at_eye: Vec3 {
                    z: at_eye.z.min(-close(MAGNIFIES) - behind),
                    // It is not always as high as the sight in front of it.
                    ..metres(minus(grip, end))
                },
                body: (
                    shape.piece_with("aim_magnifier").unwrap_or(0),
                    metres(minus([x - KNOB, y, z - KNOB], grip)),
                ),
            }
        });
        let knob = dot.map(|dot| {
            let [x, y, z] = aim;
            // A scope is turned by its end, and others have buttons at their side.
            let side = x - dot.glass[0] / 2.0 - KNOB;
            let at = [side, y, if dot.is_scope() { z - 11.0 } else { z }];
            let piece = shape.piece_with("aim").unwrap_or(0);
            (piece, metres(minus(at, grip)))
        });
        Ok(Self {
            knob,
            stock: hold("stock", &|piece: &Piece| {
                let size = piece.model.size();
                std::array::from_fn(|i| piece.at[i] as f32 + size[i] as f32 / 2.0)
            }),
            dot: dot.cloned(),
            canted,
            magnifier,
            shines: shines.collect(),
            flash: changes.flash,
            throws_shells: weapon.throws_shells(),
            jump: weapon.jump(),
            eye: handling_eye,
            raise: handling.raise_ms as f32 * changes.raise_ms / 1000.0,
            at_hip: Vec3::new(right, up, back),
            at_eye,
            on_the_way: [Vec3::ZERO; 2],
            shoulder,
            to_scope,
            room: [Ok(0.0); 3],
            middle: metres(minus(middle, grip)),
            magazine,
            others: ends.collect(),
            slide,
            bolt,
            gate,
            parts,
            shape,
        }
        .kept_clear())
    }

    /// Held further ahead at the eye, if something of it would be too near there.
    fn kept_clear(mut self) -> Self {
        // Only what is around the eye can ever come near it.
        const AROUND: f32 = 0.45;
        let eye = Vec3::ZERO - self.at_eye;
        let outsides = self.parts.iter();
        let outsides = outsides.map(|part| clear::outside(part, eye, AROUND));
        let outsides: Vec<_> = outsides.collect();
        // Of a gun held like this: where its grip is, how far it is rolled over and how far its
        // magnifier is aside.
        type At = (Vec3, f32, f32);
        let voxels = |(at_eye, over, aside): At| {
            let held = Placed {
                turn: Rotation::about(2, over),
                by: at_eye,
            };
            let pieces = self.shape.pieces.iter();
            let moved = pieces.map(|piece| match Shape::swings(&piece.name) {
                true => swung(aside),
                false => Placed::AT_REST,
            });
            let placed = self.shape.placed(&moved.collect::<Vec<_>>());
            // The magazine is far below, and not always there.
            let parts = self.parts.iter().zip(&outsides);
            let parts = parts.filter(|(part, _)| part.belongs == Belongs::ToGun);
            let held = |part: &Planned| in_hand(&self.shape, held, placed[part.piece]);
            let parts = parts.map(|(part, cells)| (cells.as_slice(), held(part)));
            parts.collect::<Vec<_>>()
        };
        // Halfway from one to the other, a corner can come nearer than at both ends.
        let on_the_way = |ways: &[(At, At)]| {
            let needed = clear::DETOURS.map(|way| {
                let mut most = 0.0_f32;
                for ((from, over, aside), (to, over_to, aside_to)) in ways {
                    for part in [0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9] {
                        let between = |from: f32, to: f32| from + (to - from) * part;
                        let aside = uneased(between(*aside, *aside_to));
                        let at = from.lerp(*to, part);
                        let held = voxels((at, between(*over, *over_to), aside));
                        let by = clear::further(&held, way, 0.0);
                        most = most.max(by / clear::arc(part));
                    }
                }
                way * most
            });
            let shortest = |a: &Vec3, b: &Vec3| a.length().total_cmp(&b.length());
            needed.into_iter().min_by(shortest).unwrap_or(Vec3::ZERO)
        };
        // Half as much again, since it jumps up as well, and twice that if it does so a lot.
        let jumps = 1.5 + ((self.jump.up - 8.0) / 10.0).clamp(0.0, 0.5);
        let thrown = self.jump.back * PUSHED_AIMED * jumps;
        let kept = |at: Vec3, over: f32, asides: &[f32]| {
            // Just before it is up it still leans over.
            const NEARLY: f32 = 0.94;
            let leans = LEANING * clear::arc(NEARLY);
            let nearly = self.at_hip.lerp(at, NEARLY);
            let ways = asides.iter().flat_map(|aside| {
                let held = [(at, over, *aside), (nearly, over + leans, *aside)];
                held.into_iter().flat_map(voxels)
            });
            let ways: Vec<_> = ways.collect();
            at + clear::AHEAD * clear::further(&ways, clear::AHEAD, thrown)
        };
        let first = kept(self.at_eye, 0.0, &[1.0]);
        let magnified = self.magnifier.as_ref();
        let magnified = magnified.map(|by| kept(by.at_eye, 0.0, &[0.0]));
        let second = self.canted.as_ref();
        let second = second.map(|by| kept(by.at_eye, CANTED_BY, &[0.0, 1.0]));
        let aside = (first, 0.0, 1.0);
        let up = magnified.map(|at| (at, 0.0, 0.0));
        let swinging: Vec<_> = up.map(|up| (up, aside)).into_iter().collect();
        let mut rolling = Vec::new();
        if let Some(second) = second {
            rolling.push((aside, (second, CANTED_BY, 1.0)));
            rolling.extend(up.map(|up| (up, (second, CANTED_BY, 0.0))));
        }
        let ways = [on_the_way(&swinging), on_the_way(&rolling)];
        let needed = |(at, over, aside): At| {
            let held = voxels((at, over, aside));
            let cells = held
                .iter()
                .flat_map(|(cells, held)| cells.iter().map(|cell| held.put(*cell)));
            cells
                .filter_map(goggled::further)
                .max_by(|a, b| a.total_cmp(b))
        };
        let room = |(at, over, aside): At| {
            let most = at.z - (self.shoulder - goggled::LEANS);
            let mut by = 0.0;
            // Something else can be there once the gun is further ahead, but that soon ends.
            for _ in 0..4 {
                let at = at - Vec3::new(0.0, 0.0, by);
                let Some(more) = needed((at, over, aside)) else {
                    return Ok(by);
                };
                by += more;
                if by > most {
                    break;
                }
            }
            Err((by - most).max(0.0))
        };
        let room = [
            room(aside),
            up.map_or(Ok(0.0), room),
            second.map_or(Ok(0.0), |second| room((second, CANTED_BY, 1.0))),
        ];
        self.on_the_way = ways;
        self.room = room;
        self.eye += self.at_eye.z - first.z;
        self.at_eye = first;
        if let Some((by, at)) = self.magnifier.as_mut().zip(magnified) {
            by.at_eye = at;
        }
        if let Some((by, at)) = self.canted.as_mut().zip(second) {
            by.at_eye = at;
        }
        self
    }

    /// Whether goggles can stay down before the eyes while one looks through this sight.
    pub fn has_room(&self, looks: LooksAt) -> bool {
        self.room[looks as usize].is_ok()
    }

    /// How much further ahead it is held with goggles down, in metres, by how far its magnifier is aside and how far
    /// it is rolled over, from 0 to 1.
    pub fn for_goggles(&self, aside: f32, canted: f32) -> f32 {
        let [first, magnified, second] = self.room.map(Result::unwrap_or_default);
        let between = |from: f32, to: f32, part: f32| from + (to - from) * part;
        let first = match self.magnifier {
            Some(_) => between(magnified, first, aside),
            None => first,
        };
        match self.canted {
            Some(_) => between(first, second, canted),
            None => first,
        }
    }

    /// Where a hand takes this magazine, by its lower end, with the piece of the gun that it is.
    pub fn end_of(&self, magazine: Option<Magazine>) -> Option<(usize, Vec3)> {
        let (piece, own) = self.magazine?;
        let holds = magazine.map(|magazine| magazine.holds);
        let other = self.others.iter().find(|(other, _)| Some(*other) == holds);
        Some((piece, other.map_or(own, |(_, end)| *end)))
    }

    /// Whether the other hand has no place of its own on it: it goes around the first one.
    pub fn is_short(&self) -> bool {
        /// So near to the grip, in metres, there is no room for it.
        const NEAR: f32 = 0.09;
        self.point("support").unwrap_or_default().length() < NEAR
    }

    /// From its muzzle to its other end, in metres.
    pub fn length(&self) -> f32 {
        self.shape.size[2] as f32 * VOXEL
    }

    /// The corners of a box around it, in metres from the grip.
    pub fn corners(&self) -> [Vec3; 8] {
        let grip = self.shape.point("grip").unwrap_or_default();
        std::array::from_fn(|corner| {
            let end = |i: usize| {
                if corner >> i & 1 == 1 {
                    self.shape.size[i]
                } else {
                    0
                }
            };
            metres(minus(std::array::from_fn(|i| end(i) as f32), grip))
        })
    }

    /// How large the glass that enlarges is, from its middle to its rim in voxels, if there is one.
    pub fn enlarges(&self) -> Option<f32> {
        let scope = self.dot.as_ref().filter(|dot| dot.is_scope());
        let magnifier = self.magnifier.as_ref().map(|_| MAGNIFIES);
        magnifier.or_else(|| scope.map(opening))
    }

    /// Where the middle of that is, in metres from the grip, and the point on the same piece.
    pub fn opens(&self) -> Option<(&'static str, Vec3)> {
        if self.magnifier.is_some() {
            return Some(("aim_magnifier", self.point("aim_magnifier")?));
        }
        let dot = self.dot.as_ref()?;
        let end = behind(&self.shape, self.shape.point("aim")?, dot);
        Some(("aim", self.point("aim")? + Vec3::new(0.0, 0.0, end)))
    }

    /// Where a named point is, in metres from the grip.
    pub fn point(&self, name: &str) -> Option<Vec3> {
        let grip = self.shape.point("grip").unwrap_or_default();
        Some(metres(minus(self.shape.point(name)?, grip)))
    }
}

/// All that go into a gun but the first, which is in its own model.
fn others(shape: &Shape, gun: &str, magazines: &[String]) -> Result<Vec<Other>> {
    let mut all = Vec::new();
    for id in magazines.iter().skip(1) {
        let folder = format!("magazines/{}", pack::name(id)?);
        let (model, at, _) = (shape.magazine(gun, &folder)?)
            .with_context(|| format!("{id} is the first of {gun}'s magazines"))?;
        let holds = pack::Magazine::load(id)?.holds;
        all.push(Other { holds, model, at });
    }
    Ok(all)
}

/// The sizes of the magazines that a piece of a gun is seen with, unless that is all of them. Rounds
/// that show through a long one would hang in the air under a short one.
fn sizes(
    piece: &Piece,
    belongs: Belongs,
    magazines: &[String],
    others: &[Other],
) -> Result<Option<Vec<u8>>> {
    let Some(own) = magazines.first().filter(|_| !others.is_empty()) else {
        return Ok(None);
    };
    let own = pack::Magazine::load(own)?.holds;
    Ok(match belongs {
        Belongs::ToGun | Belongs::Round => None,
        Belongs::ToMagazine => Some(vec![own]),
        Belongs::Fill(_) => {
            let reach = others.iter().filter(|other| other.at[1] <= piece.at[1]);
            Some(std::iter::once(own).chain(reach.map(|o| o.holds)).collect())
        }
    })
}

/// The middle of the lowest layers of a magazine, in the whole gun. It leans.
fn lower_end(model: &Model, at: [i32; 3]) -> [f32; 3] {
    const LAYERS: i32 = 3;
    let mut ends = [[i32::MAX; 3], [i32::MIN; 3]];
    let [wide, _, long] = model.size();
    let cells = (0..LAYERS).flat_map(|y| (0..wide).map(move |x| (x, y)));
    let cells = cells.flat_map(|(x, y)| (0..long).map(move |z| [x, y, z]));
    for cell in cells.filter(|cell| model.at(*cell).is_some()) {
        for (i, n) in cell.into_iter().enumerate() {
            ends[0][i] = ends[0][i].min(n);
            ends[1][i] = ends[1][i].max(n + 1);
        }
    }
    let middle = |i: usize| (ends[0][i] + ends[1][i]) as f32 / 2.0;
    let [x, y, z] = at.map(|n| n as f32);
    [x + middle(0), y, z + middle(2)]
}

/// How high the highest or the lowest voxel of a gun is here, if there is any.
fn surface(shape: &Shape, x: f32, z: f32, top: bool) -> Option<f32> {
    let heights = shape.pieces.iter().flat_map(|piece| {
        let [px, py, pz] = piece.at;
        let filled = move |y: &i32| {
            let cell = [x as i32 - px, *y, z as i32 - pz];
            piece.model.at(cell).is_some()
        };
        let filled = (0..piece.model.size()[1]).filter(filled);
        filled.map(move |y| y + py)
    });
    let height = if top {
        heights.max().map(|y| y + 1)
    } else {
        heights.min()
    };
    height.map(|y| y as f32)
}

/// Where a hand that comes from above takes a slide: as wide as a hand from its back end.
fn back_of_top(piece: &Piece) -> [f32; 3] {
    const FROM_BACK: f32 = 16.0;
    let ([x, y, z], [wide, high, long]) = (piece.at, piece.model.size());
    let middle = x as f32 + wide as f32 / 2.0;
    [middle, (y + high) as f32, (z + long) as f32 - FROM_BACK]
}

fn metres(voxels: [f32; 3]) -> Vec3 {
    let [x, y, z] = voxels.map(|n| n * VOXEL);
    Vec3::new(x, y, z)
}

fn minus(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    std::array::from_fn(|i| a[i] - b[i])
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use std::collections::BTreeSet;
    use std::sync::Mutex;

    use backup_sim::stash::{Grid, Item, Mount, Side, Size, Stash};

    use crate::content::models::bolted;
    use crate::content::pack::{self, Npc};
    use crate::content::placeholders;
    use crate::storage::stash::Locker;

    /// The corners of a gun whose grip is here.
    fn corners(plan: &Plan, grip: Vec3) -> Vec<Vec3> {
        let meshes = |part: &Planned| part.model.whole(VOXEL, part.origin);
        let arrays: Vec<_> = plan.parts.iter().flat_map(meshes).collect();
        let corners = arrays.iter().flat_map(|part| part.vertices.chunks_exact(3));
        corners
            .map(|c| grip + Vec3::new(c[0], c[1], c[2]))
            .collect()
    }

    /// Every weapon there is as it comes, and with everything that can be fitted to it, one at
    /// a time but for what that goes on. The shotguns with a lot on them too.
    pub fn guns() -> Vec<kit::Gun> {
        let (mut guns, mut tried) = (Vec::new(), BTreeSet::new());
        let catalogue = placeholders::catalogue().unwrap();
        for kind in placeholders::weapons() {
            let folder = placeholders::looks(kind).model.expect("a model");
            let weapon = Weapon::load(folder).unwrap();
            let new = kit::Gun::new(folder);
            let is_rifle = weapon.tags.iter().any(|tag| tag == "rifle");
            let mounts = &catalogue.kind(&catalogue.new_item(kind)).unwrap().mounts;
            let all: Vec<_> = mounts.iter().map(|mount| mount.name.clone()).collect();
            guns.push(new.clone());
            for mount in mounts {
                for item in &mount.takes {
                    // A place is where it is on all rifles that have the same ones, so one of
                    // them is enough for each part.
                    let tried_here = (all.clone(), mount.name.clone(), item.clone());
                    let is_magazine = mount.name == placeholders::MAGAZINE;
                    if is_magazine || is_rifle && !tried.insert(tried_here) {
                        continue;
                    }
                    guns.extend(ways(&new, &mount.name, item, mounts));
                }
            }
        }
        assert!(guns.len() >= 8);
        // Those that others carry.
        let elite = ["giselle", "hyna", "mk4", "mk7", "saba"];
        let elite = elite.map(|gun| format!("elite_raider_{gun}"));
        let raiders = ["raider_a", "raider_b", "raider_f", "hunter_b"].map(str::to_owned);
        for npc in raiders.into_iter().chain(elite) {
            let npc = Npc::load(&npc).unwrap();
            guns.push(npc.gun().unwrap().expect("a gun"));
        }
        guns.extend(loaded_with_parts());
        // As the rules put them together, with every part in a slot of its own.
        let mut locker = Locker::unsaved().unwrap();
        for gun in guns.iter_mut().filter(|gun| gun.slots.is_empty()) {
            if let Some(whole) = put_together(gun, &mut locker) {
                gun.slots = whole.slots;
            }
        }
        // What needs two others can be reached in several ways.
        let mut each: Vec<kit::Gun> = Vec::new();
        for gun in guns {
            if !each.contains(&gun) {
                each.push(gun);
            }
        }
        each
    }

    /// With that at this place, and with whatever there is that brings the place.
    fn ways(gun: &kit::Gun, place: &str, item: &str, mounts: &[Mount]) -> Vec<kit::Gun> {
        let mount = mounts.iter().find(|mount| mount.name == place).unwrap();
        let own = mount.parts.get(item).into_iter();
        let needs = [&mount.terms].into_iter().chain(own);
        let before = &gun.fitted;
        let mut below = vec![gun.clone()];
        let needs = needs.flat_map(|terms| terms.needs.iter().map(move |kinds| (kinds, &terms.at)));
        for (kinds, at) in needs {
            let counts = |place: &String| at.is_empty() || at.contains(place);
            let with = |gun: &kit::Gun| {
                let is_there = gun.fitted.iter().any(|(place, on)| {
                    if !counts(place) {
                        return false;
                    }
                    let looks = kinds.iter().map(|kind| placeholders::looks(kind).model);
                    looks.flatten().any(|model| model == *on)
                });
                if is_there {
                    return vec![gun.clone()];
                }
                let on = kinds.iter().flat_map(|kind| {
                    let mut there = mounts.iter().filter(|mount| counts(&mount.name));
                    let place = there.find(|mount| mount.takes(kind)).unwrap();
                    // Not in the place of what was put on for another need.
                    let is_free =
                        gun.fitted.get(place.name.as_str()) == before.get(place.name.as_str());
                    let on = is_free.then(|| ways(gun, &place.name, kind, mounts));
                    on.unwrap_or_default()
                });
                on.collect()
            };
            below = below.iter().flat_map(with).collect();
        }
        let item = placeholders::looks(item).model.unwrap();
        below.into_iter().map(|gun| gun.with(place, item)).collect()
    }

    /// Shotguns with many things on them at once.
    pub fn loaded_with_parts() -> [kit::Gun; 4] {
        let with = |gun: &'static str, parts: &[(&str, &'static str)]| {
            let gun = kit::Gun::new(gun);
            parts.iter().fold(gun, |gun, (at, on)| gun.with(at, on))
        };
        let bernard = |more: &[(&str, &'static str)]| {
            let parts = [
                ("barrel", "items/bernard_choke_barrel"),
                ("choke", "items/silentco_salvage"),
                ("tube", "items/tony_tube"),
                ("pump", "items/tony_slots"),
                ("left", "items/shurfire_torch"),
                ("right", "items/lazer_box"),
                ("under", "items/slanted_foregrip"),
                ("side", "items/shell_holder"),
            ];
            with("weapons/bernard", &[&parts, more].concat())
        };
        let add = |more: &[(&str, &'static str)]| {
            let parts = [
                ("muzzle", "items/add_choke_adapter"),
                ("choke", "items/silentco_salvage"),
                ("tube", "items/add_long_tube"),
                ("pump", "items/swiss_pump"),
                ("left", "items/shurfire_torch"),
                ("right", "items/lazer_box"),
                ("side", "items/shell_holder"),
            ];
            with("weapons/add", &[&parts, more].concat())
        };
        let mut folded = bernard(&[
            ("stock", "items/hula_hoop_stock"),
            ("rail", "items/eww_rail"),
            ("sight", "items/maelstrom_sparq"),
        ]);
        folded.flipped = true;
        let mut open = add(&[
            ("rail", "items/bee_square_rail"),
            ("sight", "items/eyeotek_holo"),
            ("under", "items/slanted_foregrip"),
        ]);
        open.flipped = true;
        [
            bernard(&[("stock", "items/slide_whistle_stock")]),
            folded,
            add(&[
                ("stock", "items/lumberjack_stock"),
                ("rail", "items/tall_order_rail"),
                ("sight", "items/scalawag_leap"),
                ("scope", "items/maelstrom_rasor"),
                ("under", "items/finger_stop"),
            ]),
            open,
        ]
    }

    /// Several at once: they are many, and what is done with each takes a while.
    pub fn each_gun(check: impl Fn(kit::Gun) + Sync) {
        each_of(&guns(), check);
    }

    pub fn each_of(guns: &[kit::Gun], check: impl Fn(kit::Gun) + Sync) {
        const AT_ONCE: usize = 4;
        std::thread::scope(|scope| {
            for part in 0..AT_ONCE {
                let own = guns.iter().skip(part).step_by(AT_ONCE).cloned();
                scope.spawn(|| own.for_each(&check));
            }
        });
    }

    /// In every gun the upper end of all is where that of its own magazine is, so that it moves in
    /// a reload as that one does and is out of sight when the rules swap them.
    #[test]
    fn every_magazine_sits_in_its_gun_like_the_first() {
        let guns = crate::content::placeholders::weapons();
        for gun in guns.filter_map(|kind| crate::content::placeholders::looks(kind).model) {
            let plan = Plan::new(&kit::Gun::new(gun)).unwrap();
            let Some((piece, _)) = plan.magazine else {
                continue;
            };
            let own = &plan.shape.pieces[piece];
            let own = own.at[1] + own.model.size()[1];
            let weapon = Weapon::load(gun).unwrap();
            let others = others(&plan.shape, gun, &weapon.magazines).unwrap();
            assert_eq!(others.len(), plan.others.len());
            for other in others {
                let top = other.at[1] + other.model.size()[1];
                assert_eq!(top, own, "{gun} with {}", other.holds);
                // Not in front of the hand on the grip, nor in the eye.
                assert!(other.model.size()[1] < 110, "{gun} with {}", other.holds);
            }
            for holds in weapon.magazines.iter().map(|id| {
                let magazine = pack::Magazine::load(id).unwrap();
                magazine.rules(&weapon.muzzle.round).unwrap()
            }) {
                let seen = plan.parts.iter().filter(|part| {
                    part.belongs == Belongs::ToMagazine
                        && is_seen(part.belongs, part.sizes.as_deref(), Some(holds))
                });
                assert_eq!(seen.count(), 1, "{gun}: {holds:?}");
            }
        }
    }

    #[test]
    fn everything_that_fits_is_on_the_gun() {
        each_gun(|gun| {
            let plan = Plan::new(&gun).unwrap();
            for (place, item) in &gun.fitted {
                // Without a front sight, which stands somewhere else, or what swings aside.
                let folder = bolted::folder(place, item);
                let own = Shape::load(&folder).unwrap().turned_for(place);
                let pieces = own.pieces.iter().enumerate();
                let pieces = pieces.filter(|(i, _)| !own.is_part_of(*i, &["front", "hinge"]));
                let pieces: Vec<_> = pieces.map(|(_, piece)| piece).collect();
                let own: [i32; 3] = std::array::from_fn(|i| {
                    let low = pieces.iter().map(|piece| piece.at[i]).min();
                    let high = pieces.iter().map(|p| p.at[i] + p.model.size()[i]).max();
                    high.unwrap() - low.unwrap()
                });
                // It is called as what it replaces, or else as itself. The same can be on two sides.
                let called = |part: &&Planned| part.name == *item || part.name == *place;
                let mut parts = plan.parts.iter().filter(called);
                let part = parts.find(|part| part.model.size() == own);
                let part = part.unwrap_or_else(|| panic!("no {item} of {own:?} on {gun:?}"));
                let right = (own[0] as f32 - part.origin[0]) * VOXEL;
                assert!(place != "side" || right < 0.0, "it is on the left: {right}");
            }
        });
    }

    #[test]
    fn no_gun_reaches_the_eye() {
        let half = (super::super::FIELD_OF_VIEW[0] / 2.0).to_radians().tan();
        each_gun(|gun| {
            let plan = Plan::new(&gun).unwrap();
            for corner in corners(&plan, plan.at_hip) {
                // A long stock ends beside the player, below what they see.
                let away = -corner.z;
                let seen = corner.y > -away * half && corner.x < away * half * 2.0;
                assert!(away > 0.06 || !seen, "{gun:?} at {corner:?}");
            }
        });
    }

    /// Cut open by the camera, a gun shows that it is hollow.
    #[test]
    fn nothing_is_too_near_while_aiming() {
        let half = (super::super::FIELD_OF_VIEW[1] / 2.0).to_radians().tan();
        each_gun(|gun| {
            let plan = Plan::new(&gun).unwrap();
            if plan.magnifier.is_some() {
                // One looks through it as through a scope, and has a test of its own for the rest.
                return;
            }
            for corner in corners(&plan, plan.at_eye) {
                let away = -corner.z;
                // Twice as wide as high is wider than most screens.
                let seen = corner.y.abs() < away * half && corner.x.abs() < away * half * 2.0;
                let near = (0.0..0.03).contains(&away);
                assert!(!(near && seen), "{gun:?} at {corner:?}");
            }
        });
    }

    /// When a gun is up, its front sight ends at the middle of the view, give or take a
    /// voxel, and nothing hides what is above it.
    #[test]
    fn the_sights_are_in_line_with_the_eye() {
        each_gun(|mut gun| {
            // Who clamps something in front of a sight sees that.
            gun.fitted.remove("top_2");
            let plan = Plan::new(&gun).unwrap();
            if plan.magnifier.is_some() || plan.dot.as_ref().is_some_and(Dot::is_scope) {
                // The gun is gone once the eye is at that.
                return;
            }
            let corners = corners(&plan, plan.at_eye);
            // A line of sight just above the middle.
            // With the red dot it is in the glass, which nothing may hide at all.
            for Planned { model, origin, .. } in &plan.parts {
                let [wide, high, long] = model.size();
                for z in 0..long {
                    let away = (z as f32 + 0.5 - origin[2]) * VOXEL + plan.at_eye.z;
                    if away > 0.0 {
                        continue;
                    }
                    let x = (0.0 - plan.at_eye.x) / VOXEL + origin[0];
                    let y = (0.0 - plan.at_eye.y) / VOXEL + origin[1] + 1.5;
                    let cell = [(x - 0.25).floor() as i32, y.floor() as i32, z];
                    let inside = (0..wide).contains(&cell[0]) && (0..high).contains(&cell[1]);
                    let hidden = inside && model.at(cell).is_some();
                    assert!(!hidden, "{gun:?} is in the way at {cell:?}");
                }
            }
            // Through the rings of a mount without a scope there is nothing to see.
            let holds = |item: &&str| Shape::load(item).unwrap().point("scope").is_some();
            if plan.dot.is_some() || gun.fitted.get("sight").is_some_and(holds) {
                return;
            }
            // The furthest thing near the middle of the view is the front sight.
            let near = |c: &&Vec3| c.x.abs() < VOXEL * 1.01 && c.y.abs() < VOXEL * 1.01;
            let front = corners.iter().filter(near).map(|c| c.z);
            let front = front.min_by(f32::total_cmp);
            let front = front.unwrap_or_else(|| panic!("no front sight: {gun:?}"));
            // On the short rail of a shotgun, a launcher or a cover they stand close to each other.
            let is_short = ["rail", "cover"]
                .iter()
                .any(|on| gun.fitted.contains_key(*on));
            let apart = if is_short { 0.0 } else { 0.07 };
            assert!(
                front < -plan.eye - apart || front < -0.2 && apart == 0.0,
                "{gun:?}: {front}"
            );
        });
    }

    /// A gun with the cover and the handguard that have rails, if it has a choice, and without a scope at its side, which does not go with such a cover.
    fn with_rails(folder: &'static str) -> kit::Gun {
        let places = Weapon::load(folder).unwrap().places;
        let mut gun = kit::Gun::new(folder);
        let cover = ["rail", "cover"][usize::from(places.contains_key("cover"))];
        for place in [cover, "handguard"] {
            let mut ids = places.get(place).into_iter().flatten();
            if let Some(last) = ids.rfind(|id| !id.ends_with("_scope")) {
                let last = placeholders::folder(&pack::Item::folder(last).unwrap());
                gun = gun.with(place, last.unwrap());
            }
        }
        if places.contains_key(cover) {
            gun.fitted.remove("scope");
        }
        with_a_cover_that_goes(gun)
    }

    /// Some covers hang on a handguard of their own: with another one, the last that needs none.
    fn with_a_cover_that_goes(gun: kit::Gun) -> kit::Gun {
        let guard = gun.fitted.get("handguard").copied();
        let goes = |id: &&String| {
            let folder = pack::Item::folder(id).unwrap();
            let needs = pack::Item::load(&folder).unwrap().needs;
            let is_on = |id: &String| {
                let folder = pack::Item::folder(id).unwrap();
                placeholders::folder(&folder) == guard
            };
            needs.iter().all(|any| any.iter().any(is_on))
        };
        let places = Weapon::load(gun.folder).unwrap().places;
        let Some(cover) = places.get("cover").and_then(|ids| ids.iter().rfind(goes)) else {
            return gun;
        };
        let cover = placeholders::folder(&pack::Item::folder(cover).unwrap());
        gun.with("cover", cover.unwrap())
    }

    /// As it is once somebody has put it together, with each part in a slot of its own. None if its rails
    /// are too short for all of that, or if it cannot be.
    /// The parts are in its slots, if it tells any.
    pub fn put_together(gun: &kit::Gun, locker: &mut Locker) -> Option<kit::Gun> {
        let is_model = |kind: &str, folder: &str| placeholders::looks(kind).model == Some(folder);
        let kind = placeholders::weapons()
            .find(|kind| is_model(kind, gun.folder))
            .unwrap();
        let catalogue = &locker.catalogue;
        let mounts = &catalogue.kind(&catalogue.new_item(kind)).unwrap().mounts;
        let parts = gun.fitted.iter().map(|(place, folder)| {
            let at = mounts.iter().position(|mount| mount.name == *place)?;
            let kind = mounts[at].takes.iter().find(|kind| is_model(kind, folder));
            let slot = gun.slots.get(place).copied();
            let item = catalogue.new_item(kind?);
            Some((at as u8, Item { slot, ..item }))
        });
        let parts = parts.collect::<Option<Vec<_>>>()?;
        let mut stash = Stash::new(Size::new(60, 60));
        let id = stash
            .add_anywhere(&catalogue.new_item(kind), Grid::Stash, catalogue)
            .unwrap();
        // Nobody can have some, such as a second sight beside a mount with no scope in it.
        stash.fit_all(id, parts, catalogue).ok()?;
        locker.stash = stash;
        locker.gun(id)
    }

    fn all_put_together(guns: Vec<kit::Gun>) -> Vec<kit::Gun> {
        let mut locker = Locker::unsaved().unwrap();
        let can = guns.iter().filter_map(|gun| put_together(gun, &mut locker));
        let can: Vec<_> = can.collect();
        assert!(
            can.len() * 3 > guns.len() * 2,
            "{} of {}",
            can.len(),
            guns.len()
        );
        can
    }

    /// Those without rails take no lights and no grips.
    fn without_sides_if_there_are_none(gun: &mut kit::Gun) {
        if Shape::of_gun(gun).is_err() {
            for place in ["left", "right", "under"] {
                gun.fitted.remove(place);
            }
        }
    }

    /// Every gun with each second sight that goes on it, beside each first one and with whatever
    /// else can be on its rails.
    pub fn with_second_sights() -> Vec<kit::Gun> {
        let mut guns = Vec::new();
        for kind in placeholders::weapons() {
            let folder = placeholders::looks(kind).model.unwrap();
            let places = Weapon::load(folder).unwrap().places;
            let all = |place: &str| {
                let ids = places.get(place).into_iter().flatten();
                let models = ids.map(|id| pack::Item::folder(id).unwrap());
                let models = models.map(|model| placeholders::folder(&model).unwrap());
                models.collect::<Vec<_>>()
            };
            for second in all(CANTED) {
                let mut gun = with_rails(folder).with(CANTED, second);
                for place in ["left", "right", "under"] {
                    if let Some(first) = all(place).first() {
                        gun = gun.with(place, first);
                    }
                }
                without_sides_if_there_are_none(&mut gun);
                for handguard in all("handguard") {
                    let gun = gun.clone().with("handguard", handguard);
                    let mut gun = with_a_cover_that_goes(gun);
                    without_sides_if_there_are_none(&mut gun);
                    guns.push(gun);
                }
                for sight in all("sight") {
                    let gun = gun.clone().with("sight", sight);
                    if Shape::load(sight).unwrap().point("scope").is_some() {
                        let scopes = all("scope").into_iter();
                        guns.extend(scopes.map(|scope| gun.clone().with("scope", scope)));
                    }
                    guns.push(gun);
                }
            }
        }
        assert!(guns.len() > 200, "{}", guns.len());
        guns
    }

    /// Nothing goes through it, and nothing hides what one sees through it.
    #[test]
    fn a_second_sight_has_room_beside_everything_else() {
        let wrong = Mutex::new(BTreeSet::new());
        each_of(&all_put_together(with_second_sights()), |gun| {
            let shape = Shape::of_gun(&gun).unwrap();
            let second = gun.fitted[CANTED];
            let is_it = |piece: &&Piece| piece.name.starts_with(second);
            let own: Vec<_> = shape.pieces.iter().filter(is_it).collect();
            let all = Shape::load(second).unwrap().pieces.len();
            assert_eq!(own.len(), all, "{gun:?} has not all of it");
            // With a front sight of its own, two sights can be too much for a short rail.
            const SHORT: u8 = 33;
            let is_short = shape.slots_on(gun.folder, Side::Top).unwrap().count() < SHORT;
            for piece in &shape.pieces {
                if piece.name.starts_with(second) {
                    continue;
                }
                for own in &own {
                    let is_apart = |i: usize| {
                        let end = |piece: &Piece| piece.at[i] + piece.model.size()[i];
                        end(own) <= piece.at[i] || end(piece) <= own.at[i]
                    };
                    if (0..3).any(is_apart) {
                        continue;
                    }
                    let [wide, high, long] = own.model.size();
                    let cells = (0..wide).flat_map(|x| {
                        (0..high).flat_map(move |y| (0..long).map(move |z| [x, y, z]))
                    });
                    let both = cells.filter(|cell| {
                        let other = std::array::from_fn(|i| cell[i] + own.at[i] - piece.at[i]);
                        let size = piece.model.size();
                        let inside = (0..3).all(|i| (0..size[i]).contains(&other[i]));
                        inside && own.model.at(*cell).is_some() && piece.model.at(other).is_some()
                    });
                    let both = both.count();
                    // Those of the SMG9 are in one, as long as its rail.
                    let fronts = ["/front", "/smg9_irons", "/front_leaf"];
                    let is_front = [own, piece]
                        .iter()
                        .any(|it| fronts.iter().any(|front| it.name.ends_with(front)));
                    if both > 0 && !(is_short && is_front) {
                        wrong.lock().unwrap().insert(format!(
                            "{} {}: {} in {both}",
                            gun.folder, own.name, piece.name
                        ));
                    }
                }
            }
            let plan = Plan::new(&gun).unwrap();
            let aim = plan.canted.as_ref().unwrap().aim;
            let over = Rotation::about(2, -CANTED_BY).turn(Vec3::new(0.0, 1.5, 0.0));
            for part in &plan.parts {
                let at = |i: usize, aim: f32, over: f32| {
                    (aim / VOXEL + part.origin[i] + over).floor() as i32
                };
                let (x, y) = (at(0, aim.x, over.x), at(1, aim.y, over.y));
                let [wide, high, long] = part.model.size();
                let inside = (0..wide).contains(&x) && (0..high).contains(&y);
                if inside && (0..long).any(|z| part.model.at([x, y, z]).is_some()) {
                    wrong
                        .lock()
                        .unwrap()
                        .insert(format!("{}: {} is in the way", gun.folder, part.name));
                }
            }
        });
        let wrong = wrong.into_inner().unwrap();
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// Every gun with both magnifiers behind every sight that they go with, and with a second sight.
    pub fn magnified() -> Vec<kit::Gun> {
        let mut guns = Vec::new();
        for kind in placeholders::weapons() {
            let folder = placeholders::looks(kind).model.unwrap();
            let places = Weapon::load(folder).unwrap().places;
            if !places.contains_key(MAGNIFIER) {
                continue;
            }
            let on = |place: &str| {
                let first = places.get(place).and_then(|ids| ids.first())?;
                placeholders::folder(&pack::Item::folder(first).unwrap())
            };
            for by in ["items/eyeotek_g30", "items/apollo_micro_d3x"] {
                for sight in [
                    "items/eyeotek_holo",
                    "items/maelstrom_sparq",
                    "items/maelstrom_hughie",
                ] {
                    let mut gun = with_rails(folder);
                    gun = gun.with("sight", sight);
                    gun = gun.with(MAGNIFIER, by).with(CANTED, "items/side_eye");
                    for place in ["left", "right"] {
                        if let Some(part) = on(place) {
                            gun = gun.with(place, part);
                        }
                    }
                    without_sides_if_there_are_none(&mut gun);
                    guns.push(gun);
                }
            }
        }
        assert_eq!(guns.len(), 21 * 6);
        guns
    }

    /// Behind the sight, aside and on the way it goes through nothing, nothing is in the ring of the sight, and aside it is below what one looks along.
    #[test]
    fn a_magnifier_has_room_behind_the_sight_and_aside() {
        let wrong = Mutex::new(BTreeSet::new());
        each_of(&all_put_together(magnified()), |gun| {
            let shape = Shape::of_gun(&gun).unwrap();
            let by = gun.fitted[MAGNIFIER];
            let (own, others): (Vec<_>, Vec<_>) =
                shape.pieces.iter().partition(|p| p.name.starts_with(by));
            assert_eq!(own.len(), 2, "{gun:?}");
            let (aim, end) = (shape.point("aim").unwrap(), shape.point("aim_magnifier"));
            let off = minus(aim, end.unwrap());
            assert!(off[0].abs() < 1.0 && off[1].abs() < 1.1, "{gun:?}: {off:?}");
            let hinge = shape.hinge().unwrap();
            // What is ahead may be in the glass, but not where one aims.
            for piece in others
                .iter()
                // It is called like the place if it is instead of what the gun comes with.
                .filter(|piece| ![gun.fitted["sight"], "sight"].contains(&piece.name.as_str()))
            {
                let [x, y] = [0, 1].map(|i| (aim[i] - piece.at[i] as f32).floor() as i32);
                let long = piece.model.size()[2];
                // The eye is a finger's breadth behind the glass, and a stock further back is under the cheek.
                let ends = own.iter().map(|piece| piece.at[2] + piece.model.size()[2]);
                let eye = ends.max().unwrap() + 8;
                let is_behind = |z: i32| piece.at[2] + z > eye;
                let mut near = (-3..=3).flat_map(|a| (-3..=3).map(move |b| (a, b)));
                if near.any(|(a, b)| {
                    let mut all = (0..long).filter(|z| !is_behind(*z));
                    all.any(|z| piece.model.at([x + a, y + b, z]).is_some())
                }) {
                    let what = format!("{gun:?}: {} is in the ring", piece.name);
                    wrong.lock().unwrap().insert(what);
                }
            }
            for piece in own {
                let [wide, high, long] = piece.model.size();
                let cells = (0..wide)
                    .flat_map(|x| (0..high).flat_map(move |y| (0..long).map(move |z| [x, y, z])));
                let cells = cells.filter(|cell| piece.model.at(*cell).is_some());
                let middle = |cell: [i32; 3]| {
                    let [x, y, z] = std::array::from_fn(|i| (cell[i] + piece.at[i]) as f32 + 0.5);
                    Vec3::new(x, y, z)
                };
                let cells: Vec<_> = cells.map(middle).collect();
                // However it is turned, nothing of it is further from the hinge than that.
                let far = cells.iter().map(|cell| (*cell - hinge).length());
                let far = far.fold(0.0, f32::max) + 2.0;
                let may_meet = |other: &&&Piece| {
                    let hinge = [hinge.x, hinge.y, hinge.z];
                    (0..3).all(|i| {
                        let end = other.at[i] + other.model.size()[i];
                        other.at[i] as f32 <= hinge[i] + far && end as f32 >= hinge[i] - far
                    })
                };
                let near: Vec<_> = others.iter().filter(may_meet).collect();
                for aside in (0..=20).map(|part| part as f32 / 20.0) {
                    if aside > 0.0 && !Shape::swings(&piece.name) {
                        continue;
                    }
                    let turn = super::super::swung(aside).turn;
                    for cell in &cells {
                        let at = turn.turn(*cell - hinge) + hinge;
                        if aside == 1.0 && at.y > aim[1] {
                            wrong
                                .lock()
                                .unwrap()
                                .insert(format!("{gun:?}: in the view"));
                        }
                        let at = [at.x, at.y, at.z].map(|n| n.floor() as i32);
                        for other in &near {
                            let inside = std::array::from_fn(|i| at[i] - other.at[i]);
                            let size = other.model.size();
                            if (0..3).all(|i| (0..size[i]).contains(&inside[i]))
                                && other.model.at(inside).is_some()
                            {
                                let what = format!("{} {by} {aside}: {}", gun.folder, other.name);
                                wrong.lock().unwrap().insert(what);
                            }
                        }
                    }
                }
            }
        });
        let wrong = wrong.into_inner().unwrap();
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}
