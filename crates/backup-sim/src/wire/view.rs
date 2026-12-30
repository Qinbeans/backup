//! What a player knows of a raid, as what has changed since they heard of it last.

use super::{Reader, What, Wire, Writer, begin, open, put, take};
use crate::enemies::Kind;
use crate::party::Party;
use crate::protocol::Snapshot;
use crate::raid::Portal;

/// What the other side has.
#[derive(Clone, Debug, Default)]
struct Known {
    view: Option<Box<Snapshot>>,
    kinds: Vec<Kind>,
}

/// Makes messages of views, for one player over one connection.
#[derive(Clone, Debug, Default)]
pub struct Sends {
    known: Known,
}

/// Makes views of those messages again.
#[derive(Clone, Debug, Default)]
pub struct Hears {
    known: Known,
}

/// A view that has arrived.
#[derive(Clone, Debug, PartialEq)]
pub struct Seen {
    pub view: Box<Snapshot>,
    /// The number of the last command of this player that is done in it, for
    /// [`Ahead::correct`](crate::party::Ahead::correct).
    pub done: u32,
}

impl Sends {
    pub fn new() -> Self {
        Self::default()
    }

    /// The bytes for a view, as [`Raid::view`](crate::raid::Raid::view) makes it, and for the number of
    /// the last command of this player that is done in it. They have to be sent, as the next ones only
    /// say what is different from then on.
    pub fn view(&mut self, view: &Snapshot, done: u32) -> Vec<u8> {
        let mut to = begin(What::View);
        done.write(None, &mut to);
        let before = self.known.view.take();
        put(&before.as_ref().map(|before| before.step), None, &mut to);
        view.step
            .write(before.as_ref().map(|before| &before.step), &mut to);
        to.kinds = std::mem::take(&mut self.known.kinds);
        write(
            view,
            before.map(|before| later(before, view.step)).as_deref(),
            &mut to,
        );
        self.known = Known {
            view: Some(Box::new(*view)),
            kinds: std::mem::take(&mut to.kinds),
        };
        to.done()
    }
}

impl Hears {
    pub fn new() -> Self {
        Self::default()
    }

    /// The view that these bytes were made of. None if they are nonsense, or if one before them is
    /// missing. Then nothing more can be read until the other side begins again.
    pub fn view(&mut self, bytes: &[u8]) -> Option<Seen> {
        let Known {
            view: before,
            kinds,
        } = std::mem::take(&mut self.known);
        let mut from = open(bytes, What::View)?;
        let done = u32::read(None, &mut from)?;
        let since: Option<u64> = take(None, &mut from)?;
        // Without anything before it, it is a new beginning.
        let before = before.filter(|_| since.is_some());
        if since != before.as_ref().map(|before| before.step) {
            return None;
        }
        let step = u64::read(since.as_ref(), &mut from)?;
        from.kinds = if since.is_some() { kinds } else { Vec::new() };
        let before = before.map(|before| later(before, step));
        let view = Box::new(read(step, before.as_deref(), &mut from)?);
        self.known = Known {
            view: Some(view.clone()),
            kinds: std::mem::take(&mut from.kinds),
        };
        from.is_done().then_some(Seen { view, done })
    }
}

/// What most likely has become of a view when it is this step, so that this need not be sent.
fn later(mut view: Box<Snapshot>, step: u64) -> Box<Snapshot> {
    let steps = step.saturating_sub(view.step);
    let few = u16::try_from(steps).unwrap_or(u16::MAX);
    let many = u32::try_from(steps).unwrap_or(u32::MAX);
    view.wave_since = view.wave_since.saturating_add(many);
    for enemy in view.enemies.iter_mut().flatten() {
        *enemy = enemy.later(few);
    }
    for Portal { since, left, .. } in view.portals.iter_mut().flatten() {
        *since = since.saturating_add(many);
        *left = left.saturating_sub(many);
    }
    view
}

fn write(view: &Snapshot, before: Option<&Snapshot>, to: &mut Writer) {
    let Snapshot {
        step: _,
        players,
        enemies,
        wave,
        wave_since,
        kills_left,
        returns,
        portals,
        flying,
        live,
    } = view;
    put(players, before.map(|before| &before.players), to);
    put(wave, before.map(|before| &before.wave), to);
    put(wave_since, before.map(|before| &before.wave_since), to);
    put(kills_left, before.map(|before| &before.kills_left), to);
    put(returns, before.map(|before| &before.returns), to);
    put(portals, before.map(|before| &before.portals), to);
    write_places(enemies, before.map(|before| &before.enemies), to);
    write_places(flying, before.map(|before| &before.flying), to);
    write_places(live, before.map(|before| &before.live), to);
}

fn read(step: u64, before: Option<&Snapshot>, from: &mut Reader) -> Option<Snapshot> {
    let players: Party = take(before.map(|before| &before.players), from)?;
    // Everybody relies on the first one.
    players.get(0)?;
    Some(Snapshot {
        step,
        players,
        wave: take(before.map(|before| &before.wave), from)?,
        wave_since: take(before.map(|before| &before.wave_since), from)?,
        kills_left: take(before.map(|before| &before.kills_left), from)?,
        returns: take(before.map(|before| &before.returns), from)?,
        portals: take(before.map(|before| &before.portals), from)?,
        enemies: read_places(before.map(|before| &before.enemies), from)?,
        flying: read_places(before.map(|before| &before.flying), from)?,
        live: read_places(before.map(|before| &before.live), from)?,
    })
}

/// Many places of which most are as they were: only those that are not, and how many are between them.
fn write_places<T: Wire, const N: usize>(
    places: &[Option<T>; N],
    before: Option<&[Option<T>; N]>,
    to: &mut Writer,
) {
    let mut next = 0;
    for (i, place) in places.iter().enumerate() {
        let before = before.and_then(|before| before[i].as_ref());
        if place.as_ref() != before {
            to.number((i - next) as u64);
            place.write(Some(&before.copied()), to);
            next = i + 1;
        }
    }
    to.number((N - next) as u64);
}

fn read_places<T: Wire, const N: usize>(
    before: Option<&[Option<T>; N]>,
    from: &mut Reader,
) -> Option<[Option<T>; N]> {
    let mut places = before.copied().unwrap_or([None; N]);
    let mut next = 0;
    loop {
        let i = usize::try_from(from.number()?).ok()?.checked_add(next)?;
        if i == N {
            return Some(places);
        }
        let place = places.get_mut(i)?;
        *place = Option::read(Some(&*place), from)?;
        next = i + 1;
    }
}
