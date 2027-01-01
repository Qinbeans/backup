//! A gun without one of its parts, and that part by itself, to be moved along the gun. Another thread
//! makes them, as that takes longer than a frame has.

use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::thread;

use anyhow::{Result, bail};

use crate::content::models::{self, Piece, Shape};
use crate::content::placeholders::MAGAZINE;
use crate::menus::stash::inspect::voxel;
use crate::menus::stash::pictures::Shown;
use crate::render::voxel::{MeshArrays, Model, Shade};

/// A gun as it is shown, and the place of the part that is moved.
pub type Wanted = (Shown, String);

const FITS: Shade = [84, 224, 104];
const FITS_NOT: Shade = [255, 72, 52];

/// All of them around the middle of the whole gun, so that the part is where it was.
#[derive(Debug)]
pub struct Carried {
    pub gun: Vec<MeshArrays>,
    pub part: Vec<MeshArrays>,
    /// The part as a ghost: where it can go, and where it cannot.
    pub ghosts: [Vec<MeshArrays>; 2],
}

/// Whether a piece is at a place, or on something that is.
fn is_at(shape: &Shape, piece: &Piece, place: &str) -> bool {
    let mut on = std::iter::successors(Some(piece), |one| shape.pieces.get(one.parent?));
    on.any(|one| one.name == place || one.place.as_deref() == Some(place))
}

/// Half of what it is, and half of this.
fn tinted(model: &Model, by: Shade) -> Model {
    let mut tinted = model.clone();
    let [wide, high, long] = model.size();
    for z in 0..long {
        for (x, y) in (0..high).flat_map(|y| (0..wide).map(move |x| (x, y))) {
            if let Some(own) = model.at([x, y, z]) {
                // Also what is black has to be seen.
                let mix = |i: usize| (f32::from(own[i]) * 0.3 + f32::from(by[i]) * 0.5) as u8;
                tinted.paint([x, y, z], [mix(0), mix(1), mix(2)]);
            }
        }
    }
    tinted
}

impl Carried {
    pub fn of((shown, place): &Wanted) -> Result<Self> {
        let Shown::Model(gun, magazine) = shown else {
            bail!("it is no gun");
        };
        let shape = match magazine {
            Some(magazine) => models::loaded(gun, magazine)?,
            None => Shape::of_gun(gun)?,
        };
        let middle = shape.size.map(|n| n as f32 / 2.0);
        let large = voxel(shape.size);
        let there = shape.pieces.iter();
        let there = there.filter(|piece| piece.model.size() != [0; 3]);
        let there = there.filter(|piece| magazine.is_some() || !is_at(&shape, piece, MAGAZINE));
        let (part, rest): (Vec<&Piece>, Vec<&Piece>) =
            there.partition(|piece| is_at(&shape, piece, place));
        let rest = rest.iter().map(|piece| (&piece.model, piece.at));
        let rest = Model::together(shape.size, rest);
        let end = |i: usize| {
            let ends = part
                .iter()
                .map(|piece| (piece.at[i], piece.at[i] + piece.model.size()[i]));
            let low = ends.clone().map(|(low, _)| low).min().unwrap_or(0);
            (low, ends.map(|(_, high)| high).max().unwrap_or(0))
        };
        let ends = [end(0), end(1), end(2)];
        let size = ends.map(|(low, high)| high - low);
        let own = part.iter().map(|piece| {
            let at = std::array::from_fn(|i| piece.at[i] - ends[i].0);
            (&piece.model, at)
        });
        let own = Model::together(size, own);
        let origin = std::array::from_fn(|i| middle[i] - ends[i].0 as f32);
        Ok(Self {
            gun: rest.whole(large, middle),
            ghosts: [FITS, FITS_NOT].map(|shade| tinted(&own, shade).whole(large, origin)),
            part: own.whole(large, origin),
        })
    }
}

/// So many are kept: a part by itself, and with its section for either end of that.
const KEPT: usize = 4;

/// The last ones that were made, and what is made now. There is never more than one of that.
#[derive(Default)]
pub struct Making {
    made: Vec<(Wanted, Carried)>,
    now: Option<(Wanted, Receiver<Result<Carried>>)>,
}

impl Making {
    pub fn get(&mut self, wanted: &Wanted) -> Result<Option<&Carried>> {
        if let Some((of, answer)) = self.now.take() {
            match answer.try_recv() {
                Ok(made) => {
                    self.made.truncate(KEPT - 1);
                    self.made.insert(0, (of, made?));
                }
                Err(TryRecvError::Empty) => self.now = Some((of, answer)),
                Err(TryRecvError::Disconnected) => bail!("a part could not be made"),
            }
        }
        let at = self.made.iter().position(|(of, _)| of == wanted);
        if at.is_none() && self.now.is_none() {
            let (tell, answer) = channel();
            let of = wanted.clone();
            thread::Builder::new()
                .name("carried".into())
                .spawn(move || {
                    // Nobody may want it any more.
                    let _ = tell.send(Carried::of(&of));
                })?;
            self.now = Some((wanted.clone(), answer));
        }
        Ok(at.map(|at| &self.made[at].1))
    }
}
