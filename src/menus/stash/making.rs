//! Making the large picture of a gun again takes longer than a frame has. Another thread does it, and
//! the one before is seen until then.

use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::thread;

use anyhow::{Result, bail};
use beam::Color;

use super::pictures::Shown;
use crate::content::models::Whose;
use crate::render::voxel::{MeshArrays, Shade};

/// So many are kept, as the pointer goes back and forth over the same parts.
const KEPT: usize = 12;

/// What a picture is of.
#[derive(Clone, Debug, PartialEq)]
pub struct Wanted {
    pub shown: Shown,
    /// The places whose parts are lit up, each in its colour.
    pub lit: Vec<(String, Color)>,
}

type Made = Result<Vec<MeshArrays>>;

#[derive(Default)]
pub struct Making {
    /// The latest last.
    kept: Vec<(Wanted, Vec<MeshArrays>)>,
    /// The one that is being made. There is never more than one.
    now: Option<(Wanted, Receiver<Made>)>,
}

impl Making {
    /// The meshes of it, once they are made.
    pub fn get(&mut self, wanted: &Wanted, whose: Option<&Whose>) -> Result<Option<&[MeshArrays]>> {
        if let Some((made, answer)) = self.now.take() {
            match answer.try_recv() {
                Ok(meshes) => {
                    if self.kept.len() >= KEPT {
                        self.kept.remove(0);
                    }
                    self.kept.push((made, meshes?));
                }
                Err(TryRecvError::Empty) => self.now = Some((made, answer)),
                Err(TryRecvError::Disconnected) => bail!("a picture could not be made"),
            }
        }
        if let Some(at) = self.kept.iter().position(|(made, _)| made == wanted) {
            return Ok(Some(&self.kept[at].1));
        }
        if self.now.is_none() {
            let (tell, answer) = channel();
            let (of, whose) = (wanted.clone(), whose.cloned());
            let work = thread::Builder::new().name("picture".into());
            work.spawn(move || {
                // Nobody may want it any more.
                let _ = tell.send(make(&of, whose.as_ref()));
            })?;
            self.now = Some((wanted.clone(), answer));
        }
        Ok(None)
    }
}

pub fn make(wanted: &Wanted, whose: Option<&Whose>) -> Made {
    let mut model = wanted.shown.solid()?;
    for (place, color) in &wanted.lit {
        if let Some(whose) = whose {
            whose.colour(&mut model, place, |shade| brighter(shade, *color));
        }
    }
    Ok(super::inspect::meshes(&model))
}

/// A colour of a part that is lit up: also what is black is seen then, and its shape stays.
fn brighter([r, g, b]: Shade, light: Color) -> Shade {
    let mix = |own: u8, light: u8| {
        let own = f32::from(own);
        (own * 0.6 + f32::from(light) * 0.5).min(255.0) as u8
    };
    [mix(r, light.r), mix(g, light.g), mix(b, light.b)]
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::*;

    #[test]
    fn it_is_made_beside_the_game_and_then_kept() {
        let shown = Shown::new_of("placeholder:mk4").unwrap();
        let whose = shown.whose().unwrap();
        let lit = |place: &str| Wanted {
            shown: shown.clone(),
            lit: vec![(place.into(), Color::rgb(240, 200, 80))],
        };
        let mut making = Making::default();
        let mut wait = |wanted: &Wanted| {
            let started = Instant::now();
            loop {
                if let Some(made) = making.get(wanted, whose.as_ref()).unwrap() {
                    return made.to_vec().len();
                }
                assert!(started.elapsed() < Duration::from_secs(60));
                thread::sleep(Duration::from_millis(5));
            }
        };
        assert!(wait(&lit("stock")) > 0);
        assert!(wait(&lit("sight")) > 0);
        // What was there before comes back at once.
        let first = making.get(&lit("stock"), whose.as_ref()).unwrap();
        assert!(first.is_some());
    }
}
