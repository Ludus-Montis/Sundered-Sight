use form::Pose;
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
    // toggles go then.
    /// A line for the development status on screen: the trial's jump style and toggles, sent
    /// from the start and again whenever they change. Never part of the game, and not a belief:
    /// a frontend shows it as it is.
    Development(String),
    /// How the character's own body, a presence belief with its own body, is posed now
    /// (Decision 0184-14): sent each frame it differs from the last sent, blended between
    /// ticks as positions are. A copy, one small allocation a frame while it moves.
    Pose {
        /// The belief whose body it poses.
        id: BeliefId,
        /// Its pose, in the world's axes from its feet.
        pose: Pose,
    },
}
