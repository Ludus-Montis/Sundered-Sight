use std::mem::swap;

use quantities::progress::Progress;
use view::{Belief, BeliefId};

use super::{
    Keyframes,
    match_by_id::{Matched, match_by_id},
};

/// Each presence's location at the last two ticks, so a frontend can be shown motion blended
/// between them, smooth at any frame rate (Decision 0095-3), and each place's latest form,
/// which passes through unblended.
///
/// Two buffers swapped each `record`, so once they have grown a tick allocates nothing.
#[derive(Default)]
pub(crate) struct Interpolator {
    /// Each belief held and its pair, sorted by id.
    pairs: Vec<(BeliefId, Keyframes)>,
    /// Scratch: where `record` builds the next `pairs`. Between calls, empty.
    next: Vec<(BeliefId, Keyframes)>,
}

impl Interpolator {
    /// After a tick: each presence's latest location becomes its previous, and where it is now
    /// its latest; each place takes its latest form. A belief recorded for the first time
    /// starts still where it is, and one not given is dropped.
    ///
    /// `beliefs` must come in `BeliefId` order, as `Perception::beliefs` gives them
    /// (`match_by_id`).
    ///
    /// Cost: O(n + m) in n beliefs and m pairs held before, each visited once.
    pub(crate) fn record(&mut self, beliefs: impl Iterator<Item = Belief>) {
        let now = beliefs.map(|belief| (belief.id, belief.content));
        for matched in match_by_id(self.pairs.drain(..), now) {
            match matched {
                Matched::Gone(..) => {}
                Matched::Retained(id, keyframes, content) => {
                    self.next.push((id, keyframes.shift(content)));
                }
                Matched::New(id, content) => self.next.push((id, Keyframes::still(content))),
            }
        }
        swap(&mut self.pairs, &mut self.next);
    }

    /// Every recorded belief, a presence placed `progress` of the way from its previous
    /// location to its latest, in `BeliefId` order.
    ///
    /// Cost: O(n) in n beliefs, as they are walked; a place's volume is shared by its `Arc`.
    pub(crate) fn between(&self, progress: Progress) -> impl Iterator<Item = Belief> + '_ {
        self.pairs.iter().map(move |(id, keyframes)| Belief {
            id: *id,
            content: keyframes.between(progress),
        })
    }
}

#[cfg(test)]
#[path = "interpolator.tests.rs"]
mod tests;
