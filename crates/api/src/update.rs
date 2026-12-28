use view::{Belief, BeliefId};

/// One instruction to the frontend about the character's view (Decision 0095-3).
#[derive(Clone, Debug, PartialEq)]
pub enum Update {
    /// Start showing a belief the frontend hasn't shown before.
    Add(Belief),
    /// Show an already-shown belief as it is now: same id, what it holds now. Sent only when
    /// that differs from what was last shown.
    Change(Belief),
    /// Stop showing a belief: the character no longer holds it.
    Remove(BeliefId),
}
