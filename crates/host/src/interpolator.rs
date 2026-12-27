use std::mem::swap;

use quantities::progress::Progress;
use view::{Belief, BeliefId, BeliefLocation};

use super::{
    KeyframePair,
    match_by_id::{Matched, match_by_id},
};

/// Each belief's location at the last two ticks, so a frontend can be shown motion blended
/// between them, smooth at any frame rate (Decision 0095-3).
///
/// Two buffers swapped each `record`, so once they have grown a tick allocates nothing.
#[derive(Default)]
pub(crate) struct Interpolator {
    /// Each belief held and its pair, sorted by id.
    pairs: Vec<(BeliefId, KeyframePair)>,
    /// Scratch: where `record` builds the next `pairs`. Between calls, empty.
    next: Vec<(BeliefId, KeyframePair)>,
}

impl Interpolator {
    /// After a tick: each belief's latest location becomes its previous, and where it is now
    /// its latest. A belief recorded for the first time starts still where it is, and one not
    /// given is dropped.
    ///
    /// `beliefs` must come in `BeliefId` order, as `Perception::beliefs` gives them
    /// (`match_by_id`).
    ///
    /// Cost: O(n + m) in n beliefs and m pairs held before, each visited once.
    pub(crate) fn record(&mut self, beliefs: impl Iterator<Item = Belief>) {
        let now = beliefs.map(|belief| (belief.id, belief.location));
        for matched in match_by_id(self.pairs.drain(..), now) {
            match matched {
                Matched::Gone(..) => {}
                Matched::Retained(id, mut pair, location) => {
                    pair.shift(location);
                    self.next.push((id, pair));
                }
                Matched::New(id, location) => self.next.push((id, KeyframePair::still(location))),
            }
        }
        swap(&mut self.pairs, &mut self.next);
    }

    /// Every recorded belief, placed `progress` of the way from its previous location to its
    /// latest, in `BeliefId` order.
    ///
    /// Cost: O(n) in n beliefs, as they are walked.
    pub(crate) fn between(&self, progress: Progress) -> impl Iterator<Item = Belief> + '_ {
        self.pairs.iter().map(move |(id, pair)| Belief {
            id: *id,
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

#[cfg(test)]
#[path = "interpolator.tests.rs"]
mod tests;
