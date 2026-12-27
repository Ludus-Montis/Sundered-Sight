use std::{collections::BTreeSet, mem::swap};

use api::Update;
use view::{Belief, BeliefId};

/// What the frontend has been told, so `host` can say Add or Change, and each belief's last
/// two ticked locations, to blend between (Decision 0095-3).
#[derive(Default)]
pub(crate) struct Shown {
    sent: Vec<BeliefId>,
    previous: Vec<BeliefId>,
}

impl Shown {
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
