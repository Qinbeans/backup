//! Where everything about a gun goes, worked out from the named points of its models.

use anyhow::{Context, Result};
use backup_sim::player::Magazine;
use backup_sim::utils::vec3::Vec3;

use super::motion::{self, Belongs};
use crate::content::kit;
use crate::content::models::{Piece, Shape};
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
    /// The same end of each of the others that go in, by how many rounds they hold.
    pub others: Vec<(u8, Vec3)>,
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
            others: ends.collect(),
            slide,
            bolt,
            gate,
            parts,
            shape,
        })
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

    /// A named point, in metres from the grip.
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
        let elite = ["giselle", "hyna", "mk4", "mk7", "saba"];
        let elite = elite.map(|gun| format!("elite_raider_{gun}"));
        let raiders = ["raider_a", "raider_b", "raider_f", "hunter_b"].map(str::to_owned);
        for npc in raiders.into_iter().chain(elite) {
            let npc = Npc::load(&npc).unwrap();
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
