use crate::STEP_RATE;
use crate::health::Medicine;
use crate::wire::wire;

/// Steps in which a weapon is put down first, and taken up again at the end.
const LOWERS: u16 = (STEP_RATE / 4) as u16;

/// Looking after oneself. Both hands are needed for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Treating {
    pub medicine: Medicine,
    /// Steps since it began.
    pub done: u16,
}

impl Treating {
    /// How far a weapon is out of the way, from 0 to 1.
    pub fn lowered(&self) -> f32 {
        let left = self.medicine.takes.saturating_sub(self.done);
        f32::from(self.done.min(left).min(LOWERS)) / f32::from(LOWERS)
    }

    /// From 0 to 1.
    pub fn part(&self) -> f32 {
        f32::from(self.done) / f32::from(self.medicine.takes.max(1))
    }

    pub(crate) fn numbers(&self) -> [u32; 4] {
        let Medicine {
            heals,
            mends,
            takes,
        } = self.medicine;
        [heals.into(), mends.into(), takes.into(), self.done.into()]
    }
}

wire!(struct Treating { medicine, done });
