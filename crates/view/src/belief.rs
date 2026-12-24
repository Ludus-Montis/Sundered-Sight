use super::{BeliefId, BeliefLocation};

/// One thing the character believes is there, as the frontend draws it (Decision 0095-2).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Belief {
    /// Which belief this is: the same for as long as the character holds it.
    pub id: BeliefId,
    /// Where the character believes the thing is, as precisely as it knows.
    pub location: BeliefLocation,
}
