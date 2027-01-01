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
    // THROWAWAY until the owner chooses the jump (spec 0184, 4.1 point 3; R13): the trial's
    // toggles go then, and the charge is shown on the body's legs (4.2).
    /// A line for the development status on screen: the trial's jump style and toggles, sent
    /// from the start and again whenever they change. Never part of the game, and not a belief:
    /// a frontend shows it as it is.
    Development(String),
}
