//! What somebody looks like with all that they have on.

use anyhow::Result;

use super::kit::Gun;
use super::looks::{Kind, Looks};
use super::models::{Placed, Shape};
use crate::utils::rotation::Rotation;

/// The poses of the player's model: with a gun in the hands, and without.
pub const HOLD: &str = "hold";
pub const STAND: &str = "stand";
/// How far goggles are turned up that nobody looks through, in degrees.
const GOGGLES_UP: f32 = 105.0;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Outfit {
    pub looks: Looks,
    /// The folder in the core pack of what is on the head.
    pub helmet: Option<&'static str>,
    /// That of what is on its place before the eyes.
    pub goggles: Option<&'static str>,
    /// And before the face.
    pub mask: Option<&'static str>,
    /// Those of what else is worn over the clothes.
    pub gear: Vec<&'static str>,
    /// That of what is worn on the hands.
    pub gloves: Option<&'static str>,
    pub gun: Option<Gun>,
}

impl Outfit {
    /// The same without anything that protects, carries or shoots.
    pub fn without_gear(&self) -> Self {
        Self {
            looks: self.looks,
            ..Self::default()
        }
    }

    /// The same with nothing that hides the face and the hair.
    pub fn bare_headed(self) -> Self {
        Self {
            helmet: None,
            goggles: None,
            mask: None,
            ..self
        }
    }

    /// The player's body with all of it: the pieces of what is not there have no voxels. The
    /// hands are left as the model has them, for whoever draws better ones in their place.
    pub fn shape(&self) -> Result<Shape> {
        let mut shape = Shape::load("player")?;
        let hair = self.looks.get(Kind::Hair);
        // The mask of a face can have hair of its own, which is there instead.
        let mask = self.mask.map(name);
        let its_hair = mask.map(|mask| format!("{mask}_hair"));
        let its_hair = its_hair.filter(|own| shape.pieces.iter().any(|piece| piece.name == *own));
        shape.keep(|piece| {
            if Kind::is_hair(piece) {
                if let Some(own) = &its_hair {
                    return piece == own;
                }
                return hair.is_some_and(|look| look.shows.contains(piece));
            }
            let on_head = [&self.helmet, &self.goggles, &self.mask];
            let mut gear = self.gear.iter().chain(on_head.into_iter().flatten());
            // The straps of a bag that can lean are a piece of their own.
            // So is each sleeve, and each half of a skirt.
            let ends = ["_straps", "_left", "_right"];
            let whole = ends.iter().find_map(|end| piece.strip_suffix(end));
            let whole = whole.unwrap_or(piece);
            is_body(piece) || gear.any(|gear| name(gear) == whole)
        });
        for piece in &mut shape.pieces {
            let colours = self.looks.colours_of(&piece.name);
            piece.model = piece.model.recoloured(&colours);
        }
        // Hair and the top of a mask are below a helmet, not in it.
        if let Some(helmet) = self.helmet {
            shape.cut_out(name(helmet), |piece| {
                Kind::is_hair(piece) || mask == Some(piece)
            });
        }
        // Its left hand has a place for either pose.
        shape.forget_point(if self.gun.is_some() {
            "loose"
        } else {
            "support"
        });
        Ok(shape)
    }

    /// Turn what is before the eyes up or down, however the body is moved. In the model it is down.
    pub fn turn_goggles(&self, shape: &Shape, moved: &mut [Placed], is_down: bool) {
        let Some(goggles) = self.goggles.filter(|_| !is_down) else {
            return;
        };
        for (piece, moved) in shape.pieces.iter().zip(moved) {
            if piece.name == name(goggles) {
                moved.turn = Rotation::about(0, GOGGLES_UP);
            }
        }
    }

    /// How it stands.
    pub fn clip(&self) -> &'static str {
        let shoots = |gun: &Gun| !gun.is_swung().unwrap_or(false);
        if self.gun.as_ref().is_some_and(shoots) {
            HOLD
        } else {
            STAND
        }
    }
}

/// The piece of the model that stands for something worn, by its folder.
fn name(folder: &str) -> &str {
    folder.rsplit('/').next().unwrap_or(folder)
}

/// Whether a piece glows a little, as the eyepieces of goggles do. That gives away who has them.
pub fn glows(piece: &str) -> bool {
    piece.starts_with("hoot_")
}

/// Whether a piece is always there.
fn is_body(piece: &str) -> bool {
    let limbs = ["arm", "forearm", "hand", "leg", "shin"];
    let limb = piece.rsplit_once('_').map(|(limb, _)| limb);
    matches!(piece, "torso" | "hips" | "head") || limb.is_some_and(|limb| limbs.contains(&limb))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::{looks, placeholders};
    use crate::render::voxel::Shade;

    fn seen(outfit: &Outfit) -> Vec<String> {
        let shape = outfit.shape().unwrap();
        let there = shape.pieces.iter().filter(|p| p.model.size() != [0; 3]);
        there.map(|piece| piece.name.clone()).collect()
    }

    fn shades(shape: &Shape, name: &str) -> Vec<Shade> {
        let piece = shape.pieces.iter().find(|piece| piece.name == name);
        piece.unwrap().model.shades().into_iter().collect()
    }

    const HELMETS: [&str; 8] = [
        "items/helmet",
        "items/hard_hat",
        "items/combat_helmet",
        "items/heavy_helmet",
        "items/bump_helmet",
        "items/solenya_helmet",
        "items/rifle_helmet",
        "items/assault_helmet",
    ];

    #[test]
    fn only_what_is_worn_is_seen() {
        let bare = seen(&Outfit::default());
        assert!(
            bare.iter()
                .all(|piece| is_body(piece) || Kind::is_hair(piece))
        );
        assert_eq!(bare.iter().filter(|piece| Kind::is_hair(piece)).count(), 1);
        let outfit = Outfit {
            helmet: Some("items/helmet"),
            gear: vec!["items/vest", "items/something_new"],
            ..Outfit::default()
        };
        let dressed = seen(&outfit);
        assert_eq!(dressed.len(), bare.len() + 2);
        assert_eq!(seen(&outfit.without_gear()), bare);
        let bare_headed = seen(&outfit.bare_headed());
        assert_eq!(bare_headed.len(), bare.len() + 1);
        assert!(bare_headed.iter().any(|piece| piece == "vest"));
    }

    /// Whatever goes on a vest to cover arms and legs is a part for each side.
    #[test]
    fn sleeves_and_skirts_are_seen_on_both_sides() {
        for part in ["soft_sleeves", "heavy_sleeves", "soft_skirt", "heavy_skirt"] {
            let folder = placeholders::looks(&format!("placeholder:{part}")).model;
            let outfit = Outfit {
                gear: vec!["items/solenya_vest", folder.unwrap()],
                ..Outfit::default()
            };
            let seen = seen(&outfit);
            assert!(seen.iter().any(|piece| piece == "solenya_vest"));
            for side in ["left", "right"] {
                let whole = format!("{part}_{side}");
                assert!(seen.contains(&whole), "{whole} in {seen:?}");
            }
            let others = seen
                .iter()
                .filter(|piece| piece.contains("sleeves") || piece.contains("skirt"));
            assert!(
                others.clone().all(|piece| piece.starts_with(part)),
                "{seen:?}"
            );
        }
    }

    #[test]
    fn no_hair_comes_through_a_helmet() {
        for helmet in HELMETS {
            for number in 0..looks::all(Kind::Hair).len() {
                let outfit = Outfit {
                    looks: Looks::default().with(Kind::Hair, number),
                    helmet: Some(helmet),
                    ..Outfit::default()
                };
                let shape = outfit.shape().unwrap();
                let find = |name: &str| shape.pieces.iter().find(|p| p.name == name);
                let over = find(name(helmet)).unwrap();
                let hair = shape.pieces.iter().filter(|p| Kind::is_hair(&p.name));
                for hair in hair {
                    let [wide, high, long] = hair.model.size();
                    let cells = (0..wide).flat_map(|x| (0..high).map(move |y| (x, y)));
                    let cells = cells.flat_map(|(x, y)| (0..long).map(move |z| [x, y, z]));
                    for cell in cells.filter(|cell| hair.model.at(*cell).is_some()) {
                        let there = std::array::from_fn(|i| cell[i] + hair.at[i] - over.at[i]);
                        assert_eq!(over.model.at(there), None, "{helmet} {cell:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn a_face_with_hair_of_its_own_hides_that_of_its_wearer() {
        for number in 0..looks::all(Kind::Hair).len() {
            let mut outfit = Outfit {
                looks: Looks::default().with(Kind::Hair, number),
                mask: Some("items/drawn_face"),
                ..Outfit::default()
            };
            let hair = |outfit: &Outfit| {
                let pieces = seen(outfit).into_iter();
                pieces
                    .filter(|piece| Kind::is_hair(piece))
                    .collect::<Vec<_>>()
            };
            assert_eq!(hair(&outfit), ["drawn_face_hair"]);
            outfit.mask = Some("items/skull_mask");
            assert!(!hair(&outfit).contains(&"drawn_face_hair".into()));
        }
    }

    /// Any shirt goes with any pants: neither has a voxel in the colours of the other.
    #[test]
    fn a_shirt_and_pants_are_apart() {
        let (shirts, pants) = (looks::all(Kind::Shirt), looks::all(Kind::Pants));
        let first = Outfit::default().shape().unwrap();
        for number in 1..shirts.len().max(pants.len()) {
            let dressed = |kind| {
                let looks = Looks::default().with(kind, number);
                let outfit = Outfit {
                    looks,
                    ..Outfit::default()
                };
                outfit.shape().unwrap()
            };
            let (shirt, pants) = (dressed(Kind::Shirt), dressed(Kind::Pants));
            for piece in ["hips", "leg_left", "shin_right"] {
                assert_eq!(shades(&shirt, piece), shades(&first, piece));
            }
            for piece in ["torso", "arm_left", "forearm_right"] {
                assert_eq!(shades(&pants, piece), shades(&first, piece));
            }
        }
    }

    #[test]
    fn every_bag_is_seen_on_the_back_and_no_other_with_it() {
        let bags = [
            "sling_bag",
            "day_pack",
            "backpack",
            "hiking_pack",
            "rucksack",
            "expedition_pack",
        ];
        let all = placeholders::bags();
        assert_eq!(all.len(), bags.len());
        for bag in all {
            let outfit = Outfit {
                gear: vec![bag],
                ..Outfit::default()
            };
            let there = seen(&outfit);
            let of = |other: &str| there.iter().any(|piece| piece == name(other));
            assert!(of(bag), "{bag}");
            for other in bags {
                assert_eq!(of(other), other == name(bag), "{other} with {bag}");
            }
        }
    }

    #[test]
    fn goggles_are_only_on_whoever_has_them_and_turn_by_themselves() {
        let outfit = Outfit {
            helmet: Some("items/combat_helmet"),
            goggles: Some("items/hoot_31"),
            ..Outfit::default()
        };
        let there = seen(&outfit);
        assert!(there.iter().any(|piece| piece == "hoot_31"));
        assert!(there.iter().all(|piece| piece != "hoot_15"));
        assert!(!seen(&outfit.clone().bare_headed()).contains(&"hoot_31".into()));
        let shape = outfit.shape().unwrap();
        let turned = |is_down| {
            let mut moved = vec![Placed::AT_REST; shape.pieces.len()];
            outfit.turn_goggles(&shape, &mut moved, is_down);
            let turned = moved.iter().filter(|one| **one != Placed::AT_REST);
            turned.count()
        };
        assert_eq!((turned(true), turned(false)), (0, 1));
    }

    #[test]
    fn hands_are_where_the_pose_wants_them() {
        let mut outfit = Outfit::default();
        let shape = outfit.shape().unwrap();
        assert!(shape.clip(outfit.clip()).is_ok());
        assert!(shape.point("loose").is_some() && shape.point("support").is_none());
        outfit.gun = Some(Gun::new("weapons/smg9"));
        let shape = outfit.shape().unwrap();
        assert!(shape.clip(outfit.clip()).is_ok());
        assert!(shape.point("loose").is_none() && shape.point("support").is_some());
        assert!(shape.point("feet").is_some() && shape.point("hand").is_some());
    }
}
