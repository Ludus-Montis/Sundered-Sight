use crate::{BeliefContent, BeliefId};

/// One thing the character believes is there, as the frontend draws it (Decision 0095-2).
#[derive(Clone, Debug, PartialEq)]
pub struct Belief {
    /// Which belief this is: the same for as long as the character holds it.
    pub id: BeliefId,
    /// What the belief holds: a presence and where it is, or a place and its form.
    pub content: BeliefContent,
}
