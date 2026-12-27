//! What raid is being played, which goes on every line during it.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, PoisonError, TryLockError};

use uuid::Uuid;

static RAID: Mutex<Option<Uuid>> = Mutex::new(None);
static STEP: AtomicU64 = AtomicU64::new(0);

/// Until this is dropped, lines belong to a raid.
#[must_use = "the raid is over when this is dropped"]
pub struct InRaid(());

pub fn enter_raid(id: Uuid) -> InRaid {
    set_step(0);
    *RAID.lock().unwrap_or_else(PoisonError::into_inner) = Some(id);
    InRaid(())
}

impl Drop for InRaid {
    fn drop(&mut self) {
        *RAID.lock().unwrap_or_else(PoisonError::into_inner) = None;
    }
}

pub fn set_step(step: u64) {
    STEP.store(step, Ordering::Relaxed);
}

/// The raid and its step. Never waits, since the panic hook also asks.
pub fn raid() -> Option<(Uuid, u64)> {
    let id = match RAID.try_lock() {
        Ok(id) => *id,
        Err(TryLockError::Poisoned(id)) => *id.into_inner(),
        Err(TryLockError::WouldBlock) => None,
    };
    Some((id?, STEP.load(Ordering::Relaxed)))
}
