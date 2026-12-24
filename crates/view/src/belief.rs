use quantities::spatial::{WorldDistance, WorldPosition};

use super::BeliefId;

/// One thing the character believes is there, as the frontend draws it (Decision 0095-2).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Belief {
    /// Which belief this is: the same for as long as the character holds it.
    pub id: BeliefId,
    /// Where the character believes the thing is.
    pub at: WorldPosition,
    /// How far from `at` the thing may truly be; zero while sight is exact.
    pub precision: WorldDistance,
}
