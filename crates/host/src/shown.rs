use std::mem::swap;

use api::Update;
use view::{Belief, BeliefId};

use super::match_by_id::{Matched, match_by_id};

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
    /// `beliefs` must come in `BeliefId` order, as `Interpolator::between` gives them
    /// (`match_by_id`).
    ///
    /// Cost: O(n + m) in n beliefs and m shown before, each visited once.
    // THROWAWAY until Step E: every belief is resent each call; send only what changed
    // (Decision 0020-2, #78).
    pub(crate) fn instruct(&mut self, beliefs: impl Iterator<Item = Belief>) -> Vec<Update> {
        swap(&mut self.sent, &mut self.previous);
        self.sent.clear();
        let before = self.previous.iter().map(|&id| (id, ()));
        let now = beliefs.map(|belief| (belief.id, belief));
        let mut updates = Vec::new();
        for matched in match_by_id(before, now) {
            updates.push(match matched {
                Matched::Gone(id, ()) => Update::Remove(id),
                Matched::Retained(id, (), belief) => {
                    self.sent.push(id);
                    Update::Change(belief)
                }
                Matched::New(id, belief) => {
                    self.sent.push(id);
                    Update::Add(belief)
                }
            });
        }
        updates
    }
}

#[cfg(test)]
#[path = "shown.tests.rs"]
mod tests;
