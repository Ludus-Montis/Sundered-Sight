use super::{Speed, WorldDistance};

/// A character's body, as movement uses it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Physique {
    /// How tall it stands, from its feet.
    pub height: WorldDistance,
    /// The highest step it can climb, or the deepest it can step down.
    pub step_height: WorldDistance,
    /// How fast it walks.
    pub walking_speed: Speed,
}
