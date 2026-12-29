//! What torches and lasers on guns do to the room, and to the air before them.

mod funnel;
mod laser;
mod shader;

use anyhow::Result;
use backup_sim::raid::Raid;
use backup_sim::utils::vec3::Vec3;
use beam::{Camera3D, Color, Manager, Mesh3D};

use super::friend::Shining;
use super::hands::Beam;
use super::shaders::{Look, WorldShader};
use super::view::{Head, vector};
use super::vision::{Sees, Vision};
use super::voxel::boxes;
use crate::content::pack::{Air, Shine, Shines};
use funnel::Funnel;
use laser::Laser;

/// How bright a torch is, where 1.0 is as bright as things are painted.
const BRIGHT: f32 = 2.6;
/// A laser is set so that its dot is where the gun shoots at this many metres.
const SET_TO: f32 = 8.0;
/// The width of its dot, and by how much more it is with each metre, so that it
/// always has a few pixels.
const DOT: f32 = 0.008;
const WIDER: f32 = 0.015;
/// How far one sees up a metre away, for which that is meant: at a view of 60 degrees.
const USUAL: f32 = 0.577;
/// Metres before the eye that are always free of walls, as the body needs that room.
const FREE: f32 = 0.25;

/// The line of a laser and its dot.
struct Pointer {
    dot: Mesh3D,
    laser: Laser,
}

pub struct Beams {
    /// The number of whoever plays, whose beams these are.
    me: u8,
    /// Of its own, as no torch and no fog changes a dot.
    shader: WorldShader,
    pointer: Pointer,
    funnel: Funnel,
    /// The laser of each of the others.
    pointers: Vec<Pointer>,
    /// The torch of the one of them who is nearest.
    other: Option<Funnel>,
    /// The world's, and that of the hands, which sees less at once.
    cameras: [Camera3D; 2],
    /// Seconds that the dust has drifted for.
    time: f32,
}

/// How everything is seen in a frame.
struct Picture<'a> {
    head: Head,
    /// How far it is from its middle to its right and to its top, a metre away.
    half: [f32; 2],
    /// How wide a pixel is, a metre away.
    pixel: f32,
    time: f32,
    look: &'a Look,
    vision: &'a Vision,
}

impl Pointer {
    fn new(
        whose: &str,
        air: &Air,
        world: &Camera3D,
        shader: &WorldShader,
        manager: &Manager,
    ) -> Result<Self> {
        let name = format!("the dot of {whose}");
        let cube = [([0, 0, 0], [1, 1, 1], [255; 3])];
        let mesh = boxes::around(&cube, 1.0, [0.5; 3]).upload()?;
        let dot = Mesh3D::new(manager, &name, &name, mesh, vector(Vec3::ZERO));
        dot.set_shader(&shader.shader);
        dot.set_active(false);
        world.add(&dot);
        let laser = Laser::new(&format!("the beam of {whose}"), air, world, manager)?;
        Ok(Self { dot, laser })
    }

    fn nodes(&self) -> [&Mesh3D; 2] {
        [&self.dot, self.laser.node()]
    }

    fn hide(&self) {
        self.dot.set_active(false);
        self.laser.hide();
    }

    /// The line from where it is seen to start to where it ends, coming in the direction `way`.
    fn show(&self, [start, met]: [Vec3; 2], way: Vec3, light: [u8; 3], picture: &Picture) {
        self.dot.set_active(true);
        self.laser.show([start, met], light, picture);
        let away = (met - picture.head.eye).length();
        // Through a scope it is as large on the picture as without.
        let size = DOT + WIDER * away * (picture.half[1] / USUAL).min(1.0);
        // Out of the wall that it is on.
        self.dot
            .set_position(vector(met - way * (size * 0.5 + 0.03)));
        self.dot.set_scale(vector(Vec3::new(size, size, size)));
        let [r, g, b] = light;
        self.dot.set_tint(Color::rgb(r, g, b));
    }
}

impl Beams {
    /// This has to come after everything else that `world` draws, see [`Self::come_last`]. `me` is the
    /// number of whoever plays, with so many others.
    pub fn new(
        air: &Air,
        [world, hands]: [&Camera3D; 2],
        (me, others): (u8, usize),
        manager: &Manager,
    ) -> Result<Self> {
        let shader = WorldShader::new()?;
        let pointer = |whose: &str| Pointer::new(whose, air, world, &shader, manager);
        let funnel = |name| Funnel::new(name, air, world, manager);
        let own = pointer("a laser")?;
        let pointers = (0..others).map(|i| pointer(&format!("the laser of friend {i}")));
        let pointers = pointers.collect::<Result<_>>()?;
        let other = (others > 0).then(|| funnel("the funnel of somebody's torch"));
        Ok(Self {
            me,
            pointer: own,
            pointers,
            other: other.transpose()?,
            funnel: funnel("the funnel of a torch")?,
            shader,
            cameras: [world.clone(), hands.clone()],
            time: 0.0,
        })
    }

    /// Whatever the world draws after a beam has holes where that is, as beams count as something that is in
    /// front of it. So this is needed whenever the world has something new.
    pub fn come_last(&self) {
        let [world, _] = &self.cameras;
        let pointers = std::iter::once(&self.pointer).chain(&self.pointers);
        let funnels = self.other.iter().chain([&self.funnel]).map(Funnel::node);
        for node in pointers.flat_map(Pointer::nodes).chain(funnels) {
            world.remove(node);
            world.add(node);
        }
    }

    /// Let the dust drift.
    pub fn update(&mut self, delta: f32) {
        self.time += delta;
    }

    /// Show those that are on: one's own, and those of the others.
    pub fn show(
        &self,
        (beams, others): (&[Beam], &[Shining]),
        head: Head,
        raid: &Raid,
        (look, vision): (&Look, &Vision),
        shader: &WorldShader,
        manager: &Manager,
    ) {
        let [up, up_of_hands] = self
            .cameras
            .each_ref()
            .map(|camera| (camera.get_fovy().to_radians() / 2.0).tan());
        let [wide, high] = [
            manager.get_screen_width(),
            manager.get_screen_height().max(1),
        ];
        let picture = Picture {
            head,
            half: [up * wide as f32 / high as f32, up],
            pixel: up * 2.0 / high as f32,
            time: self.time,
            look,
            vision,
        };
        // Only warmth is seen of them then, and they have none.
        let is_seen =
            |shines: &Shines| vision.sees != Sees::Heat && (vision.is_night() || !shines.infrared);
        let others: Vec<Shining> = others
            .iter()
            .filter(|one| is_seen(&one.shines))
            .copied()
            .collect();
        let starts = |beam: &Beam| head.eye + head.turn(seen(beam.at, up / up_of_hands));
        let of = |kind| {
            let mut beams = beams.iter();
            beams.find(|beam| beam.shines.kind == kind && is_seen(&beam.shines))
        };
        match of(Shine::Torch) {
            Some(torch) => {
                let light = torch.shines.light;
                let bright = light.map(|channel| f32::from(channel) / 255.0 * BRIGHT);
                let at = head.eye + head.turn(torch.at);
                let ahead = head.turn(torch.ahead);
                shader.torch(at, ahead, bright);
                // Towards the middle of its light on the walls.
                let start = starts(torch);
                let shines = (at + ahead * SET_TO - start).normalized();
                let light = vision.light(light);
                self.funnel.show([start, shines], f32::MAX, light, &picture);
            }
            None => {
                shader.torch(Vec3::ZERO, Vec3::ZERO, [0.0; 3]);
                self.funnel.hide();
            }
        }
        self.show_others(&others, raid, shader, &picture);
        let laser = of(Shine::Laser);
        if laser.is_some() || !others.is_empty() {
            let clear = Look {
                fog_range: [1000.0, 2000.0],
                ..*look
            };
            self.shader.apply(&clear, manager);
        }
        let Some(laser) = laser else {
            return self.pointer.hide();
        };
        let (from, way) = aimed(laser, head);
        let met = raid.first_met(self.me, from, way);
        let light = vision.light(laser.shines.light);
        self.pointer
            .show([starts(laser), met], way, light, &picture);
    }

    /// Only one torch of the others lights anything up, as each costs time for every pixel.
    fn show_others(
        &self,
        others: &[Shining],
        raid: &Raid,
        shader: &WorldShader,
        picture: &Picture,
    ) {
        let Some(funnel) = &self.other else { return };
        let of = |kind| others.iter().filter(move |one| one.shines.kind == kind);
        let away = |one: &&Shining| (one.at - picture.head.eye).length();
        let nearest = of(Shine::Torch).min_by(|a, b| away(a).total_cmp(&away(b)));
        match nearest {
            Some(torch) => {
                let light = torch.shines.light;
                let bright = light.map(|channel| f32::from(channel) / 255.0 * BRIGHT);
                let met = raid.first_met(torch.who, torch.at, torch.ahead);
                let reach = (met - torch.at).length();
                let beam = [torch.at, torch.ahead];
                shader.other_torch(Some((beam, bright, reach)));
                funnel.show(beam, reach + 0.5, picture.vision.light(light), picture);
            }
            None => {
                shader.other_torch(None);
                funnel.hide();
            }
        }
        let mut lasers = of(Shine::Laser);
        for pointer in &self.pointers {
            let Some(laser) = lasers.next() else {
                pointer.hide();
                continue;
            };
            let met = raid.first_met(laser.who, laser.at, laser.ahead);
            let light = picture.vision.light(laser.shines.light);
            pointer.show([laser.at, met], laser.ahead, light, picture);
        }
    }
}

/// Where a laser starts, and its direction.
fn aimed(laser: &Beam, head: Head) -> (Vec3, Vec3) {
    // Inside a wall that the gun is held into there is nothing to meet.
    let at = Vec3::new(laser.at.x, laser.at.y, laser.at.z.max(-FREE));
    let to = laser.ahead * SET_TO - at;
    (head.eye + head.turn(at), head.turn(to.normalized()))
}

/// Where something on the gun is in the world, for whoever sees it: the hands are drawn with a
/// narrower view, which is `wider` for the world. It is no further away than there is room.
fn seen(at: Vec3, wider: f32) -> Vec3 {
    let away = (-at.z).max(0.05);
    let nearer = away.min(FREE) / away;
    Vec3::new(at.x * wider, at.y * wider, -away) * nearer
}

#[cfg(test)]
mod tests {
    use backup_sim::level::Level;
    use backup_sim::level::rooms::{forest, test_room};
    use backup_sim::player::Loadout;
    use backup_sim::utils::angle::Turn;

    use super::*;
    use crate::content::cast::Cast;
    use crate::content::maps;

    fn laser(at: Vec3) -> Beam {
        Beam {
            shines: Shines {
                infrared: false,
                kind: Shine::Laser,
                light: [0, 255, 0],
                seen: 1.2,
            },
            at,
            ahead: Vec3::new(0.0, 0.0, -1.0),
        }
    }

    fn head(eye: Vec3, yaw: f32) -> Head {
        Head {
            eye,
            yaw,
            pitch: 0.0,
            roll: 0.0,
        }
    }

    fn raid(level: Level) -> Raid {
        Raid::new(level, 1, &Loadout::default())
    }

    const AT_THE_HIP: Vec3 = Vec3 {
        x: 0.12,
        y: -0.14,
        z: -0.5,
    };

    /// The hands are seen through a narrower lens, and the beam has to come out of the device
    /// that is seen there.
    #[test]
    fn a_beam_starts_where_the_device_is_seen() {
        let wider = 1.6;
        for at in [
            AT_THE_HIP,
            Vec3::new(0.02, -0.05, -0.4),
            Vec3::new(-0.3, 0.1, -0.1),
        ] {
            let start = seen(at, wider);
            for (hands, world) in [(at.x, start.x), (at.y, start.y)] {
                assert!(
                    (hands / at.z * wider - world / start.z).abs() < 1e-5,
                    "{at:?}"
                );
            }
            assert!(start.z < 0.0 && start.z >= -FREE - 1e-6, "{at:?}");
        }
    }

    #[test]
    fn a_laser_ends_at_walls_trees_and_enemies() {
        let room = raid(test_room(1));
        let eye = room.level().spawn + Vec3::new(0.0, 1.6, 0.0);
        let ends = |raid: &Raid, eye, yaw| {
            let (from, way) = aimed(&laser(AT_THE_HIP), head(eye, yaw));
            raid.first_met(0, from, way)
        };
        // The wall behind the spawn is half a metre thick.
        let wall = ends(&room, eye, -90.0);
        assert!((wall.x - 0.5).abs() < 0.01, "{wall:?}");

        let at = room.level().spawn + Vec3::new(2.0, 0.0, 0.0);
        let far = ends(&room, eye, 90.0);
        let bandit = Cast::new(1, &[]).unwrap().kinds().unwrap()[0];
        let room = room.with_enemy_at(bandit, at, Turn::default());
        let near = ends(&room, eye, 90.0);
        assert!(
            (near.x - at.x).abs() < 0.6 && far.x > at.x + 1.0,
            "{near:?} {far:?}"
        );

        let trees = raid(forest(1));
        let level = trees.level();
        let eye = level.spawn + Vec3::new(0.0, 1.6, 0.0);
        let mut met = (0..36).map(|i| ends(&trees, eye, i as f32 * 10.0));
        let is_tree = |at: Vec3| {
            level.trees.iter().any(|tree| {
                let foot = [tree.foot[0], tree.foot[2]].map(|n| (n as f32 + 0.5) * 0.5);
                (at.x - foot[0]).hypot(at.z - foot[1]) < 0.6 && at.y > eye.y - 1.0
            })
        };
        assert!(met.any(is_tree));
    }

    /// A place that is somewhere else than its map would never be noticed.
    #[test]
    fn places_with_other_air_are_on_their_map() {
        for map in maps::open().unwrap().iter().filter(|map| map.is_open()) {
            let size = map.build(1).unwrap().size().map(|n| n as f32 * 0.5);
            for place in map.air.places.iter() {
                let on_it = (0..3).all(|i| place.from[i] >= 0.0 && place.to[i] <= size[i]);
                assert!(on_it, "{}: {place:?}", map.id);
                assert_ne!(place.thick, map.air.thick, "{}: {place:?}", map.id);
            }
        }
    }
}
