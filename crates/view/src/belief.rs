use quantities::spatial::{WorldDistance, WorldPosition};

use super::BeliefId;

/// One thing the character believes is there, as the frontend draws it (Decision 0095-2).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Belief {
    pub id: BeliefId,
    pub at: WorldPosition,
    pub precision: WorldDistance,
}
