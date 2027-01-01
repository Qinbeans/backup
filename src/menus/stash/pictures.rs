use std::collections::{BTreeMap, HashMap};

use anyhow::Result;
use backup_sim::stash::{Id, Packed, Place, Size, Slot};
use beam::{Camera3D, Manager, Mesh3D, Scene, Vector3};

use super::flat;
use super::layout::{self, Area, TILE};
use crate::config::constants::PICTURE_HEIGHT;
use crate::content::kit::Gun;
use crate::content::models::{self, Whose};
use crate::content::placeholders::{self, Loads};
use crate::render::shaders::{PictureLook, PictureShader};
use crate::render::voxel::{Fit, MeshArrays, Model, boxes};
use crate::stage::Stage;
use crate::storage::keeping::ROOM;
use crate::storage::stash::Locker;

const FIELD_OF_VIEW: f32 = 50.0;
/// They hang this far from the eye, in metres.
const AWAY: f32 = 1.0;
/// Voxels along the longest side. More than there are pixels would only flicker.
const FINE: i32 = 64;
/// Between a picture and the edge of its tiles, in pixels.
const EDGE: f32 = 2.0;
/// The same of a magazine, as every pixel helps to tell its outline.
const NARROW: f32 = 1.0;
const LOOK: PictureLook = PictureLook {
    noise: 0.0,
    green: 0.12,
    lean: 0.0,
};

/// Pictures that can be added later, as nodes cannot, where no more than a body's things come: one for
/// everything that a player can have with them and find before them, if each takes a single tile.
pub const SPARE: usize = layout::tiles(layout::LARGEST_PACK)
    + layout::tiles(layout::LARGEST_POCKETS)
    + layout::tiles(layout::LARGEST_BOX)
    + layout::tiles(ROOM)
    + Slot::ALL.len();
/// So many more of what may be held, as that can also be a part from a gun, and guns have many.
pub const MORE_HELD: usize = 200;

/// Whether something is on another thing, and is seen in the picture of that.
pub fn is_fitted(place: Place) -> bool {
    matches!(place, Place::Fitted { .. })
}

/// A node that shows a thing, or nothing yet. Its mesh is kept under `key`.
struct Picture {
    node: Mesh3D,
    key: String,
}

/// What a picture of a thing is made from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Shown {
    /// With what is on it, and the folder of the magazine in it, if there is any.
    Model(Gun, Option<&'static str>),
    /// Of a magazine or of loose rounds, by their folder, and the round that is seen in it.
    Still(String, Option<String>),
}

impl Shown {
    /// Of a thing in the stash, if it has been modelled.
    pub fn of(id: Id, locker: &Locker) -> Option<Self> {
        let item = &locker.stash.get(id)?.item;
        // Of the rounds in it one sees the one that comes next.
        let top = item.layers.last().map(|(kind, _)| kind.as_str());
        Self::stills(&item.kind, top, item.count).or_else(|| {
            let (stash, catalogue) = (&locker.stash, &locker.catalogue);
            let inside = stash.magazine_in(id, catalogue);
            let inside = inside.and_then(|(_, item)| placeholders::looks(&item.kind).model);
            Some(Self::Model(locker.gun(id)?, inside))
        })
    }

    /// Of one as it is bought.
    pub fn new_of(kind: &str) -> Option<Self> {
        // All that matters of the rounds in a new one is that there are some.
        Self::stills(kind, None, 1).or_else(|| {
            let folder = placeholders::looks(kind).model?;
            let with = placeholders::comes_with(kind).unwrap_or_default();
            let is_gun = placeholders::is_gun(kind);
            let fitted = with
                .into_iter()
                .filter(|(place, _)| place != placeholders::MAGAZINE && is_gun)
                .filter_map(|(place, part)| Some((place, placeholders::looks(part).model?)));
            let gun = Gun {
                folder,
                fitted: fitted.collect(),
                slots: BTreeMap::new(),
                flipped: false,
            };
            let magazine = placeholders::usual_magazine(kind);
            let magazine = magazine.and_then(|kind| placeholders::looks(kind).model);
            Some(Self::Model(gun, magazine))
        })
    }

    /// Whether there is one of this kind of thing.
    pub fn is_there(kind: &str) -> bool {
        placeholders::loads(kind).is_some() || placeholders::looks(kind).model.is_some()
    }

    /// Of magazines and loose rounds, which have still pictures.
    fn stills(kind: &str, top: Option<&str>, count: u16) -> Option<Self> {
        let folder = |kind: &str, id: &str| Some(format!("{kind}/{}", id.strip_prefix("core:")?));
        match placeholders::loads(kind)? {
            Loads::Magazine(magazine, round) => {
                let round = match top.and_then(placeholders::loads) {
                    Some(Loads::Rounds(top)) => top,
                    _ => round,
                };
                let round = folder("ammo", round).filter(|_| count > 0);
                Some(Self::Still(folder("magazines", magazine)?, round))
            }
            Loads::Rounds(round) => Some(Self::Still(folder("ammo", round)?, None)),
        }
    }

    /// Between it and the edge of its tiles, in pixels.
    fn edge(&self) -> f32 {
        match self {
            Self::Still(folder, _) if folder.starts_with("magazines/") => NARROW,
            _ => EDGE,
        }
    }

    pub fn model(&self) -> Result<Model> {
        match self {
            Self::Model(gun, magazine) => models::with_fitted(gun, *magazine),
            Self::Still(folder, round) => models::still(folder, [round.as_deref(), None]),
        }
    }

    /// Which of its voxels belong to which of its places, if it is something with places.
    pub fn whose(&self) -> Result<Option<Whose>> {
        match self {
            Self::Model(gun, magazine) => models::whose(gun, *magazine).map(Some),
            Self::Still(..) => Ok(None),
        }
    }

    /// To look at from all around. Of loose rounds, that is one of them.
    pub fn solid(&self) -> Result<Model> {
        match self {
            Self::Model(..) => self.model(),
            Self::Still(folder, _) => models::solid(folder),
        }
    }
}

/// A layer of models over the tiles, seen from the side.
pub struct Pictures {
    camera: Camera3D,
    shader: PictureShader,
    /// Each with what it shows.
    shown: HashMap<Id, (Picture, Shown, Size)>,
    spare: Vec<Picture>,
    /// Whether it shows things that are at such a place.
    of: fn(Place) -> bool,
    /// The size of a pixel where they hang, in metres.
    pixel: f32,
}

impl Pictures {
    /// Of everything in the stash that has been modelled, and of so many `more` that may come
    /// later, as nodes cannot be added then. `name` is the layer's own.
    pub fn new(
        name: &str,
        scene: &Scene,
        stage: &Stage,
        locker: &Locker,
        more: usize,
        of: fn(Place) -> bool,
    ) -> Result<Self> {
        let ahead = Vector3::new(0.0, 0.0, -1.0);
        let camera = Camera3D::new(name, Vector3::default(), ahead);
        camera.set_fovy(FIELD_OF_VIEW);
        camera.set_clear_depth(true);
        let shader = PictureShader::new(LOOK, FIELD_OF_VIEW)?;
        // All of it at once.
        shader.draw_to(PICTURE_HEIGHT as f32);
        let half = (FIELD_OF_VIEW / 2.0).to_radians().tan() * AWAY;
        let pixel = half * 2.0 / PICTURE_HEIGHT as f32;

        let things = locker
            .stash
            .things()
            .filter(|(id, packed)| of(packed.place) && Shown::of(*id, locker).is_some());
        let mut spare = Vec::new();
        for i in 0..things.count() + more {
            let key = format!("{name} {i}, from the side");
            let nothing = boxes::closed(&[([0; 3], [1; 3], [0; 3])], 0.001).upload()?;
            let node = Mesh3D::new(&stage.manager, &key, &key, nothing, Vector3::default());
            node.set_shader(&shader.shader);
            node.set_active(false);
            camera.add(&node);
            spare.push(Picture { node, key });
        }
        scene.add(&camera);
        let mut pictures = Self {
            camera,
            shader,
            shown: HashMap::new(),
            spare,
            of,
            pixel,
        };
        pictures.refresh(locker, &stage.manager)?;
        Ok(pictures)
    }

    /// Between the left and the right of this area, only show what is in it.
    pub fn keep_in(&self, area: Area) {
        let (from, to) = ((area.x, area.y), (area.x + area.wide, area.y + area.high));
        self.shader.keep_in(from, to);
    }

    /// What there are pictures of. The parts on other things come last: if there are too few
    /// pictures, the things themselves have them.
    fn wanted(locker: &Locker, of: fn(Place) -> bool) -> Vec<(Id, &Packed)> {
        let things = locker.stash.things().filter(|(_, thing)| of(thing.place));
        let mut things: Vec<_> = things.collect();
        things.sort_by_key(|(_, thing)| is_fitted(thing.place));
        things
    }

    /// Make new pictures of what is new, or has something else on it than before.
    pub fn refresh(&mut self, locker: &Locker, manager: &Manager) -> Result<()> {
        let gone: Vec<Id> = self
            .shown
            .iter()
            .filter(|(id, (_, shown, _))| {
                let packed = locker.stash.get(**id);
                let is_shown = packed.is_some_and(|packed| (self.of)(packed.place));
                !is_shown || Shown::of(**id, locker).as_ref() != Some(shown)
            })
            .map(|(id, _)| *id)
            .collect();
        for (picture, ..) in gone.iter().filter_map(|id| self.shown.remove(id)) {
            picture.node.set_active(false);
            self.spare.push(picture);
        }
        // Things that look the same are worked out once.
        let mut made: Vec<(Shown, &str, MeshArrays)> = Vec::new();
        for (id, packed) in Self::wanted(locker, self.of) {
            if self.shown.contains_key(&id) {
                continue;
            }
            let Some(thing) = Shown::of(id, locker) else {
                continue;
            };
            // Without one it is shown by its name.
            let Some(picture) = self.spare.pop() else {
                break;
            };
            let kind = &*packed.item.kind;
            let size = locker.stash.size(id, &locker.catalogue);
            let size = size.unwrap_or(Size::new(1, 1));
            let same = |(other, of, _): &(Shown, &str, _)| *other == thing && *of == kind;
            let at = match made.iter().position(same) {
                Some(at) => at,
                None => {
                    let is_part = locker.catalogue.is_fitted(&packed.item);
                    let side = side(&thing, is_part, size, self.pixel)?;
                    made.push((thing.clone(), kind, side));
                    made.len() - 1
                }
            };
            let mesh = made[at].2.upload()?;
            picture.node.set_mesh(manager, &picture.key, mesh)?;
            self.shown.insert(id, (picture, thing, size));
        }
        Ok(())
    }

    pub fn clear(&self) {
        self.camera.set_active(false);
        for (picture, ..) in self.shown.values() {
            picture.node.set_active(false);
        }
    }

    /// Show a thing in the middle of an area, `scale` times as large as on its tiles, in a
    /// picture this wide, or as large as fits there. Returns whether there is a picture of it.
    pub fn show(&self, id: Id, area: Area, turned: bool, scale: f32, width: f32) -> bool {
        let Some((Picture { node, .. }, thing, size)) = self.shown.get(&id) else {
            return false;
        };
        let on = size.turned(turned);
        let edge = thing.edge();
        let fits = |room: f32, tiles: u8| room / (f32::from(tiles) * TILE - 2.0 * edge);
        // One that is made smaller keeps off the sides too, or it would seem cut off there.
        let mut wide = fits(area.wide, on.wide);
        if wide < 1.0 {
            wide = fits(area.wide - 2.0 * edge, on.wide);
        }
        let scale = scale.min(wide).min(fits(area.high, on.high));
        let x = area.x + area.wide / 2.0 - width / 2.0;
        let y = area.y + area.high / 2.0 - PICTURE_HEIGHT as f32 / 2.0;
        node.set_position(Vector3::new(x * self.pixel, -y * self.pixel, -AWAY));
        node.set_scale(Vector3::new(scale, scale, scale));
        node.set_euler(0.0, 0.0, if turned { 90.0 } else { 0.0 });
        node.set_active(true);
        self.camera.set_active(true);
        true
    }
}

/// A thing with what is on it, as large as fits on its tiles.
fn side(thing: &Shown, is_part: bool, size: Size, pixel: f32) -> Result<MeshArrays> {
    let edge = thing.edge();
    let half = |tiles: u8| (f32::from(tiles) * TILE / 2.0 - edge) * pixel;
    let room = [half(size.wide), half(size.high)];
    let mut model = thing.model()?;
    if is_part && matches!(thing, Shown::Model(..)) {
        model = flat::seen(model);
    }
    // So many voxels go on a pixel.
    let [_, high, long] = model.size().map(|n| n as f32 / 2.0);
    let voxel = (room[0] / long).min(room[1] / high);
    let model = flat::sturdy(model, (pixel / voxel).ceil() as i32);
    let side = model.arrays(room, Fit::Sideways, FINE);
    Ok(side.facing_sideways())
}

#[cfg(test)]
mod tests {
    use super::*;
    use backup_sim::stash::Worn;

    #[test]
    fn the_parts_on_a_gun_take_no_picture_from_the_things_on_the_tiles() {
        let locker = Locker::with_everything().unwrap();
        let all = Pictures::wanted(&locker, |_| true);
        let own = all.iter().filter(|(_, thing)| !is_fitted(thing.place));
        let own = own.count();
        assert!(own < all.len(), "there are guns with parts");
        let after = &all[own..];
        assert!(after.iter().all(|(_, thing)| is_fitted(thing.place)));
    }

    #[test]
    fn what_is_worn_is_seen_from_its_broad_side() {
        for what in [Worn::Helmet, Worn::Vest, Worn::Backpack] {
            let mut seen = 0;
            for kind in placeholders::worn_as(what) {
                let shown = Shown::new_of(kind).unwrap();
                let [front, _, side] = shown.model().unwrap().size();
                // A helmet is about as long as it is wide.
                assert!(side * 5 >= front * 4, "{kind}: {side} and not {front}");
                seen += 1;
            }
            assert!(seen > 2, "{what:?}");
        }
    }

    #[test]
    fn stills_are_as_large_as_their_tiles_and_an_empty_magazine_has_no_round_on_it() {
        let mut locker = Locker::with_everything().unwrap();
        let all = &locker.catalogue;
        let things: Vec<_> = locker.stash.things().map(|(id, _)| id).collect();
        for id in things {
            let item = locker.stash.get(id).unwrap().item.clone();
            if all.most(&item).is_none() {
                continue;
            }
            let shown = |locker: &Locker| Shown::of(id, locker).unwrap().model().unwrap();
            let full = shown(&locker);
            let edge = Shown::of(id, &locker).unwrap().edge();
            let size = placeholders::size(&item.kind);
            let pixels = |tiles: u8| (f32::from(tiles) * TILE - 2.0 * edge) as i32;
            let [_, high, wide] = full.size();
            assert_eq!(
                [wide, high],
                [size.wide, size.high].map(pixels),
                "{}",
                item.kind
            );
            if locker.stash.empty(id, u16::MAX, all).is_ok() {
                let empty = shown(&locker);
                assert_eq!(empty.size(), full.size(), "it does not jump");
                assert_ne!(empty, full);
            }
        }
    }
}
