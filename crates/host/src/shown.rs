use std::mem::swap;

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
    /// Scratch: during `instruct`, the beliefs shown before it, sorted by id. Between calls,
    /// nothing to read.
    previous: Vec<BeliefId>,
}

impl Shown {
    /// The instructions that bring the frontend to `beliefs`: Add for a belief it hasn't been
    /// shown, Change for one it has, and Remove for one it was shown that `beliefs` no longer
    /// holds, all in `BeliefId` order.
    ///
    /// `beliefs` must come in `BeliefId` order, as `Interpolator::between` gives them: the
    /// beliefs shown before and these are walked together, like a merge.
    ///
    /// Cost: O(n + m) in n beliefs and m shown before, each visited once.
    // THROWAWAY until Step E: every belief is resent each call; send only what changed
    // (Decision 0020-2, #78).
    pub(crate) fn instruct(&mut self, beliefs: impl Iterator<Item = Belief>) -> Vec<Update> {
        swap(&mut self.sent, &mut self.previous);
        self.sent.clear();
        let mut updates = Vec::new();
        let mut shown = self.previous.iter().copied().peekable();
        for belief in beliefs {
            // Beliefs shown before this one are no longer held: remove them.
            while let Some(gone) = shown.next_if(|&id| id < belief.id) {
                updates.push(Update::Remove(gone));
            }
            updates.push(if shown.next_if_eq(&belief.id).is_some() {
                Update::Change(belief)
            } else {
                Update::Add(belief)
            });
            self.sent.push(belief.id);
        }
        // Beliefs shown before, after the last one held now: remove them too.
        updates.extend(shown.map(Update::Remove));
        updates
    }
}

#[cfg(test)]
#[path = "shown.tests.rs"]
mod tests;
