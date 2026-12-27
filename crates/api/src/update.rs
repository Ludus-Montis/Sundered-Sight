use view::{Belief, BeliefId};

/// One instruction to the frontend about the character's view (Decision 0095-3).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Update {
    /// Start showing a belief the frontend hasn't shown before.
    Add(Belief),
    /// Show an already-shown belief as it is now: same id, its new position or precision.
    Change(Belief),
    /// Stop showing a belief: the character no longer holds it.
    Remove(BeliefId),
}
