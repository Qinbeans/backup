//! Their hands: the same models as the player's, in the same gloves. Where a model has the point
//! `hand`, the piece with it is shown as a fist around what is held. Where it has one with the
//! name of another pose, the piece with that is shown as a hand in that pose, with its wrist there.

use anyhow::{Context, Result};
use backup_sim::utils::vec3::Vec3;
use beam::{Color, Mesh3D};

use super::{Dress, GUN, place};
use crate::content::looks::Colours;
use crate::content::models::{Placed, Shape};
use crate::render::hands::arms::{hand, look};
use crate::render::voxel::MeshArrays;
use crate::utils::rotation::Rotation;

/// The edge of a voxel of a hand. They are twice as coarse as the guns.
const VOXEL: f32 = GUN * 2.0;
/// The points of a model that are hands, and the pose of each.
const POSES: [(&str, &str); 3] = [("hand", "grip"), ("loose", "loose"), ("support", "support")];

pub struct Hand {
    /// The piece of the model that it is shown instead of.
    pub piece: usize,
    /// In voxels of the whole.
    pub at: Vec3,
    /// How it is turned when the arm hangs.
    pub rest: Rotation,
    bare: Vec<Mesh3D>,
    /// With the name of the part that is taken off with them.
    gloved: Option<(String, Vec<Mesh3D>)>,
}

impl Hand {
    /// The pose of each hand that a model has, its piece, and where it is. A model whose left
    /// hand has no pose has both its hands made of its own voxels.
    pub fn all(shape: &Shape) -> Result<Vec<(&'static str, usize, Vec3)>> {
        let has = |(point, pose): (&str, &'static str)| {
            let [x, y, z] = shape.point(point)?;
            Some((pose, shape.piece_with(point)?, Vec3::new(x, y, z)))
        };
        let hands: Vec<_> = POSES.into_iter().filter_map(has).collect();
        Ok(if hands.len() > 1 { hands } else { Vec::new() })
    }

    /// `add` makes a mesh, by its name.
    pub(super) fn new(
        dress: &Dress,
        pose: &'static str,
        piece: usize,
        at: Vec3,
        add: &impl Fn(String, &MeshArrays) -> Result<Mesh3D>,
    ) -> Result<Self> {
        let nothing = Colours::new();
        let meshes = |look: &str, colours: &Colours| -> Result<Vec<Mesh3D>> {
            let shape = match pose {
                "left_fist" => hand(look, "fist")?.mirrored(),
                pose => hand(look, pose)?,
            };
            let hold = shape.point("hold").context("a hand holds nothing")?;
            let model = &shape.pieces.first().context("a hand has no model")?.model;
            let arrays = model.recoloured(colours).whole(VOXEL * dress.scale, hold);
            let arrays = arrays.iter().enumerate();
            // Friends have skin of their own.
            let whose = &dress.names[0];
            arrays
                .map(|(i, arrays)| add(format!("{whose} {look} {pose} {i}"), arrays))
                .collect()
        };
        let gloved = dress.gloves.as_ref();
        let gloved =
            gloved.map(|(part, look)| -> Result<_> { Ok((part.clone(), meshes(look, &nothing)?)) });
        // What is held points down, as the arm does.
        let down = match pose {
            "grip" | "fist" | "left_fist" => -90.0,
            _ => 0.0,
        };
        Ok(Self {
            piece,
            at,
            rest: Rotation::about(0, down),
            bare: meshes(&look(None)?, &dress.skin)?,
            gloved: gloved.transpose()?,
        })
    }

    /// Another one that looks the same. `all` makes nodes with the same meshes.
    pub(super) fn another(&self, all: &impl Fn(&[Mesh3D]) -> Result<Vec<Mesh3D>>) -> Result<Self> {
        let gloved = self.gloved.as_ref();
        let gloved = gloved.map(|(part, meshes)| anyhow::Ok((part.clone(), all(meshes)?)));
        Ok(Self {
            bare: all(&self.bare)?,
            gloved: gloved.transpose()?,
            ..*self
        })
    }

    pub fn meshes(&self) -> impl Iterator<Item = &Mesh3D> {
        let gloved = self.gloved.iter().flat_map(|(_, meshes)| meshes);
        self.bare.iter().chain(gloved)
    }

    /// `is_there` says whether it still has something, by its name.
    pub fn show(&self, at: &Placed, tint: Color, is_there: &impl Fn(&str) -> bool) {
        let gloved = self.gloved.as_ref();
        let has_gloves = gloved.is_some_and(|(part, _)| is_there(part));
        self.meshes().for_each(|mesh| place(mesh, at, tint));
        let show = |meshes: &[Mesh3D], on| meshes.iter().for_each(|mesh| mesh.set_active(on));
        show(&self.bare, !has_gloves);
        if let Some((_, meshes)) = gloved {
            show(meshes, has_gloves);
        }
    }
}
