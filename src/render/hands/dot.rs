//! The light in a red dot sight. It is not modelled, because it is no thing: it is very far away,
//! and only seen through the glass. It is finer than the small picture, so the screen draws it.

use backup_sim::utils::vec3::Vec3;

use super::carry::eased;
use super::plan::VOXEL;
use super::scope;
use crate::content::pack;
use crate::render::shaders::{Reticle, minute};
use crate::render::voxel::{Model, Shade};

/// What the glass is painted with in the model. One cannot see through voxels.
const GLASS: Shade = [200, 134, 58];
/// How far a gun is up when its light begins to be seen, and when it is all there. Before that,
/// hands and the gun could be in front of it.
const SEEN: (f32, f32) = (0.4, 0.8);
/// How far it is up when the eye begins to look into a scope.
const SCOPED_FROM: f32 = 0.6;

pub struct Dot {
    dot: pack::Dot,
    away: f32,
    /// Half of the glass, in metres.
    half: [f32; 2],
}

/// How much of the view is what is in a scope, or in a magnifier.
pub fn scoped(aimed: f32) -> f32 {
    eased((aimed - SCOPED_FROM) / (1.0 - SCOPED_FROM))
}

impl Dot {
    /// `away` is how far the glass is from the eye, in metres.
    pub fn new(dot: pack::Dot, away: f32) -> Self {
        let half = dot.glass.map(|size| size / 2.0 * VOXEL);
        Self { dot, away, half }
    }

    pub fn away(&self) -> f32 {
        self.away
    }

    /// How it is looked through when it is set in this way and the gun is so far up.
    pub fn through(&self, setting: u8, aimed: f32) -> Through {
        if !self.dot.is_scope() {
            return Through::default();
        }
        Through {
            scoped: scoped(aimed),
            zoom: self.dot.zoom(setting),
            thermal: self.dot.thermal,
            view: 1.0,
        }
    }

    /// `glass` is where it is, and `ahead` where the gun points, both seen from the eye. The
    /// light is there too, but only if one sees that through the glass.
    pub fn seen(&self, glass: Vec3, ahead: Vec3, eye: &Eye) -> Option<Reticle> {
        let strength = ((eye.aimed - SEEN.0) / (SEEN.1 - SEEN.0)).clamp(0.0, 1.0);
        let set = self.dot.set(eye.setting)?;
        if ahead.z > -0.5 || strength <= 0.0 {
            return None;
        }
        let light = self.dot.light;
        if self.dot.is_scope() || eye.through.scoped > 0.5 {
            // The gun is not seen any more then, so the light is where that points in the world.
            let zoom = 1.0 / (eye.field.to_radians() / 2.0).tan();
            // In a scope it looks the same at every zoom, so it only says the truth at the highest. A
            // magnifier enlarges it with all the rest.
            let most = self.dot.zoom.iter().copied().fold(1.0, f32::max);
            let zoomed = eye.through.zoomed();
            let (larger, enlarged) = match self.dot.is_scope() {
                true => (most / zoomed, 1.0),
                false => (1.0, zoomed),
            };
            return (eye.through.scoped > 0.5).then(|| Reticle {
                at: [ahead.x, ahead.y].map(|side| side / -ahead.z * zoom),
                glass: ([0.0; 2], [scope::RADIUS * eye.through.view; 2]),
                strength: eye.through.scoped,
                light,
                set,
                minute: minute(eye.field) * larger,
                enlarged,
            });
        }
        if eye.magnified > 0.0 {
            // What enlarges it is in front of it, or on its way there.
            return None;
        }
        let away = (-glass.z).max(0.05);
        let on_screen = |at: Vec3, away: f32| [at.x, at.y].map(|side| side / away * eye.near);
        let (at, middle) = (on_screen(ahead, -ahead.z), on_screen(glass, away));
        let half = self.half.map(|half| half / away * eye.near);
        let inside = (0..2).all(|i| (at[i] - middle[i]).abs() < half[i]);
        inside.then_some(Reticle {
            at,
            glass: (middle, half),
            strength,
            light,
            set,
            minute: minute(eye.field),
            enlarged: 1.0,
        })
    }
}

/// How the player looks at a sight.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Eye {
    /// How far the gun is up, from 0 to 1.
    pub aimed: f32,
    /// How far it is rolled over to its second sight, from 0 to 1.
    pub canted: f32,
    /// How far its magnifier is behind the sight, from 0, wholly aside, to 1.
    pub magnified: f32,
    /// How the sight is set.
    pub setting: u8,
    pub through: Through,
    /// The field of view of the world, in degrees, with everything counted in.
    pub field: f32,
    /// How many halves of the picture's height something at the gun is up that is as far up as
    /// away.
    pub near: f32,
}

/// Looking through a scope.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Through {
    /// How much of the view is what is in it, from 0 to 1.
    pub scoped: f32,
    /// How many times nearer everything in it seems.
    pub zoom: f32,
    /// It shows how warm everything is.
    pub thermal: bool,
    /// How wide the view in it is, as a part of the usual.
    pub view: f32,
}

impl Default for Through {
    fn default() -> Self {
        Self {
            scoped: 0.0,
            zoom: 1.0,
            thermal: false,
            view: 1.0,
        }
    }
}

impl Through {
    /// How many times nearer everything is now.
    pub fn zoomed(&self) -> f32 {
        1.0 + (self.zoom - 1.0) * self.scoped
    }

    /// Whether an eye is at it, and not at what is around it.
    pub fn hides(&self) -> bool {
        self.scoped > 0.5
    }
}

pub fn without_glass(model: &Model) -> Model {
    model.without(GLASS)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::pack::Item;

    const GLASS: Vec3 = Vec3::new(0.0, 0.0, -0.3);
    const AHEAD: Vec3 = Vec3::new(0.0, 0.0, -1.0);
    const EYE: Eye = Eye {
        aimed: 1.0,
        canted: 0.0,
        magnified: 0.0,
        setting: 0,
        through: Through {
            thermal: false,
            scoped: 0.0,
            zoom: 1.0,
            view: 1.0,
        },
        field: 45.0,
        near: 2.0,
    };

    fn dot(item: &str) -> Dot {
        let item = Item::load(&format!("items/{item}")).unwrap();
        Dot::new(item.dot.unwrap(), 0.3)
    }

    #[test]
    fn the_light_is_only_seen_through_the_glass() {
        let dot = dot("red_dot");
        let seen = dot.seen(GLASS, AHEAD, &EYE).unwrap();
        assert_eq!((seen.at, seen.strength), ([0.0, 0.0], 1.0));
        // Not from the hip, not beside the glass, and not when the gun points elsewhere.
        let hip = Eye { aimed: 0.2, ..EYE };
        assert_eq!(dot.seen(GLASS, AHEAD, &hip), None);
        let beside = Vec3::new(0.02, 0.0, -0.3);
        assert_eq!(dot.seen(beside, AHEAD, &EYE), None);
        assert_eq!(dot.seen(GLASS, Vec3::new(0.9, 0.0, -0.4), &EYE), None);
    }

    #[test]
    fn it_stays_where_the_gun_points_and_not_on_the_glass() {
        let dot = dot("red_dot");
        let ahead = Vec3::new(0.01, 0.0, -1.0);
        let at = |x| {
            let seen = dot.seen(Vec3::new(x, 0.0, -0.3), ahead, &EYE);
            seen.map(|seen| seen.at)
        };
        assert_eq!(at(0.0), Some([0.02, 0.0]));
        assert_eq!(at(0.005), at(0.0));
    }

    #[test]
    fn a_scope_looks_the_same_at_every_zoom() {
        let dot = dot("maelstrom_hit_eagle");
        let minutes = [0, 1, 2].map(|setting| {
            let through = dot.through(setting, 1.0);
            let half = (EYE.field.to_radians() / 2.0).tan() / through.zoomed();
            let eye = Eye {
                setting,
                through,
                field: (half.atan() * 2.0).to_degrees(),
                ..EYE
            };
            dot.seen(GLASS, AHEAD, &eye).unwrap().minute
        });
        assert!((minutes[0] - minutes[1]).abs() < 1e-5 && (minutes[1] - minutes[2]).abs() < 1e-5);
        // From the hip it is like any other gun.
        assert_eq!(dot.through(2, 0.0).zoomed(), 1.0);
    }

    #[test]
    fn a_magnifier_enlarges_the_light_and_is_looked_past_when_aside() {
        for sight in ["eyeotek_holo", "maelstrom_sparq", "maelstrom_hughie"] {
            for setting in 0..2 {
                is_enlarged(&dot(sight), setting);
            }
        }
    }

    fn is_enlarged(dot: &Dot, setting: u8) {
        let eye = Eye { setting, ..EYE };
        let plain = dot.seen(GLASS, AHEAD, &eye).unwrap();
        let through = Through {
            scoped: 1.0,
            zoom: 3.0,
            view: 0.5,
            thermal: false,
        };
        let half = (EYE.field.to_radians() / 2.0).tan() / through.zoomed();
        let behind = Eye {
            through,
            magnified: 1.0,
            field: (half.atan() * 2.0).to_degrees(),
            ..eye
        };
        let seen = dot.seen(GLASS, AHEAD, &behind).unwrap();
        assert_eq!((plain.enlarged, seen.enlarged), (1.0, 3.0));
        assert!((seen.minute / plain.minute - 3.0).abs() < 0.01);
        assert_eq!((seen.at, seen.set), (plain.at, plain.set));
        assert_eq!(seen.glass.1, [scope::RADIUS * 0.5; 2]);
        // On its way there is something in front of the light.
        let half = Eye {
            magnified: 0.5,
            ..eye
        };
        assert_eq!(dot.seen(GLASS, AHEAD, &half), None);
    }
}
