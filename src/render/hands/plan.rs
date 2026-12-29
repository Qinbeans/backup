//! Where everything about a gun goes, worked out from the named points of its models.

use anyhow::{Context, Result};
use backup_sim::player::Magazine;
use backup_sim::utils::vec3::Vec3;

use super::motion::{self, Belongs};
use crate::content::kit;
use crate::content::models::{self, Piece, Shape};
use crate::content::pack::{self, Dot, Jump, Shines, Weapon};
use crate::render::voxel::Model;
pub use crate::render::voxel::VOXEL;

pub struct Planned {
    pub name: String,
    pub model: Model,
    /// Which of its voxels is at the gun's grip.
    pub origin: [f32; 3],
    /// The piece of the gun that it is.
    pub piece: usize,
    pub belongs: Belongs,
    /// The kinds of magazine that it is drawn for, by their numbers, where they look different.
    pub of: Option<Of>,
}

/// A gun has the magazine it comes with as a piece. Longer and shorter ones take its place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Of {
    /// All but these.
    AllBut(Vec<u8>),
    Only(u8),
}

impl Planned {
    pub fn is_seen(&self, magazine: Option<Magazine>) -> bool {
        is_seen(self.belongs, self.of.as_ref(), magazine)
    }
}

/// Whether something can be seen while this magazine is in the gun.
pub fn is_seen(belongs: Belongs, of: Option<&Of>, magazine: Option<Magazine>) -> bool {
    let is_its = |magazine: Magazine| match of {
        None => true,
        Some(Of::AllBut(others)) => !others.contains(&magazine.kind),
        Some(Of::Only(kind)) => *kind == magazine.kind,
    };
    belongs.is_seen(magazine) && (belongs == Belongs::ToGun || magazine.is_some_and(is_its))
}

/// A magazine that fits a gun and is another one's piece: its number, and what it looks like
/// where the gun's own would be.
fn other_magazines(folder: &str, weapon: &Weapon, shape: &Shape) -> Result<Vec<(u8, Shape)>> {
    const PLACE: &str = "magazine";
    let mut all = Vec::new();
    for id in &weapon.magazines {
        let magazine = pack::Magazine::load(id)?;
        let look = format!("magazines/{}", magazine.id);
        let is_own = folder.strip_prefix("weapons/") == Some(pack::name(&magazine.part_of)?);
        if is_own && !models::has_rig(&look)? {
            continue;
        }
        let mut other = Shape::load(&look)?;
        let (Some(to), Some(from)) = (shape.point(PLACE), other.point(PLACE)) else {
            continue;
        };
        for piece in &mut other.pieces {
            piece.at = std::array::from_fn(|i| piece.at[i] + (to[i] - from[i]).round() as i32);
        }
        all.push((pack::number("magazines", id)?, other));
    }
    Ok(all)
}

/// Where a hand takes a bolt that it works after each shot.
const BOLT_KNOB: &str = "bolt_knob";
/// Voxels from the glass of a sight to where a hand sets it.
const KNOB: f32 = 9.0;

pub struct Plan {
    pub shape: Shape,
    pub parts: Vec<Planned>,
    /// If it is aimed with a light in a glass.
    pub dot: Option<Dot>,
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
    /// Its own middle, from the grip.
    pub middle: Vec3,
    /// What the other hand takes to load it, each with its piece and in metres from the grip:
    /// the magazine by its lower end, and what closes the gun from above.
    pub magazine: Option<(usize, Vec3)>,
    /// The lower ends of those that look different, by their kinds.
    pub magazines: Vec<(u8, Vec3)>,
    pub slide: Option<(usize, Vec3)>,
    /// The bolt that is worked by hand after each shot, and its knob.
    pub bolt: Option<(usize, Vec3)>,
    /// Where shells go in, from below.
    pub gate: Option<Vec3>,
    /// Where its sight is set, with its piece.
    pub knob: Option<(usize, Vec3)>,
    /// The stock and its middle, where a hand takes it to fold it.
    pub stock: Option<(usize, Vec3)>,
}

impl Plan {
    pub fn new(gun: &kit::Gun) -> Result<Self> {
        let folder = gun.folder;
        let weapon = Weapon::load(folder)?;
        let handling = weapon.handling;
        let [right, up, back] = handling.held;
        // The stock moves, so it is built as it comes.
        let shape = Shape::of_gun(&gun.at_rest())?;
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

        let others = other_magazines(folder, &weapon, &shape)?;
        let kinds: Vec<_> = others.iter().map(|(kind, _)| *kind).collect();
        let mut parts = Vec::new();
        for (number, piece) in shape.pieces.iter().enumerate() {
            let model = &piece.model;
            let is_magazine = Belongs::of(piece) != Belongs::ToGun;
            parts.push(Planned {
                of: (is_magazine && !kinds.is_empty()).then(|| Of::AllBut(kinds.clone())),
                name: piece.name.clone(),
                // One cannot see through voxels.
                model: super::dot::without_glass(model),
                origin: minus(grip, piece.at.map(|n| n as f32)),
                piece: number,
                belongs: Belongs::of(piece),
            });
        }
        for (kind, other) in &others {
            for piece in &other.pieces {
                let same = shape.pieces.iter().position(|own| own.name == piece.name);
                parts.push(Planned {
                    name: format!("{} {kind}", piece.name),
                    model: piece.model.clone(),
                    origin: minus(grip, piece.at.map(|n| n as f32)),
                    // It moves as the gun's own does.
                    piece: same.context("the gun has no such piece")?,
                    belongs: Belongs::of(piece),
                    of: Some(Of::Only(*kind)),
                });
            }
        }
        let middle = shape.size.map(|n| n as f32 / 2.0);
        let hold = |name: &str, spot: &dyn Fn(&Piece) -> [f32; 3]| {
            let piece = shape.pieces.iter().position(|piece| piece.name == name)?;
            let of = &shape.pieces[piece];
            let is_there = of.model.size() != [0; 3];
            is_there.then(|| (piece, metres(minus(spot(of), grip))))
        };
        let magazine = hold("magazine", &lower_end);
        let under = |(kind, other): &(u8, Shape)| {
            let piece = other.pieces.iter().find(|piece| piece.name == "magazine")?;
            Some((*kind, metres(minus(lower_end(piece), grip))))
        };
        let magazines = others.iter().filter_map(under).collect();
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
        let gate = gate.map(|y| metres(minus([grip[0], y, port], grip)));
        let dot = items.values().find_map(|item| item.dot.as_ref());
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
            dot: items.values().find_map(|item| item.dot.clone()),
            shines: shines.collect(),
            flash: changes.flash,
            throws_shells: weapon.throws_shells(),
            jump: weapon.jump(),
            eye: handling.eye,
            raise: handling.raise_ms as f32 * changes.raise_ms / 1000.0,
            at_hip: Vec3::new(right, up, back),
            at_eye: metres(minus(grip, aim)) - Vec3::new(0.0, 0.0, handling.eye),
            middle: metres(minus(middle, grip)),
            magazine,
            magazines,
            slide,
            bolt,
            gate,
            parts,
            shape,
        })
    }

    /// The magazine by its lower end, with this one in the gun or on its way.
    pub fn magazine_of(&self, seen: Option<Magazine>) -> Option<(usize, Vec3)> {
        let (piece, own) = self.magazine?;
        let is_it = |(kind, _): &&(u8, Vec3)| seen.is_some_and(|seen| seen.kind == *kind);
        let other = self.magazines.iter().find(is_it);
        Some((piece, other.map_or(own, |(_, under)| *under)))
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

    /// A named point, in metres from the grip.
    pub fn point(&self, name: &str) -> Option<Vec3> {
        let grip = self.shape.point("grip").unwrap_or_default();
        Some(metres(minus(self.shape.point(name)?, grip)))
    }
}

/// The middle of the lowest layers of a piece, in the whole gun. A magazine leans.
fn lower_end(piece: &Piece) -> [f32; 3] {
    const LAYERS: i32 = 3;
    let mut ends = [[i32::MAX; 3], [i32::MIN; 3]];
    let [wide, _, long] = piece.model.size();
    let cells = (0..LAYERS).flat_map(|y| (0..wide).map(move |x| (x, y)));
    let cells = cells.flat_map(|(x, y)| (0..long).map(move |z| [x, y, z]));
    for cell in cells.filter(|cell| piece.model.at(*cell).is_some()) {
        for (i, n) in cell.into_iter().enumerate() {
            ends[0][i] = ends[0][i].min(n);
            ends[1][i] = ends[1][i].max(n + 1);
        }
    }
    let middle = |i: usize| (ends[0][i] + ends[1][i]) as f32 / 2.0;
    let [x, y, z] = piece.at.map(|n| n as f32);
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
    use backup_sim::stash::Mount;

    use crate::content::pack::Npc;
    use crate::content::placeholders;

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
        let (mut guns, mut tried) = (Vec::new(), std::collections::BTreeSet::new());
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
        for npc in ["raider_a", "raider_b"] {
            let npc = Npc::load(npc).unwrap();
            guns.push(npc.gun().unwrap().expect("a gun"));
        }
        guns.extend(loaded_with_parts());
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
        let mut below = vec![gun.clone()];
        for kinds in needs.flat_map(|terms| &terms.needs) {
            let with = |gun: &kit::Gun| {
                let is_there = gun.fitted.values().any(|on| {
                    let looks = kinds.iter().map(|kind| placeholders::looks(kind).model);
                    looks.flatten().any(|model| model == *on)
                });
                if is_there {
                    return vec![gun.clone()];
                }
                let on = kinds.iter().flat_map(|kind| {
                    let place = mounts.iter().find(|mount| mount.takes(kind)).unwrap();
                    ways(gun, &place.name, kind, mounts)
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
        const AT_ONCE: usize = 4;
        let guns = guns();
        std::thread::scope(|scope| {
            for part in 0..AT_ONCE {
                let own = guns.iter().skip(part).step_by(AT_ONCE).cloned();
                scope.spawn(|| own.for_each(&check));
            }
        });
    }

    #[test]
    fn everything_that_fits_is_on_the_gun() {
        each_gun(|gun| {
            let plan = Plan::new(&gun).unwrap();
            for (place, item) in &gun.fitted {
                let own = Shape::load(item).unwrap().pieces[0].model.size();
                // Its first piece: a front sight stands somewhere else.
                // It is called as what it replaces, or else as itself.
                let mut parts = plan.parts.iter();
                let part = parts.find(|part| part.name == *item || part.name == *place);
                let part = part.unwrap_or_else(|| panic!("{item} is not on {gun:?}"));
                assert_eq!(part.model.size(), own, "{gun:?}");
                let right = (own[0] as f32 - part.origin[0]) * VOXEL;
                assert!(place != "side" || right < 0.0, "it is on the left: {right}");
            }
        });
    }

    /// A longer or shorter one takes the place of the gun's own, and one of them is seen.
    #[test]
    fn a_gun_shows_the_magazine_that_is_in_it() {
        for (folder, sizes) in [("weapons/shaft", 3), ("weapons/threadcutter", 3)] {
            let plan = Plan::new(&kit::Gun::new(folder)).unwrap();
            let mut lows = Vec::new();
            for id in Weapon::load(folder).unwrap().magazines {
                let magazine = pack::Magazine::load(&id).unwrap();
                let magazine = Some(magazine.rules("core:9x39").unwrap());
                let seen = plan
                    .parts
                    .iter()
                    .filter(|part| part.belongs == Belongs::ToMagazine && part.is_seen(magazine));
                assert_eq!(seen.count(), 1, "{id} in {folder}");
                lows.push(plan.magazine_of(magazine).unwrap().1.y);
            }
            lows.sort_by(f32::total_cmp);
            lows.dedup();
            assert_eq!(lows.len(), sizes, "{lows:?}");
            let none = |part: &&Planned| part.belongs != Belongs::ToGun && part.is_seen(None);
            assert!(plan.parts.iter().find(none).is_none());
        }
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
        each_gun(|gun| {
            let plan = Plan::new(&gun).unwrap();
            if plan.dot.as_ref().is_some_and(Dot::is_scope) {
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
            let front = front.min_by(f32::total_cmp).expect("a front sight");
            assert!(front < -plan.eye - 0.1, "{gun:?}: {front}");
        });
    }
}
