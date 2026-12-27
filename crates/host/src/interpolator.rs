use std::collections::{BTreeMap, BTreeSet};

use quantities::progress::Progress;
use view::{Belief, BeliefId, BeliefLocation};

use super::KeyframePair;

/// Each belief's location at the last two ticks, so a frontend can be shown motion blended
/// between them, smooth at any frame rate (Decision 0095-3).
#[derive(Default)]
pub(crate) struct Interpolator {
    pairs: BTreeMap<BeliefId, KeyframePair>,
}

impl Interpolator {
    /// After a tick: each belief's latest location becomes its previous, and where it is now
    /// its latest. A belief recorded for the first time starts still where it is, and one not
    /// given is dropped.
    pub(crate) fn record(&mut self, beliefs: impl Iterator<Item = Belief>) {
        let mut held = BTreeSet::new();
        for belief in beliefs {
            held.insert(belief.id);
            self.pairs
                .entry(belief.id)
                .and_modify(|pair| pair.shift(belief.location))
                .or_insert(KeyframePair::still(belief.location));
        }
        self.pairs.retain(|id, _| held.contains(id));
    }

    /// Every recorded belief, placed `progress` of the way from its previous location to its
    /// latest, in `BeliefId` order.
    pub(crate) fn between(&self, progress: Progress) -> impl Iterator<Item = Belief> + '_ {
        self.pairs.iter().map(move |(&id, pair)| Belief {
            id,
            location: blend(pair, progress),
        })
    }
}

fn blend(pair: &KeyframePair, by: Progress) -> BeliefLocation {
    let BeliefLocation::At { at: from, .. } = pair.previous();
    let BeliefLocation::At { at: to, precision } = pair.latest();
    BeliefLocation::At {
        at: from.toward(to, by),
        precision,
    }
}
