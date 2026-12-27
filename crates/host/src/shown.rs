use std::{collections::BTreeSet, mem::swap};

use api::Update;
use view::{Belief, BeliefId};

/// Which beliefs the frontend has been shown, so each update can say Add, Change or Remove
/// (Decision 0095-3).
///
/// Two buffers swapped each call, so once they have grown nothing is allocated but the
/// updates themselves.
#[derive(Default)]
pub(crate) struct Shown {
    /// The beliefs the frontend has been shown, sorted by id.
    sent: Vec<BeliefId>,
    /// Scratch: during `instruct`, the beliefs shown before it, sorted by id; between calls,
    /// nothing to read.
    previous: Vec<BeliefId>,
}

impl Shown {
    /// The instructions that bring the frontend to `beliefs`: Add for a belief it hasn't been
    /// shown, Change for one it has, and Remove for one it was shown that `beliefs` no longer
    /// holds. Adds and changes come in the order of `beliefs`, then removes by id.
    ///
    /// Cost: O(n log n) in n beliefs, from a binary search per belief and one per belief
    /// shown before; the sort is O(n) as beliefs arrive in id order.
    // THROWAWAY until Step E: every belief is resent each call; send only what changed
    // (Decision 0020-2, #78).
    fn instruct(&mut self, beliefs: impl Iterator<Item = Belief>) -> Vec<Update> {
        swap(&mut self.sent, &mut self.previous);
        self.sent.clear();
        let mut updates: Vec<Update> = beliefs
            .map(|belief| {
                self.sent.push(belief.id);
                update_for(belief, &self.previous)
            })
            .collect();
        self.sent.sort_unstable();
        updates.extend(
            self.previous
                .iter()
                .copied()
                .filter(|id| self.sent.binary_search(id).is_err())
                .map(Update::Remove),
        );
        updates
    }
}

/// Add if the frontend hasn't been told of this belief, Change if it has.
fn update_for(belief: Belief, previous: &[BeliefId]) -> Update {
    if previous.binary_search(&belief.id).is_ok() {
        Update::Change(belief)
    } else {
        Update::Add(belief)
    }
}

#[cfg(test)]
#[path = "shown.tests.rs"]
mod tests;
