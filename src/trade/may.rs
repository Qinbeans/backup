use super::Why;
use crate::content::placeholders::{self, Loads};
use crate::content::traders::Trader;
use crate::storage::stash::Locker;

/// What somebody wants to do with a thing at a trader's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wants {
    Buy,
    Sell,
}

/// Whether somebody may buy a new thing of this kind from a trader now, or sell one to them. The
/// lists, the gunbench and every deal ask here, so whatever else decides that belongs in here, and
/// nowhere else.
pub fn may(wants: Wants, kind: &str, trader: &Trader, locker: &Locker) -> Result<(), Why> {
    let (is_dealt, takes) = match wants {
        Wants::Buy => (trader.sells.contains(&kind), trader.charisma_for(kind)),
        Wants::Sell => (trader.takes.contains(kind), trader.charisma),
    };
    if !is_dealt {
        return Err(Why::NotForSale);
    }
    let is_open = locker.charisma >= takes || wants == Wants::Buy && is_usual(kind, locker);
    is_open.then_some(()).ok_or(Why::Charisma(takes))
}

/// Whether it is the usual magazine or round of a gun that they have already. Nobody is left with
/// a gun that they cannot feed.
fn is_usual(kind: &str, locker: &Locker) -> bool {
    if placeholders::loads(kind).is_none() {
        return false;
    }
    let has = |gun: &str| {
        let mut things = locker.stash.things();
        things.any(|(_, packed)| packed.item.kind == gun)
    };
    let feeds = |gun: &&str| {
        let feeds = placeholders::usual_magazine(gun).or_else(|| placeholders::usual_shell(gun));
        let round = match feeds.and_then(placeholders::loads) {
            Some(Loads::Magazine(_, round)) => placeholders::kind(round).ok(),
            _ => None,
        };
        feeds == Some(kind) || round == Some(kind)
    };
    placeholders::weapons().filter(feeds).any(has)
}
